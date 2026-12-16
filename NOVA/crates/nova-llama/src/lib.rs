//! Conservative tensor-name mapping for Llama-style GGUF checkpoints.
//!
//! This crate maps and validates descriptors only. It does not infer missing
//! architecture metadata, load weight payloads, or claim support for every
//! Llama-family variant.

use nova_format::GgufTensorDescriptor;
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LayerTensorKind {
    AttentionNorm,
    Query,
    Key,
    Value,
    AttentionOutput,
    FeedForwardNorm,
    FeedForwardGate,
    FeedForwardUp,
    FeedForwardDown,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TensorRole {
    TokenEmbedding,
    OutputNorm,
    OutputProjection,
    Layer { index: usize, kind: LayerTensorKind },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MappingError {
    InvalidLayerName(String),
    LayerOutOfRange { index: usize, layer_count: usize },
    DuplicateRole(TensorRole),
    MissingGlobal(&'static str),
    MissingLayerRole { index: usize, kind: LayerTensorKind },
    EmptyLayerSet,
    InvalidDimensions { name: String, dimensions: Vec<u64> },
    ShapeMismatch { name: String, expected: Vec<u64>, actual: Vec<u64> },
    HiddenSizeMismatch,
    VocabularySizeMismatch,
    SizeOverflow,
}
impl fmt::Display for MappingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for MappingError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlamaTensorIndex {
    pub roles: BTreeMap<TensorRole, usize>,
    pub hidden_size: usize,
    pub vocabulary_size: usize,
    pub feed_forward_size: usize,
    pub layer_count: usize,
    pub tied_output_embeddings: bool,
}

fn parse_layer_role(name: &str) -> Option<(usize, LayerTensorKind)> {
    let rest = name.strip_prefix("blk.")?;
    let (index, suffix) = rest.split_once('.')?;
    let index = index.parse::<usize>().ok()?;
    let kind = match suffix {
        "attn_norm.weight" => LayerTensorKind::AttentionNorm,
        "attn_q.weight" => LayerTensorKind::Query,
        "attn_k.weight" => LayerTensorKind::Key,
        "attn_v.weight" => LayerTensorKind::Value,
        "attn_output.weight" => LayerTensorKind::AttentionOutput,
        "ffn_norm.weight" => LayerTensorKind::FeedForwardNorm,
        "ffn_gate.weight" => LayerTensorKind::FeedForwardGate,
        "ffn_up.weight" => LayerTensorKind::FeedForwardUp,
        "ffn_down.weight" => LayerTensorKind::FeedForwardDown,
        _ => return None,
    };
    Some((index, kind))
}

/// Build a strict role index from GGUF descriptors.
///
/// Descriptor dimensions use GGUF order. For projection matrices this index
/// checks the standard Llama layout and records descriptor indices for loading.
pub fn index_llama_tensors(
    tensors: &[GgufTensorDescriptor],
    layer_count: usize,
) -> Result<LlamaTensorIndex, MappingError> {
    if layer_count == 0 { return Err(MappingError::EmptyLayerSet); }

    let mut roles = BTreeMap::new();
    let mut descriptors: BTreeMap<TensorRole, &GgufTensorDescriptor> = BTreeMap::new();

    for (descriptor_index, tensor) in tensors.iter().enumerate() {
        let role = match tensor.name.as_str() {
            "token_embd.weight" => Some(TensorRole::TokenEmbedding),
            "output_norm.weight" => Some(TensorRole::OutputNorm),
            "output.weight" => Some(TensorRole::OutputProjection),
            _ => parse_layer_role(&tensor.name).map(|(index, kind)| {
                TensorRole::Layer { index, kind }
            }),
        };
        let Some(role) = role else { continue; };
        if let TensorRole::Layer { index, .. } = role {
            if index >= layer_count {
                return Err(MappingError::LayerOutOfRange { index, layer_count });
            }
        }
        if descriptors.insert(role.clone(), tensor).is_some() {
            return Err(MappingError::DuplicateRole(role));
        }
        roles.insert(role, descriptor_index);
    }

    let embedding = descriptors.get(&TensorRole::TokenEmbedding)
        .ok_or(MappingError::MissingGlobal("token_embd.weight"))?;
    if embedding.dimensions.len() != 2 {
        return Err(MappingError::InvalidDimensions {
            name: embedding.name.clone(), dimensions: embedding.dimensions.clone(),
        });
    }
    let hidden_size = usize::try_from(embedding.dimensions[0])
        .map_err(|_| MappingError::SizeOverflow)?;
    let vocabulary_size = usize::try_from(embedding.dimensions[1])
        .map_err(|_| MappingError::SizeOverflow)?;
    if hidden_size == 0 || vocabulary_size == 0 {
        return Err(MappingError::InvalidDimensions {
            name: embedding.name.clone(), dimensions: embedding.dimensions.clone(),
        });
    }

    let output_norm = descriptors.get(&TensorRole::OutputNorm)
        .ok_or(MappingError::MissingGlobal("output_norm.weight"))?;
    if output_norm.dimensions != [hidden_size as u64] {
        return Err(MappingError::ShapeMismatch {
            name: output_norm.name.clone(), expected: vec![hidden_size],
            actual: output_norm.dimensions.iter().map(|&v| v as usize).collect(),
        });
    }

    let output_projection = descriptors.get(&TensorRole::OutputProjection);
    let tied_output_embeddings = output_projection.is_none();
    if let Some(output) = output_projection {
        if output.dimensions != embedding.dimensions {
            return Err(MappingError::VocabularySizeMismatch);
        }
    }

    let mut feed_forward_size = None;
    let mut kv_width = None;
    for index in 0..layer_count {
        for kind in [
            LayerTensorKind::AttentionNorm, LayerTensorKind::Query,
            LayerTensorKind::Key, LayerTensorKind::Value,
            LayerTensorKind::AttentionOutput, LayerTensorKind::FeedForwardNorm,
            LayerTensorKind::FeedForwardGate, LayerTensorKind::FeedForwardUp,
            LayerTensorKind::FeedForwardDown,
        ] {
            let role = TensorRole::Layer { index, kind };
            let tensor = descriptors.get(&role).ok_or(
                MappingError::MissingLayerRole { index, kind }
            )?;
            let dims = &tensor.dimensions;
            let expected = match kind {
                LayerTensorKind::AttentionNorm | LayerTensorKind::FeedForwardNorm =>
                    vec![hidden_size as u64],
                LayerTensorKind::Query | LayerTensorKind::AttentionOutput =>
                    vec![hidden_size as u64, hidden_size as u64],
                LayerTensorKind::Key => {
                    if dims.len() != 2 || dims[0] != hidden_size as u64 || dims[1] == 0 {
                        return Err(MappingError::InvalidDimensions {
                            name: tensor.name.clone(), dimensions: dims.clone(),
                        });
                    }
                    kv_width = Some(dims[1]);
                    dims.clone()
                }
                LayerTensorKind::Value => {
                    if dims.len() != 2 || dims[0] != hidden_size as u64
                        || kv_width != Some(dims[1])
                    {
                        return Err(MappingError::ShapeMismatch {
                            name: tensor.name.clone(),
                            expected: vec![hidden_size, kv_width.unwrap_or(0) as usize],
                            actual: dims.iter().map(|&v| v as usize).collect(),
                        });
                    }
                    dims.clone()
                },
                LayerTensorKind::FeedForwardGate => {
                    if dims.len() != 2 || dims[0] != hidden_size as u64 || dims[1] == 0 {
                        return Err(MappingError::InvalidDimensions {
                            name: tensor.name.clone(), dimensions: dims.clone(),
                        });
                    }
                    feed_forward_size = Some(dims[1]);
                    dims.clone()
                }
                LayerTensorKind::FeedForwardUp => {
                    if dims.len() != 2 || dims[0] != hidden_size as u64
                        || feed_forward_size != Some(dims[1])
                    {
                        return Err(MappingError::ShapeMismatch {
                            name: tensor.name.clone(),
                            expected: vec![hidden_size, feed_forward_size.unwrap_or(0) as usize],
                            actual: dims.iter().map(|&v| v as usize).collect(),
                        });
                    }
                    dims.clone()
                }
                LayerTensorKind::FeedForwardDown => {
                    let ff = feed_forward_size.ok_or(MappingError::InvalidDimensions {
                        name: tensor.name.clone(), dimensions: dims.clone(),
                    })?;
                    vec![ff, hidden_size as u64]
                }
            };
            if dims != &expected {
                return Err(MappingError::ShapeMismatch {
                    name: tensor.name.clone(),
                    expected: expected.iter().map(|&v| v as usize).collect(),
                    actual: dims.iter().map(|&v| v as usize).collect(),
                });
            }
        }
    }

    let feed_forward_size = usize::try_from(feed_forward_size.unwrap_or(0))
        .map_err(|_| MappingError::SizeOverflow)?;
    Ok(LlamaTensorIndex {
        roles, hidden_size, vocabulary_size, feed_forward_size,
        layer_count, tied_output_embeddings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn descriptor(name: &str, dimensions: &[u64]) -> GgufTensorDescriptor {
        GgufTensorDescriptor {
            name: name.into(), dimensions: dimensions.to_vec(),
            ggml_type: 0, relative_offset: 0, byte_len: 4,
            absolute_data_start: 0,
        }
    }

    fn tiny_llama() -> Vec<GgufTensorDescriptor> {
        let mut items = vec![
            descriptor("token_embd.weight", &[4, 8]),
            descriptor("output_norm.weight", &[4]),
            descriptor("output.weight", &[4, 8]),
        ];
        for (name, dims) in [
            ("attn_norm.weight", vec![4]),
            ("attn_q.weight", vec![4, 4]),
            ("attn_k.weight", vec![4, 2]),
            ("attn_v.weight", vec![4, 2]),
            ("attn_output.weight", vec![4, 4]),
            ("ffn_norm.weight", vec![4]),
            ("ffn_gate.weight", vec![4, 6]),
            ("ffn_up.weight", vec![4, 6]),
            ("ffn_down.weight", vec![6, 4]),
        ] {
            items.push(descriptor(&format!("blk.0.{name}"), &dims));
        }
        items
    }

    #[test]
    fn indexes_a_complete_single_layer_llama_tensor_set() {
        let index = index_llama_tensors(&tiny_llama(), 1).unwrap();
        assert_eq!(index.hidden_size, 4);
        assert_eq!(index.vocabulary_size, 8);
        assert_eq!(index.feed_forward_size, 6);
        assert_eq!(index.layer_count, 1);
        assert!(!index.tied_output_embeddings);
        assert_eq!(index.roles.len(), 12);
    }

    #[test]
    fn recognizes_tied_embeddings_when_output_projection_is_absent() {
        let mut tensors = tiny_llama();
        tensors.retain(|t| t.name != "output.weight");
        let index = index_llama_tensors(&tensors, 1).unwrap();
        assert!(index.tied_output_embeddings);
    }

    #[test]
    fn rejects_missing_required_layer_tensor() {
        let mut tensors = tiny_llama();
        tensors.retain(|t| t.name != "blk.0.attn_v.weight");
        assert_eq!(
            index_llama_tensors(&tensors, 1),
            Err(MappingError::MissingLayerRole {
                index: 0, kind: LayerTensorKind::Value,
            }),
        );
    }

    #[test]
    fn rejects_layer_index_outside_model_depth() {
        let mut tensors = tiny_llama();
        tensors.push(descriptor("blk.2.attn_norm.weight", &[4]));
        assert_eq!(
            index_llama_tensors(&tensors, 1),
            Err(MappingError::LayerOutOfRange { index: 2, layer_count: 1 }),
        );
    }
}
