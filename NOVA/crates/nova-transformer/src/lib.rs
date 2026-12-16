//! Transformer primitives and a single-token CPU reference Transformer block.
//! This is a correctness-oriented prototype, not an optimized inference runtime.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformerError {
    ZeroDimension,
    InvalidHeadGrouping { query_heads: usize, kv_heads: usize },
    InvalidRotaryDimension { rotary_dim: usize, head_dim: usize },
    RotaryDimensionMustBeEven,
    InvalidTheta,
    NonFiniteInput,
    SizeOverflow,
    ShapeMismatch,
}
impl fmt::Display for TransformerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimension => write!(f, "head counts and dimensions must be non-zero"),
            Self::InvalidHeadGrouping { query_heads, kv_heads } =>
                write!(f, "query heads ({query_heads}) must be divisible by KV heads ({kv_heads})"),
            Self::InvalidRotaryDimension { rotary_dim, head_dim } =>
                write!(f, "rotary dimension ({rotary_dim}) must not exceed head dimension ({head_dim})"),
            Self::RotaryDimensionMustBeEven => write!(f, "rotary dimension must be even"),
            Self::InvalidTheta => write!(f, "RoPE theta must be finite and greater than one"),
            Self::NonFiniteInput => write!(f, "transformer input must contain only finite values"),
            Self::SizeOverflow => write!(f, "transformer dimensions overflow addressable size"),
            Self::ShapeMismatch => write!(f, "transformer tensor or cache shapes do not match"),
        }
    }
}
impl std::error::Error for TransformerError {}

/// Each KV head serves query_heads / kv_heads consecutive query heads.
/// MHA is kv_heads == query_heads; MQA is kv_heads == 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GqaLayout {
    query_heads: usize,
    kv_heads: usize,
    head_dim: usize,
    queries_per_kv: usize,
}
impl GqaLayout {
    pub fn new(query_heads: usize, kv_heads: usize, head_dim: usize) -> Result<Self, TransformerError> {
        if query_heads == 0 || kv_heads == 0 || head_dim == 0 {
            return Err(TransformerError::ZeroDimension);
        }
        if query_heads < kv_heads || query_heads % kv_heads != 0 {
            return Err(TransformerError::InvalidHeadGrouping { query_heads, kv_heads });
        }
        query_heads.checked_mul(head_dim).ok_or(TransformerError::SizeOverflow)?;
        kv_heads.checked_mul(head_dim).ok_or(TransformerError::SizeOverflow)?;
        Ok(Self { query_heads, kv_heads, head_dim, queries_per_kv: query_heads / kv_heads })
    }
    pub fn query_heads(&self) -> usize { self.query_heads }
    pub fn kv_heads(&self) -> usize { self.kv_heads }
    pub fn head_dim(&self) -> usize { self.head_dim }
    pub fn queries_per_kv(&self) -> usize { self.queries_per_kv }
    pub fn kv_head_for_query(&self, query_head: usize) -> Option<usize> {
        if query_head >= self.query_heads { None } else { Some(query_head / self.queries_per_kv) }
    }
    pub fn query_range_for_kv(&self, kv_head: usize) -> Option<std::ops::Range<usize>> {
        if kv_head >= self.kv_heads { return None; }
        let start = kv_head * self.queries_per_kv;
        Some(start..start + self.queries_per_kv)
    }
}

/// Apply adjacent-pair RoPE in place to a contiguous [heads, head_dim] slice.
pub fn apply_rope(
    values: &mut [f32], heads: usize, head_dim: usize, position: usize,
    rotary_dim: usize, theta: f32,
) -> Result<(), TransformerError> {
    if heads == 0 || head_dim == 0 || rotary_dim == 0 { return Err(TransformerError::ZeroDimension); }
    if rotary_dim > head_dim { return Err(TransformerError::InvalidRotaryDimension { rotary_dim, head_dim }); }
    if rotary_dim % 2 != 0 { return Err(TransformerError::RotaryDimensionMustBeEven); }
    if !theta.is_finite() || theta <= 1.0 { return Err(TransformerError::InvalidTheta); }
    if values.iter().any(|v| !v.is_finite()) { return Err(TransformerError::NonFiniteInput); }
    let expected = heads.checked_mul(head_dim).ok_or(TransformerError::SizeOverflow)?;
    if values.len() != expected { return Err(TransformerError::ShapeMismatch); }
    let position = position as f32;
    for head in 0..heads {
        let base = head * head_dim;
        for pair in 0..(rotary_dim / 2) {
            let even = pair * 2;
            let odd = even + 1;
            let frequency = theta.powf(-(even as f32) / rotary_dim as f32);
            let (sin, cos) = (position * frequency).sin_cos();
            let x0 = values[base + even];
            let x1 = values[base + odd];
            values[base + even] = x0 * cos - x1 * sin;
            values[base + odd] = x0 * sin + x1 * cos;
        }
    }
    Ok(())
}

pub fn attend_gqa(
    cache: &nova_attention::KVCache, query: &[f32], layout: GqaLayout,
    limits: nova_tensor::TensorLimits,
) -> Result<nova_tensor::TensorF32, nova_attention::AttentionError> {
    if cache.heads() != layout.kv_heads() || cache.head_dim() != layout.head_dim() {
        return Err(nova_attention::AttentionError::ShapeMismatch);
    }
    cache.attend_gqa(query, layout.query_heads(), limits)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformerRuntimeError {
    Transformer(TransformerError),
    Attention(nova_attention::AttentionError),
}
impl From<TransformerError> for TransformerRuntimeError {
    fn from(value: TransformerError) -> Self { Self::Transformer(value) }
}
impl From<nova_attention::AttentionError> for TransformerRuntimeError {
    fn from(value: nova_attention::AttentionError) -> Self { Self::Attention(value) }
}

pub fn append_rotated_kv(
    cache: &mut nova_attention::KVCache, keys: &[f32], values: &[f32], position: usize,
    layout: GqaLayout, rotary_dim: usize, theta: f32,
) -> Result<(), TransformerRuntimeError> {
    if cache.heads() != layout.kv_heads() || cache.head_dim() != layout.head_dim() {
        return Err(TransformerRuntimeError::Attention(nova_attention::AttentionError::ShapeMismatch));
    }
    let expected = layout.kv_heads().checked_mul(layout.head_dim()).ok_or(TransformerError::SizeOverflow)?;
    if keys.len() != expected || values.len() != expected {
        return Err(TransformerRuntimeError::Attention(nova_attention::AttentionError::ShapeMismatch));
    }
    let mut rotated_keys = Vec::new();
    rotated_keys.try_reserve_exact(keys.len())
        .map_err(|_| TransformerRuntimeError::Attention(nova_attention::AttentionError::AllocationFailed))?;
    rotated_keys.extend_from_slice(keys);
    apply_rope(&mut rotated_keys, layout.kv_heads(), layout.head_dim(), position, rotary_dim, theta)?;
    cache.append(&rotated_keys, values)?;
    Ok(())
}

/// All projection matrices use [output_features, input_features] row-major layout.
/// Feed-forward uses SwiGLU: silu(gate(x)) elementwise-multiplied by up(x).
pub struct TransformerBlockWeights<'a> {
    pub attention_norm: &'a nova_tensor::TensorF32,
    pub query: &'a nova_tensor::TensorF32,
    pub key: &'a nova_tensor::TensorF32,
    pub value: &'a nova_tensor::TensorF32,
    pub attention_output: &'a nova_tensor::TensorF32,
    pub feed_forward_norm: &'a nova_tensor::TensorF32,
    pub feed_forward_gate: &'a nova_tensor::TensorF32,
    pub feed_forward_up: &'a nova_tensor::TensorF32,
    pub feed_forward_down: &'a nova_tensor::TensorF32,
}

/// Execute one token through a pre-norm Transformer block (attention + SwiGLU FFN).
/// The caller owns one KV cache per layer and supplies the absolute token position.
/// The cache is updated only if the entire block succeeds.
pub fn run_transformer_block(
    input: &nova_tensor::TensorF32,
    weights: &TransformerBlockWeights<'_>,
    cache: &mut nova_attention::KVCache,
    layout: GqaLayout,
    position: usize,
    rotary_dim: usize,
    theta: f32,
    epsilon: f32,
    limits: nova_tensor::TensorLimits,
) -> Result<nova_tensor::TensorF32, TransformerBlockError> {
    use nova_ops::{linear, residual_add, rms_norm, silu};
    use nova_tensor::TensorF32;

    if input.rank() != 1 || input.as_slice().iter().any(|v| !v.is_finite()) {
        return Err(TransformerBlockError::InvalidInput);
    }
    let hidden = input.shape()[0];
    let q_width = layout.query_heads().checked_mul(layout.head_dim()).ok_or(TransformerBlockError::ShapeMismatch)?;
    let kv_width = layout.kv_heads().checked_mul(layout.head_dim()).ok_or(TransformerBlockError::ShapeMismatch)?;
    if cache.heads() != layout.kv_heads() || cache.head_dim() != layout.head_dim()
        || weights.query.shape() != [q_width, hidden]
        || weights.key.shape() != [kv_width, hidden]
        || weights.value.shape() != [kv_width, hidden]
        || weights.attention_output.shape() != [hidden, q_width]
        || weights.feed_forward_gate.rank() != 2
        || weights.feed_forward_gate.shape()[1] != hidden
        || weights.feed_forward_up.shape() != weights.feed_forward_gate.shape()
        || weights.feed_forward_down.shape() != [hidden, weights.feed_forward_gate.shape()[0]]
    {
        return Err(TransformerBlockError::ShapeMismatch);
    }

    let normed = rms_norm(input, weights.attention_norm, epsilon, limits)?;
    let q_tensor = linear(&normed, weights.query, None, limits)?;
    let k_tensor = linear(&normed, weights.key, None, limits)?;
    let v_tensor = linear(&normed, weights.value, None, limits)?;
    let mut q = q_tensor.as_slice().to_vec();
    apply_rope(&mut q, layout.query_heads(), layout.head_dim(), position, rotary_dim, theta)?;

    // Stage cache mutation on a clone so errors in attention/FFN do not leave a partial token.
    let mut staged_cache = cache.clone();
    append_rotated_kv(&mut staged_cache, k_tensor.as_slice(), v_tensor.as_slice(),
        position, layout, rotary_dim, theta)?;
    let attended = attend_gqa(&staged_cache, &q, layout, limits)?;
    let attended_flat = TensorF32::from_vec(&[q_width], attended.as_slice().to_vec(), limits)?;
    let projected = linear(&attended_flat, weights.attention_output, None, limits)?;
    let attention_residual = residual_add(input, &projected, limits)?;

    let ff_normed = rms_norm(&attention_residual, weights.feed_forward_norm, epsilon, limits)?;
    let gate = linear(&ff_normed, weights.feed_forward_gate, None, limits)?;
    let up = linear(&ff_normed, weights.feed_forward_up, None, limits)?;
    let activated = silu(&gate, limits)?;
    let mut gated_values = Vec::new();
    gated_values.try_reserve_exact(activated.len()).map_err(|_| TransformerBlockError::AllocationFailed)?;
    gated_values.extend(activated.as_slice().iter().zip(up.as_slice()).map(|(&a, &b)| a * b));
    let gated = TensorF32::from_vec(&[gated_values.len()], gated_values, limits)?;
    let down = linear(&gated, weights.feed_forward_down, None, limits)?;
    let output = residual_add(&attention_residual, &down, limits)?;
    if output.as_slice().iter().any(|v| !v.is_finite()) {
        return Err(TransformerBlockError::NonFiniteOutput);
    }
    *cache = staged_cache;
    Ok(output)
}

/// One layer's immutable weights and attention layout.
/// The matching mutable KV cache is supplied separately to the model runner.
pub struct TransformerLayer<'a> {
    pub weights: TransformerBlockWeights<'a>,
    pub layout: GqaLayout,
}

/// Run a stack of decoder layers for one token, in model order.
/// caches[i] belongs exclusively to layers[i].
/// Each block commits its own cache only after that block succeeds. If a later
/// layer fails, earlier layers have already advanced; callers should reset the
/// whole sequence state before retrying that token.
pub fn run_transformer_layers(
    input: &nova_tensor::TensorF32,
    layers: &[TransformerLayer<'_>],
    caches: &mut [nova_attention::KVCache],
    position: usize,
    rotary_dim: usize,
    theta: f32,
    epsilon: f32,
    limits: nova_tensor::TensorLimits,
) -> Result<nova_tensor::TensorF32, TransformerBlockError> {
    if layers.is_empty() {
        return Err(TransformerBlockError::EmptyModel);
    }
    if layers.len() != caches.len() {
        return Err(TransformerBlockError::LayerCacheCountMismatch {
            layers: layers.len(),
            caches: caches.len(),
        });
    }
    let mut hidden = input.clone();
    for (layer, cache) in layers.iter().zip(caches.iter_mut()) {
        hidden = run_transformer_block(
            &hidden,
            &layer.weights,
            cache,
            layer.layout,
            position,
            rotary_dim,
            theta,
            epsilon,
            limits,
        )?;
    }
    Ok(hidden)
}

/// Process a prompt represented by already-computed token embeddings.
/// Tokens are evaluated sequentially through the full layer stack, preserving
/// causal semantics and one KV cache per layer. This is a correctness-first
/// prefill path, not parallel/optimized prompt prefill; it does not tokenize text
/// or perform token embedding lookup. If execution fails after earlier tokens,
/// caches contain that completed prefix and must be reset before retrying.
pub fn prefill_embeddings(
    embeddings: &[nova_tensor::TensorF32],
    layers: &[TransformerLayer<'_>],
    caches: &mut [nova_attention::KVCache],
    position_start: usize,
    rotary_dim: usize,
    theta: f32,
    epsilon: f32,
    limits: nova_tensor::TensorLimits,
) -> Result<Vec<nova_tensor::TensorF32>, TransformerBlockError> {
    if layers.is_empty() {
        return Err(TransformerBlockError::EmptyModel);
    }
    if layers.len() != caches.len() {
        return Err(TransformerBlockError::LayerCacheCountMismatch {
            layers: layers.len(),
            caches: caches.len(),
        });
    }

    // Validate the entire position range before mutating any cache.
    if !embeddings.is_empty() {
        position_start.checked_add(embeddings.len() - 1)
            .ok_or(TransformerBlockError::PositionOverflow)?;
    }

    let mut outputs = Vec::new();
    outputs.try_reserve_exact(embeddings.len())
        .map_err(|_| TransformerBlockError::AllocationFailed)?;

    for (index, embedding) in embeddings.iter().enumerate() {
        let position = position_start + index;
        let output = run_transformer_layers(
            embedding, layers, caches, position, rotary_dim, theta, epsilon, limits,
        )?;
        outputs.push(output);
    }
    Ok(outputs)
}

/// Errors returned by the composed reference Transformer block.
#[derive(Debug, Clone, PartialEq)]
pub enum TransformerBlockError {
    InvalidInput,
    EmptyModel,
    LayerCacheCountMismatch { layers: usize, caches: usize },
    PositionOverflow,
    ShapeMismatch,
    AllocationFailed,
    NonFiniteOutput,
    Transformer(TransformerError),
    Attention(nova_attention::AttentionError),
    Op(nova_ops::OpError),
    Tensor(nova_tensor::TensorError),
}
impl From<TransformerError> for TransformerBlockError { fn from(v: TransformerError) -> Self { Self::Transformer(v) } }
impl From<TransformerRuntimeError> for TransformerBlockError {
    fn from(v: TransformerRuntimeError) -> Self {
        match v { TransformerRuntimeError::Transformer(e) => Self::Transformer(e),
            TransformerRuntimeError::Attention(e) => Self::Attention(e) }
    }
}
impl From<nova_attention::AttentionError> for TransformerBlockError { fn from(v: nova_attention::AttentionError) -> Self { Self::Attention(v) } }
impl From<nova_ops::OpError> for TransformerBlockError { fn from(v: nova_ops::OpError) -> Self { Self::Op(v) } }
impl From<nova_tensor::TensorError> for TransformerBlockError { fn from(v: nova_tensor::TensorError) -> Self { Self::Tensor(v) } }
impl fmt::Display for TransformerBlockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for TransformerBlockError {}

/// A query may attend to its own or earlier key positions, never future keys.
pub fn causal_attention_allowed(query_position: usize, key_position: usize) -> bool {
    key_position <= query_position
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova_tensor::{TensorF32, TensorLimits};

    fn limits() -> TensorLimits { TensorLimits { max_elements: 4096, max_bytes: 16 * 1024 } }

    #[test]
    fn gqa_maps_consecutive_query_heads_to_shared_kv_heads() {
        let layout = GqaLayout::new(8, 2, 64).unwrap();
        assert_eq!(layout.queries_per_kv(), 4);
        let mapping: Vec<_> = (0..8).map(|h| layout.kv_head_for_query(h).unwrap()).collect();
        assert_eq!(mapping, vec![0, 0, 0, 0, 1, 1, 1, 1]);
        assert_eq!(layout.query_range_for_kv(1), Some(4..8));
        assert_eq!(layout.kv_head_for_query(8), None);
        assert_eq!(layout.query_range_for_kv(2), None);
    }

    #[test]
    fn supports_mha_and_mqa_as_gqa_special_cases() {
        assert_eq!(GqaLayout::new(4, 4, 32).unwrap().queries_per_kv(), 1);
        assert_eq!(GqaLayout::new(4, 1, 32).unwrap().queries_per_kv(), 4);
    }

    #[test]
    fn rejects_invalid_gqa_dimensions() {
        assert_eq!(GqaLayout::new(0, 1, 8), Err(TransformerError::ZeroDimension));
        assert_eq!(GqaLayout::new(6, 4, 8), Err(TransformerError::InvalidHeadGrouping { query_heads: 6, kv_heads: 4 }));
        assert_eq!(GqaLayout::new(2, 3, 8), Err(TransformerError::InvalidHeadGrouping { query_heads: 2, kv_heads: 3 }));
    }

    #[test]
    fn rope_rotates_adjacent_pair_and_preserves_norm() {
        let mut x = [1.0, 0.0];
        apply_rope(&mut x, 1, 2, 1, 2, 10_000.0).unwrap();
        assert!((x[0] - 1.0f32.cos()).abs() < 1e-6);
        assert!((x[1] - 1.0f32.sin()).abs() < 1e-6);
        assert!((x[0] * x[0] + x[1] * x[1] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn rope_rotates_each_head_and_preserves_non_rotary_tail() {
        let mut x = [1.0, 0.0, 7.0, 0.0, 1.0, 9.0];
        apply_rope(&mut x, 2, 3, 1, 2, 10_000.0).unwrap();
        assert!((x[0] - 1.0f32.cos()).abs() < 1e-6);
        assert!((x[1] - 1.0f32.sin()).abs() < 1e-6);
        assert_eq!(x[2], 7.0);
        assert!((x[3] + 1.0f32.sin()).abs() < 1e-6);
        assert!((x[4] - 1.0f32.cos()).abs() < 1e-6);
        assert_eq!(x[5], 9.0);
    }

    #[test]
    fn rope_rejects_bad_shapes_and_parameters() {
        assert!(matches!(apply_rope(&mut [1.0, 2.0], 1, 2, 0, 3, 10_000.0), Err(TransformerError::InvalidRotaryDimension { .. })));
        assert_eq!(apply_rope(&mut [1.0, 2.0], 1, 2, 0, 1, 10_000.0), Err(TransformerError::RotaryDimensionMustBeEven));
        assert_eq!(apply_rope(&mut [1.0, 2.0], 1, 2, 0, 2, 1.0), Err(TransformerError::InvalidTheta));
        assert_eq!(apply_rope(&mut [1.0], 1, 2, 0, 2, 10_000.0), Err(TransformerError::ShapeMismatch));
    }

    #[test]
    fn rejects_non_finite_rope_values() {
        assert_eq!(apply_rope(&mut [f32::NAN, 0.0], 1, 2, 0, 2, 10_000.0), Err(TransformerError::NonFiniteInput));
    }

    #[test]
    fn rotated_kv_append_then_gqa_attention_uses_rotated_keys() {
        let layout = GqaLayout::new(1, 1, 2).unwrap();
        let mut cache = nova_attention::KVCache::new(1, 2, 2, 64).unwrap();
        append_rotated_kv(&mut cache, &[1., 0.], &[10., 0.], 0, layout, 2, 10_000.0).unwrap();
        append_rotated_kv(&mut cache, &[1., 0.], &[0., 20.], 1, layout, 2, 10_000.0).unwrap();
        let output = attend_gqa(&cache, &[1., 0.], layout, limits()).unwrap();
        let first_score = 1.0f32 / 2.0f32.sqrt();
        let second_score = 1.0f32.cos() / 2.0f32.sqrt();
        let first_weight = first_score.exp() / (first_score.exp() + second_score.exp());
        let second_weight = 1.0 - first_weight;
        assert!((output.as_slice()[0] - 10.0 * first_weight).abs() < 1e-5);
        assert!((output.as_slice()[1] - 20.0 * second_weight).abs() < 1e-5);
    }

    #[test]
    fn failed_rope_does_not_append_to_cache() {
        let layout = GqaLayout::new(1, 1, 2).unwrap();
        let mut cache = nova_attention::KVCache::new(1, 2, 2, 64).unwrap();
        let result = append_rotated_kv(&mut cache, &[1., 0.], &[1., 0.], 0, layout, 3, 10_000.0);
        assert!(matches!(result, Err(TransformerRuntimeError::Transformer(TransformerError::InvalidRotaryDimension { .. }))));
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn validated_gqa_layout_runs_against_compact_kv_cache() {
        let layout = GqaLayout::new(4, 2, 1).unwrap();
        let mut cache = nova_attention::KVCache::new(2, 1, 1, 16).unwrap();
        cache.append(&[1., 2.], &[10., 20.]).unwrap();
        let output = attend_gqa(&cache, &[0.; 4], layout, limits()).unwrap();
        assert_eq!(output.as_slice(), &[10., 10., 20., 20.]);
    }

    #[test]
    fn gqa_layout_rejects_mismatched_cache() {
        let layout = GqaLayout::new(4, 2, 2).unwrap();
        let cache = nova_attention::KVCache::new(1, 2, 1, 16).unwrap();
        assert_eq!(attend_gqa(&cache, &[0.; 8], layout, limits()), Err(nova_attention::AttentionError::ShapeMismatch));
    }

    #[test]
    fn causal_mask_never_allows_future_keys() {
        assert!(causal_attention_allowed(3, 0));
        assert!(causal_attention_allowed(3, 3));
        assert!(!causal_attention_allowed(3, 4));
    }

    #[test]
    fn executes_a_complete_single_token_transformer_block() {
        let id = TensorF32::from_vec(&[2, 2], vec![1., 0., 0., 1.], limits()).unwrap();
        let norm = TensorF32::from_vec(&[2], vec![1., 1.], limits()).unwrap();
        let weights = TransformerBlockWeights {
            attention_norm: &norm, query: &id, key: &id, value: &id,
            attention_output: &id, feed_forward_norm: &norm,
            feed_forward_gate: &id, feed_forward_up: &id, feed_forward_down: &id,
        };
        let input = TensorF32::from_vec(&[2], vec![0.5, -0.25], limits()).unwrap();
        let mut cache = nova_attention::KVCache::new(1, 2, 4, 128).unwrap();
        let output = run_transformer_block(&input, &weights, &mut cache,
            GqaLayout::new(1, 1, 2).unwrap(), 0, 2, 10_000., 1e-5, limits()).unwrap();
        assert_eq!(output.shape(), &[2]);
        assert!(output.as_slice().iter().all(|v| v.is_finite()));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn runs_multiple_transformer_layers_with_independent_caches() {
        let id = TensorF32::from_vec(&[2, 2], vec![1., 0., 0., 1.], limits()).unwrap();
        let norm = TensorF32::from_vec(&[2], vec![1., 1.], limits()).unwrap();
        let layer_weights = || TransformerBlockWeights {
            attention_norm: &norm, query: &id, key: &id, value: &id,
            attention_output: &id, feed_forward_norm: &norm,
            feed_forward_gate: &id, feed_forward_up: &id, feed_forward_down: &id,
        };
        let layers = [
            TransformerLayer { weights: layer_weights(), layout: GqaLayout::new(1, 1, 2).unwrap() },
            TransformerLayer { weights: layer_weights(), layout: GqaLayout::new(1, 1, 2).unwrap() },
        ];
        let input = TensorF32::from_vec(&[2], vec![0.5, -0.25], limits()).unwrap();
        let mut caches = [
            nova_attention::KVCache::new(1, 2, 4, 128).unwrap(),
            nova_attention::KVCache::new(1, 2, 4, 128).unwrap(),
        ];
        let output = run_transformer_layers(&input, &layers, &mut caches,
            0, 2, 10_000., 1e-5, limits()).unwrap();
        assert_eq!(output.shape(), &[2]);
        assert!(output.as_slice().iter().all(|v| v.is_finite()));
        assert_eq!(caches[0].len(), 1);
        assert_eq!(caches[1].len(), 1);
    }

    #[test]
    fn prefill_processes_all_embeddings_and_advances_each_layer_cache() {
        let id = TensorF32::from_vec(&[2, 2], vec![1., 0., 0., 1.], limits()).unwrap();
        let norm = TensorF32::from_vec(&[2], vec![1., 1.], limits()).unwrap();
        let layer_weights = || TransformerBlockWeights {
            attention_norm: &norm, query: &id, key: &id, value: &id,
            attention_output: &id, feed_forward_norm: &norm,
            feed_forward_gate: &id, feed_forward_up: &id, feed_forward_down: &id,
        };
        let layers = [
            TransformerLayer { weights: layer_weights(), layout: GqaLayout::new(1, 1, 2).unwrap() },
            TransformerLayer { weights: layer_weights(), layout: GqaLayout::new(1, 1, 2).unwrap() },
        ];
        let embeddings = [
            TensorF32::from_vec(&[2], vec![0.5, -0.25], limits()).unwrap(),
            TensorF32::from_vec(&[2], vec![0.25, 0.75], limits()).unwrap(),
        ];
        let mut caches = [
            nova_attention::KVCache::new(1, 2, 4, 128).unwrap(),
            nova_attention::KVCache::new(1, 2, 4, 128).unwrap(),
        ];
        let outputs = prefill_embeddings(&embeddings, &layers, &mut caches,
            7, 2, 10_000., 1e-5, limits()).unwrap();
        assert_eq!(outputs.len(), 2);
        assert!(outputs.iter().all(|output| output.shape() == [2]
            && output.as_slice().iter().all(|v| v.is_finite())));
        assert_eq!(caches[0].len(), 2);
        assert_eq!(caches[1].len(), 2);
    }

    #[test]
    fn prefill_rejects_position_overflow_before_cache_mutation() {
        let id = TensorF32::from_vec(&[2, 2], vec![1., 0., 0., 1.], limits()).unwrap();
        let norm = TensorF32::from_vec(&[2], vec![1., 1.], limits()).unwrap();
        let layers = [TransformerLayer {
            weights: TransformerBlockWeights {
                attention_norm: &norm, query: &id, key: &id, value: &id,
                attention_output: &id, feed_forward_norm: &norm,
                feed_forward_gate: &id, feed_forward_up: &id, feed_forward_down: &id,
            },
            layout: GqaLayout::new(1, 1, 2).unwrap(),
        }];
        let embeddings = [
            TensorF32::from_vec(&[2], vec![0.5, -0.25], limits()).unwrap(),
            TensorF32::from_vec(&[2], vec![0.25, 0.75], limits()).unwrap(),
        ];
        let mut caches = [nova_attention::KVCache::new(1, 2, 4, 128).unwrap()];
        assert_eq!(prefill_embeddings(&embeddings, &layers, &mut caches,
            usize::MAX, 2, 10_000., 1e-5, limits()).unwrap_err(),
            TransformerBlockError::PositionOverflow);
        assert_eq!(caches[0].len(), 0);
    }

    #[test]
    fn model_runner_rejects_cache_count_mismatch_before_mutation() {
        let id = TensorF32::from_vec(&[2, 2], vec![1., 0., 0., 1.], limits()).unwrap();
        let norm = TensorF32::from_vec(&[2], vec![1., 1.], limits()).unwrap();
        let layers = [TransformerLayer {
            weights: TransformerBlockWeights {
                attention_norm: &norm, query: &id, key: &id, value: &id,
                attention_output: &id, feed_forward_norm: &norm,
                feed_forward_gate: &id, feed_forward_up: &id, feed_forward_down: &id,
            },
            layout: GqaLayout::new(1, 1, 2).unwrap(),
        }];
        let input = TensorF32::from_vec(&[2], vec![0.5, -0.25], limits()).unwrap();
        let mut caches: [nova_attention::KVCache; 0] = [];
        assert!(matches!(run_transformer_layers(&input, &layers, &mut caches,
            0, 2, 10_000., 1e-5, limits()),
            Err(TransformerBlockError::LayerCacheCountMismatch { layers: 1, caches: 0 })));
    }

    #[test]
    fn model_runner_rejects_empty_stack() {
        let input = TensorF32::from_vec(&[2], vec![0.5, -0.25], limits()).unwrap();
        let mut caches: [nova_attention::KVCache; 0] = [];
        assert!(matches!(run_transformer_layers(&input, &[], &mut caches,
            0, 2, 10_000., 1e-5, limits()),
            Err(TransformerBlockError::EmptyModel)));
    }

    #[test]
    fn block_shape_error_does_not_mutate_cache() {
        let id = TensorF32::from_vec(&[2, 2], vec![1., 0., 0., 1.], limits()).unwrap();
        let norm = TensorF32::from_vec(&[2], vec![1., 1.], limits()).unwrap();
        let bad = TensorF32::from_vec(&[1, 2], vec![1., 0.], limits()).unwrap();
        let weights = TransformerBlockWeights {
            attention_norm: &norm, query: &bad, key: &id, value: &id,
            attention_output: &id, feed_forward_norm: &norm,
            feed_forward_gate: &id, feed_forward_up: &id, feed_forward_down: &id,
        };
        let input = TensorF32::from_vec(&[2], vec![0.5, -0.25], limits()).unwrap();
        let mut cache = nova_attention::KVCache::new(1, 2, 4, 128).unwrap();
        assert!(matches!(run_transformer_block(&input, &weights, &mut cache,
            GqaLayout::new(1, 1, 2).unwrap(), 0, 2, 10_000., 1e-5, limits()),
            Err(TransformerBlockError::ShapeMismatch)));
        assert_eq!(cache.len(), 0);
    }
}
