//! Conservative tensor-name mapping for Llama-style GGUF checkpoints.
//!
//! This crate maps and validates descriptors only. It does not infer missing
//! architecture metadata, load weight payloads, or claim support for every
//! Llama-family variant.

use nova_format::GgufTensorDescriptor;
use std::collections::BTreeMap;
use std::fmt;

use nova_format::{GgufMetadataIndex, GgufMetadataScalar, GgufMetadataValue};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetadataConfigError {
    Missing(&'static str),
    WrongType(&'static str),
    UnsupportedArchitecture(String),
    InvalidValue(&'static str),
    SizeOverflow,
}

/// Architecture values extracted from GGUF metadata. This is metadata only:
/// tensor payloads and tokenizer normalization are validated separately.
#[derive(Debug, Clone, PartialEq)]
pub struct LlamaMetadataConfig {
    pub vocabulary_size: usize,
    pub layer_count: usize,
    pub hidden_size: usize,
    pub attention_heads: usize,
    pub kv_heads: usize,
    pub head_dim: usize,
    pub context_length: usize,
    pub rope_freq_base: f32,
}

fn metadata_u64<'a>(
    metadata: &'a GgufMetadataIndex,
    key: &'static str,
) -> Result<u64, MetadataConfigError> {
    match metadata.values.get(key) {
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::U8(v))) => Ok(*v as u64),
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::U16(v))) => Ok(*v as u64),
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::U32(v))) => Ok(*v as u64),
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::U64(v))) => Ok(*v),
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::I8(v))) if *v > 0 => Ok(*v as u64),
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::I16(v))) if *v > 0 => Ok(*v as u64),
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::I32(v))) if *v > 0 => Ok(*v as u64),
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::I64(v))) if *v > 0 => Ok(*v as u64),
        None => Err(MetadataConfigError::Missing(key)),
        _ => Err(MetadataConfigError::WrongType(key)),
    }
}

fn metadata_f32(
    metadata: &GgufMetadataIndex,
    key: &'static str,
) -> Result<f32, MetadataConfigError> {
    match metadata.values.get(key) {
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::F32(v))) if v.is_finite() && *v > 0.0 => Ok(*v),
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::F64(v))) if v.is_finite() && *v > 0.0 && *v <= f32::MAX as f64 => Ok(*v as f32),
        None => Err(MetadataConfigError::Missing(key)),
        _ => Err(MetadataConfigError::WrongType(key)),
    }
}

/// Extracts the common Llama GGUF dimensions without guessing missing values.
pub fn read_llama_metadata_config(
    metadata: &GgufMetadataIndex,
) -> Result<LlamaMetadataConfig, MetadataConfigError> {
    match metadata.values.get("general.architecture") {
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::String(value))) if value == "llama" => {}
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::String(value))) =>
            return Err(MetadataConfigError::UnsupportedArchitecture(value.clone())),
        None => return Err(MetadataConfigError::Missing("general.architecture")),
        _ => return Err(MetadataConfigError::WrongType("general.architecture")),
    }

    let vocabulary_size = match metadata.values.get("tokenizer.ggml.tokens") {
        Some(GgufMetadataValue::Array { element_type: 8, values }) if !values.is_empty() => values.len(),
        Some(GgufMetadataValue::Array { element_type: 8, .. }) => return Err(MetadataConfigError::InvalidValue("tokenizer.ggml.tokens")),
        None => return Err(MetadataConfigError::Missing("tokenizer.ggml.tokens")),
        _ => return Err(MetadataConfigError::WrongType("tokenizer.ggml.tokens")),
    };

    let layer_count = usize::try_from(metadata_u64(metadata, "llama.block_count")?)
        .map_err(|_| MetadataConfigError::SizeOverflow)?;
    let hidden_size = usize::try_from(metadata_u64(metadata, "llama.embedding_length")?)
        .map_err(|_| MetadataConfigError::SizeOverflow)?;
    let attention_heads = usize::try_from(metadata_u64(metadata, "llama.attention.head_count")?)
        .map_err(|_| MetadataConfigError::SizeOverflow)?;
    let kv_heads = match metadata.values.get("llama.attention.head_count_kv") {
        Some(_) => usize::try_from(metadata_u64(metadata, "llama.attention.head_count_kv")?)
            .map_err(|_| MetadataConfigError::SizeOverflow)?,
        None => attention_heads,
    };
    let context_length = usize::try_from(metadata_u64(metadata, "llama.context_length")?)
        .map_err(|_| MetadataConfigError::SizeOverflow)?;
    let rope_freq_base = metadata_f32(metadata, "llama.rope.freq_base")?;

    if layer_count == 0 || hidden_size == 0 || attention_heads == 0
        || kv_heads == 0 || context_length == 0
        || hidden_size % attention_heads != 0
        || attention_heads % kv_heads != 0
    {
        return Err(MetadataConfigError::InvalidValue("Llama dimensions/head grouping"));
    }

    Ok(LlamaMetadataConfig {
        vocabulary_size,
        layer_count,
        hidden_size,
        attention_heads,
        kv_heads,
        head_dim: hidden_size / attention_heads,
        context_length,
        rope_freq_base,
    })
}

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
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlamaModelIndexError {
    Metadata(MetadataConfigError),
    TensorMapping(MappingError),
    MetadataTensorMismatch,
}
impl fmt::Display for LlamaModelIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for LlamaModelIndexError {}

/// Joins GGUF architecture metadata and tensor descriptors, then cross-checks
/// the vocabulary, hidden width, and layer count before exposing either result.
pub fn index_llama_model(
    metadata: &GgufMetadataIndex,
    tensors: &[GgufTensorDescriptor],
) -> Result<(LlamaMetadataConfig, LlamaTensorIndex), LlamaModelIndexError> {
    let config = read_llama_metadata_config(metadata)
        .map_err(LlamaModelIndexError::Metadata)?;
    let index = index_llama_tensors(tensors, config.layer_count)
        .map_err(LlamaModelIndexError::TensorMapping)?;
    if index.vocabulary_size != config.vocabulary_size
        || index.hidden_size != config.hidden_size
        || index.layer_count != config.layer_count
    {
        return Err(LlamaModelIndexError::MetadataTensorMismatch);
    }
    Ok((config, index))
}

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
            name: output_norm.name.clone(), expected: vec![hidden_size as u64],
            actual: output_norm.dimensions.clone(),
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
                            expected: vec![hidden_size as u64, kv_width.unwrap_or(0)],
                            actual: dims.clone(),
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
                            expected: vec![hidden_size as u64, feed_forward_size.unwrap_or(0)],
                            actual: dims.clone(),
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
                    expected: expected.clone(),
                    actual: dims.clone(),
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

    fn sample_metadata() -> GgufMetadataIndex {
        use std::collections::HashMap;
        let mut values = HashMap::new();
        values.insert("general.architecture".into(), GgufMetadataValue::Scalar(GgufMetadataScalar::String("llama".into())));
        values.insert("tokenizer.ggml.tokens".into(), GgufMetadataValue::Array { element_type: 8, values: vec![
            GgufMetadataScalar::String("<unk>".into()), GgufMetadataScalar::String("a".into()),
        ]});
        for (key, value) in [
            ("llama.block_count", 2u64),
            ("llama.embedding_length", 8),
            ("llama.attention.head_count", 2),
            ("llama.attention.head_count_kv", 1),
            ("llama.context_length", 128),
        ] {
            values.insert(key.into(), GgufMetadataValue::Scalar(GgufMetadataScalar::U64(value)));
        }
        values.insert("llama.rope.freq_base".into(), GgufMetadataValue::Scalar(GgufMetadataScalar::F32(10000.0)));
        GgufMetadataIndex { values, bytes_consumed: 0 }
    }

    #[test]
    fn joins_metadata_and_tensor_index_and_checks_dimensions() {
        let metadata = sample_metadata();
        let mut tensors = vec![
            descriptor("token_embd.weight", &[8, 2]),
            descriptor("output_norm.weight", &[8]),
            descriptor("output.weight", &[8, 2]),
        ];
        for layer in 0..2 {
            for (name, dims) in [
                ("attn_norm.weight", vec![8]),
                ("attn_q.weight", vec![8, 8]),
                ("attn_k.weight", vec![8, 4]),
                ("attn_v.weight", vec![8, 4]),
                ("attn_output.weight", vec![8, 8]),
                ("ffn_norm.weight", vec![8]),
                ("ffn_gate.weight", vec![8, 6]),
                ("ffn_up.weight", vec![8, 6]),
                ("ffn_down.weight", vec![6, 8]),
            ] {
                tensors.push(descriptor(&format!("blk.{layer}.{name}"), &dims));
            }
        }
        let (config, index) = index_llama_model(&metadata, &tensors).unwrap();
        assert_eq!(config.hidden_size, index.hidden_size);
        assert_eq!(config.vocabulary_size, index.vocabulary_size);
        assert_eq!(config.layer_count, index.layer_count);
    }

    #[test]
    fn rejects_metadata_tensor_shape_disagreement() {
        let mut metadata = sample_metadata();
        metadata.values.insert("llama.block_count".into(), GgufMetadataValue::Scalar(GgufMetadataScalar::U64(1)));
        let tensors = tiny_llama();
        assert!(matches!(
            index_llama_model(&metadata, &tensors),
            Err(LlamaModelIndexError::MetadataTensorMismatch)
                | Err(LlamaModelIndexError::TensorMapping(_))
        ));
    }

    #[test]
    fn extracts_llama_dimensions_from_gguf_metadata() {
        let config = read_llama_metadata_config(&sample_metadata()).unwrap();
        assert_eq!(config.vocabulary_size, 2);
        assert_eq!(config.layer_count, 2);
        assert_eq!(config.hidden_size, 8);
        assert_eq!(config.attention_heads, 2);
        assert_eq!(config.kv_heads, 1);
        assert_eq!(config.head_dim, 4);
        assert_eq!(config.context_length, 128);
        assert_eq!(config.rope_freq_base, 10000.0);
    }

    #[test]
    fn rejects_inconsistent_head_grouping() {
        let mut metadata = sample_metadata();
        metadata.values.insert("llama.attention.head_count_kv".into(), GgufMetadataValue::Scalar(GgufMetadataScalar::U64(3)));
        assert_eq!(read_llama_metadata_config(&metadata), Err(MetadataConfigError::InvalidValue("Llama dimensions/head grouping")));
    }

    #[test]
    fn rejects_non_llama_architecture_instead_of_guessing() {
        let mut metadata = sample_metadata();
        metadata.values.insert("general.architecture".into(), GgufMetadataValue::Scalar(GgufMetadataScalar::String("mistral".into())));
        assert_eq!(read_llama_metadata_config(&metadata), Err(MetadataConfigError::UnsupportedArchitecture("mistral".into())));
    }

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
