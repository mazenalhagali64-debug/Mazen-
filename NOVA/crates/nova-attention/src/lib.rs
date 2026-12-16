//! Bounded CPU reference attention and an owned append-only KV cache.
//!
//! Layout is token-major, then head, then head dimension. This implementation
//! handles one query token across multiple heads; it is not a full transformer.

use nova_tensor::{TensorError, TensorF32, TensorLimits};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttentionError {
    ZeroDimension,
    CapacityExceeded { capacity: usize },
    ShapeMismatch,
    SizeOverflow,
    AllocationFailed,
    MemoryBudgetExceeded { requested: usize, limit: usize },
    NonFiniteValue,
    Tensor(TensorError),
}
impl fmt::Display for AttentionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimension => write!(f, "attention dimensions and capacity must be non-zero"),
            Self::CapacityExceeded { capacity } => write!(f, "KV cache capacity of {capacity} tokens exceeded"),
            Self::ShapeMismatch => write!(f, "query, key, value or cache dimensions do not match"),
            Self::SizeOverflow => write!(f, "KV cache size calculation overflowed"),
            Self::AllocationFailed => write!(f, "unable to reserve KV cache or attention memory"),
            Self::MemoryBudgetExceeded { requested, limit } => write!(f, "KV cache requires {requested} bytes; budget is {limit}"),
            Self::NonFiniteValue => write!(f, "attention inputs must contain only finite values"),
            Self::Tensor(e) => write!(f, "tensor error: {e}"),
        }
    }
}
impl std::error::Error for AttentionError {}
impl From<TensorError> for AttentionError {
    fn from(value: TensorError) -> Self { Self::Tensor(value) }
}

/// Owned F32 key/value storage for one layer.
/// Each appended token contributes [heads * head_dim] key values and values.
#[derive(Debug, Clone)]
pub struct KVCache {
    heads: usize,
    head_dim: usize,
    capacity: usize,
    len: usize,
    reserved_bytes: usize,
    keys: Vec<f32>,
    values: Vec<f32>,
}

impl KVCache {
    pub fn new(
        heads: usize,
        head_dim: usize,
        capacity: usize,
        max_bytes: usize,
    ) -> Result<Self, AttentionError> {
        if heads == 0 || head_dim == 0 || capacity == 0 {
            return Err(AttentionError::ZeroDimension);
        }
        let per_token = heads.checked_mul(head_dim).ok_or(AttentionError::SizeOverflow)?;
        let elements = per_token.checked_mul(capacity).ok_or(AttentionError::SizeOverflow)?;
        let bytes = elements.checked_mul(2)
            .and_then(|n| n.checked_mul(std::mem::size_of::<f32>()))
            .ok_or(AttentionError::SizeOverflow)?;
        if bytes > max_bytes {
            return Err(AttentionError::MemoryBudgetExceeded { requested: bytes, limit: max_bytes });
        }
        let mut keys = Vec::new();
        let mut values = Vec::new();
        keys.try_reserve_exact(elements).map_err(|_| AttentionError::AllocationFailed)?;
        values.try_reserve_exact(elements).map_err(|_| AttentionError::AllocationFailed)?;
        Ok(Self { heads, head_dim, capacity, len: 0, reserved_bytes: bytes, keys, values })
    }

    pub fn heads(&self) -> usize { self.heads }
    pub fn head_dim(&self) -> usize { self.head_dim }
    pub fn capacity(&self) -> usize { self.capacity }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    /// Logical bytes reserved for the complete fixed-capacity key and value arrays.
    pub fn bytes_reserved(&self) -> usize { self.reserved_bytes }

    /// Bytes currently populated by appended key/value entries.
    pub fn bytes_used(&self) -> usize {
        (self.keys.len() + self.values.len()) * std::mem::size_of::<f32>()
    }

    /// Append all heads for exactly one token. Failure leaves the cache unchanged.
    pub fn append(&mut self, keys: &[f32], values: &[f32]) -> Result<(), AttentionError> {
        if keys.len() != self.heads * self.head_dim || values.len() != keys.len() {
            return Err(AttentionError::ShapeMismatch);
        }
        if keys.iter().chain(values.iter()).any(|v| !v.is_finite()) {
            return Err(AttentionError::NonFiniteValue);
        }
        if self.len == self.capacity {
            return Err(AttentionError::CapacityExceeded { capacity: self.capacity });
        }
        self.keys.extend_from_slice(keys);
        self.values.extend_from_slice(values);
        self.len += 1;
        Ok(())
    }

    fn key(&self, token: usize, head: usize) -> &[f32] {
        let start = (token * self.heads + head) * self.head_dim;
        &self.keys[start..start + self.head_dim]
    }
    fn value(&self, token: usize, head: usize) -> &[f32] {
        let start = (token * self.heads + head) * self.head_dim;
        &self.values[start..start + self.head_dim]
    }

    /// Scaled dot-product attention for one query per head over all cached tokens.
    /// Returns [heads, head_dim], using numerically stable softmax.
    pub fn attend(
        &self,
        query: &[f32],
        limits: TensorLimits,
    ) -> Result<TensorF32, AttentionError> {
        let expected = self.heads.checked_mul(self.head_dim)
            .ok_or(AttentionError::SizeOverflow)?;
        if query.len() != expected || self.len == 0 {
            return Err(AttentionError::ShapeMismatch);
        }
        // TensorF32 validates the caller's output budget before allocating.
        let mut output = TensorF32::zeros(&[self.heads, self.head_dim], limits)?;
        let mut scores = Vec::new();
        scores.try_reserve_exact(self.len).map_err(|_| AttentionError::AllocationFailed)?;

        if query.iter().any(|v| !v.is_finite()) {
            return Err(AttentionError::NonFiniteValue);
        }
        let scale = (self.head_dim as f32).sqrt().recip();
        for head in 0..self.heads {
            scores.clear();
            let q = &query[head * self.head_dim..(head + 1) * self.head_dim];
            let mut max_score = f32::NEG_INFINITY;
            for token in 0..self.len {
                let key = self.key(token, head);
                let score = q.iter().zip(key).map(|(&a, &b)| a * b).sum::<f32>() * scale;
                if !score.is_finite() { return Err(AttentionError::ShapeMismatch); }
                max_score = max_score.max(score);
                scores.push(score);
            }
            let mut denominator = 0.0f32;
            for score in &mut scores {
                *score = (*score - max_score).exp();
                denominator += *score;
            }
            if !denominator.is_finite() || denominator <= 0.0 {
                return Err(AttentionError::ShapeMismatch);
            }
            let start = head * self.head_dim;
            let head_output = &mut output.as_mut_slice()[start..start + self.head_dim];
            for (token, &weight) in scores.iter().enumerate() {
                let probability = weight / denominator;
                for (out, &v) in head_output.iter_mut().zip(self.value(token, head)) {
                    *out += probability * v;
                }
            }
        }
        Ok(output)
    }

    /// Grouped-query attention for one query token across all query heads.
    /// The cache stores KV heads; consecutive query heads share one KV head.
    /// Query layout is [query_heads, head_dim], cache layout is
    /// [tokens, kv_heads, head_dim]. Returns [query_heads, head_dim].
    pub fn attend_gqa(
        &self,
        query: &[f32],
        query_heads: usize,
        limits: TensorLimits,
    ) -> Result<TensorF32, AttentionError> {
        if query_heads == 0 || self.heads == 0 || self.head_dim == 0 {
            return Err(AttentionError::ZeroDimension);
        }
        if query_heads < self.heads || query_heads % self.heads != 0 {
            return Err(AttentionError::ShapeMismatch);
        }
        let expected = query_heads.checked_mul(self.head_dim)
            .ok_or(AttentionError::SizeOverflow)?;
        if query.len() != expected || self.len == 0 {
            return Err(AttentionError::ShapeMismatch);
        }
        if query.iter().any(|v| !v.is_finite()) {
            return Err(AttentionError::NonFiniteValue);
        }

        let mut output = TensorF32::zeros(&[query_heads, self.head_dim], limits)?;
        let mut scores = Vec::new();
        scores.try_reserve_exact(self.len).map_err(|_| AttentionError::AllocationFailed)?;
        let queries_per_kv = query_heads / self.heads;
        let scale = (self.head_dim as f32).sqrt().recip();

        for query_head in 0..query_heads {
            let kv_head = query_head / queries_per_kv;
            let q_start = query_head * self.head_dim;
            let q = &query[q_start..q_start + self.head_dim];
            scores.clear();
            let mut max_score = f32::NEG_INFINITY;

            for token in 0..self.len {
                let key = self.key(token, kv_head);
                let score = q.iter().zip(key).map(|(&a, &b)| a * b).sum::<f32>() * scale;
                if !score.is_finite() { return Err(AttentionError::NonFiniteValue); }
                max_score = max_score.max(score);
                scores.push(score);
            }

            let mut denominator = 0.0f32;
            for score in &mut scores {
                *score = (*score - max_score).exp();
                denominator += *score;
            }
            if !denominator.is_finite() || denominator <= 0.0 {
                return Err(AttentionError::NonFiniteValue);
            }

            let out = &mut output.as_mut_slice()[q_start..q_start + self.head_dim];
            for (token, &weight) in scores.iter().enumerate() {
                let probability = weight / denominator;
                for (dst, &value) in out.iter_mut().zip(self.value(token, kv_head)) {
                    *dst += probability * value;
                }
            }
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_and_appends_kv_tokens() {
        let mut cache = KVCache::new(2, 2, 3, 3 * 2 * 2 * 4 * 2).unwrap();
        cache.append(&[1., 2., 3., 4.], &[5., 6., 7., 8.]).unwrap();
        cache.append(&[2., 3., 4., 5.], &[6., 7., 8., 9.]).unwrap();
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.bytes_reserved(), 3 * 2 * 2 * 2 * 4);
        assert_eq!(cache.bytes_used(), 2 * 2 * 2 * 2 * 4);
    }

    #[test]
    fn attention_single_token_returns_its_value() {
        let mut cache = KVCache::new(1, 2, 2, 64).unwrap();
        cache.append(&[1., 0.], &[3., 7.]).unwrap();
        let result = cache.attend(&[1., 0.], TensorLimits::default()).unwrap();
        assert_eq!(result.shape(), &[1, 2]);
        assert_eq!(result.as_slice(), &[3., 7.]);
    }

    #[test]
    fn attention_softmax_combines_cached_values() {
        let mut cache = KVCache::new(1, 2, 2, 128).unwrap();
        cache.append(&[1., 0.], &[2., 0.]).unwrap();
        cache.append(&[0., 1.], &[0., 2.]).unwrap();
        let result = cache.attend(&[1., 0.], TensorLimits::default()).unwrap();
        let scaled_score = 1.0f32 / 2.0f32.sqrt();
        let expected_first = scaled_score.exp() / (scaled_score.exp() + 1.0);
        assert!((result.as_slice()[0] - 2.0 * expected_first).abs() < 1e-5);
        assert!((result.as_slice()[1] - 2.0 * (1.0 - expected_first)).abs() < 1e-5);
    }

    #[test]
    fn rejects_capacity_without_mutating_cache() {
        let mut cache = KVCache::new(1, 1, 1, 8).unwrap();
        cache.append(&[1.], &[2.]).unwrap();
        assert_eq!(cache.append(&[3.], &[4.]), Err(AttentionError::CapacityExceeded { capacity: 1 }));
        assert_eq!(cache.len(), 1);
    }


    #[test]
    fn rejects_non_finite_cache_values_and_queries() {
        let mut cache = KVCache::new(1, 1, 2, 32).unwrap();
        assert_eq!(cache.append(&[f32::NAN], &[1.]), Err(AttentionError::NonFiniteValue));
        cache.append(&[1.], &[2.]).unwrap();
        assert_eq!(cache.attend(&[f32::INFINITY], TensorLimits::default()), Err(AttentionError::NonFiniteValue));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn enforces_attention_output_tensor_budget() {
        let mut cache = KVCache::new(2, 2, 1, 64).unwrap();
        cache.append(&[1.; 4], &[2.; 4]).unwrap();
        let tiny = TensorLimits { max_elements: 2, max_bytes: 8 };
        assert!(matches!(cache.attend(&[1.; 4], tiny), Err(AttentionError::Tensor(TensorError::TooManyElements { .. }))));
    }

    #[test]
    fn gqa_attention_shares_one_kv_head_across_multiple_query_heads() {
        let mut cache = KVCache::new(1, 2, 2, 64).unwrap();
        cache.append(&[1., 0.], &[3., 5.]).unwrap();
        let query = [1., 0., 0., 1.];
        let result = cache.attend_gqa(&query, 2, TensorLimits::default()).unwrap();
        assert_eq!(result.shape(), &[2, 2]);
        assert_eq!(&result.as_slice()[0..2], &[3., 5.]);
        assert_eq!(&result.as_slice()[2..4], &[3., 5.]);
    }

    #[test]
    fn gqa_attention_maps_query_groups_to_distinct_kv_heads() {
        let mut cache = KVCache::new(2, 1, 1, 16).unwrap();
        cache.append(&[1., 2.], &[10., 20.]).unwrap();
        let query = [0., 0., 0., 0.];
        let result = cache.attend_gqa(&query, 4, TensorLimits::default()).unwrap();
        assert_eq!(result.as_slice(), &[10., 10., 20., 20.]);
    }

    #[test]
    fn gqa_attention_rejects_non_divisible_head_counts() {
        let cache = KVCache::new(2, 1, 1, 16).unwrap();
        assert_eq!(cache.attend_gqa(&[0.; 3], 3, TensorLimits::default()), Err(AttentionError::ShapeMismatch));
    }

    #[test]
    fn rejects_wrong_dimensions_and_budget() {
        assert_eq!(KVCache::new(0, 1, 1, 100).unwrap_err(), AttentionError::ZeroDimension);
        assert_eq!(KVCache::new(2, 2, 4, 10).unwrap_err(), AttentionError::MemoryBudgetExceeded { requested: 128, limit: 10 });
        let mut cache = KVCache::new(1, 2, 2, 64).unwrap();
        assert_eq!(cache.append(&[1.], &[2.]), Err(AttentionError::ShapeMismatch));
        assert_eq!(cache.attend(&[1.], TensorLimits::default()), Err(AttentionError::ShapeMismatch));
    }
}
