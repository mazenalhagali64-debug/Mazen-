//! Transformer building blocks for NOVA's bounded CPU reference runtime.
//! Provides RoPE, GQA head mapping, and causal-position checks. This is not yet
//! a complete Transformer layer or model inference implementation.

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
            Self::NonFiniteInput => write!(f, "RoPE input must contain only finite values"),
            Self::SizeOverflow => write!(f, "transformer dimensions overflow addressable size"),
            Self::ShapeMismatch => write!(f, "RoPE input length does not match heads * head_dim"),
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
/// Only the first rotary_dim values of each head are rotated; the tail is kept.
pub fn apply_rope(
    values: &mut [f32],
    heads: usize,
    head_dim: usize,
    position: usize,
    rotary_dim: usize,
    theta: f32,
) -> Result<(), TransformerError> {
    if heads == 0 || head_dim == 0 || rotary_dim == 0 {
        return Err(TransformerError::ZeroDimension);
    }
    if rotary_dim > head_dim {
        return Err(TransformerError::InvalidRotaryDimension { rotary_dim, head_dim });
    }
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

/// Run GQA using a KV cache and a validated head layout.
/// The cache must have exactly the layout's KV head count and head dimension.
pub fn attend_gqa(
    cache: &nova_attention::KVCache,
    query: &[f32],
    layout: GqaLayout,
    limits: nova_tensor::TensorLimits,
) -> Result<nova_tensor::TensorF32, nova_attention::AttentionError> {
    if cache.heads() != layout.kv_heads() || cache.head_dim() != layout.head_dim() {
        return Err(nova_attention::AttentionError::ShapeMismatch);
    }
    cache.attend_gqa(query, layout.query_heads(), limits)
}

/// Errors while composing RoPE, a compact KV cache, and GQA attention.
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

/// Rotate one token's KV keys with RoPE, then append keys and unmodified values.
/// The cache must contain exactly the KV heads described by the GQA layout.
/// A failed validation or rotation leaves the cache unchanged.
pub fn append_rotated_kv(
    cache: &mut nova_attention::KVCache,
    keys: &[f32],
    values: &[f32],
    position: usize,
    layout: GqaLayout,
    rotary_dim: usize,
    theta: f32,
) -> Result<(), TransformerRuntimeError> {
    if cache.heads() != layout.kv_heads() || cache.head_dim() != layout.head_dim() {
        return Err(TransformerRuntimeError::Attention(nova_attention::AttentionError::ShapeMismatch));
    }
    let expected = layout.kv_heads().checked_mul(layout.head_dim())
        .ok_or(TransformerError::SizeOverflow)?;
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

/// A query may attend to its own or earlier key positions, never future keys.
pub fn causal_attention_allowed(query_position: usize, key_position: usize) -> bool {
    key_position <= query_position
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let output = attend_gqa(&cache, &[1., 0.], layout, nova_tensor::TensorLimits::default()).unwrap();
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
        let output = attend_gqa(&cache, &[0.; 4], layout, nova_tensor::TensorLimits::default()).unwrap();
        assert_eq!(output.as_slice(), &[10., 10., 20., 20.]);
    }

    #[test]
    fn gqa_layout_rejects_mismatched_cache() {
        let layout = GqaLayout::new(4, 2, 2).unwrap();
        let cache = nova_attention::KVCache::new(1, 2, 1, 16).unwrap();
        assert_eq!(attend_gqa(&cache, &[0.; 8], layout, nova_tensor::TensorLimits::default()), Err(nova_attention::AttentionError::ShapeMismatch));
    }

    #[test]
    fn causal_mask_never_allows_future_keys() {
        assert!(causal_attention_allowed(3, 0));
        assert!(causal_attention_allowed(3, 3));
        assert!(!causal_attention_allowed(3, 4));
    }
}
