//! Safe metadata sizing and budget accounting for NOVA model memory.
//!
//! This crate does not allocate tensor buffers or implement a KV cache. It
//! validates descriptors and accounts for caller-managed reservations.

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DType {
    F32,
    F16,
    BF16,
    I8,
    U8,
}

impl DType {
    pub const fn bytes(self) -> u64 {
        match self {
            Self::F32 => 4,
            Self::F16 | Self::BF16 => 2,
            Self::I8 | Self::U8 => 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    EmptyShape,
    ZeroDimension,
    SizeOverflow,
    InvalidKvDimensions,
    BudgetExceeded { requested: u64, available: u64 },
    UnknownReservation(u64),
}

impl fmt::Display for MemoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyShape => write!(f, "tensor shape must contain at least one dimension"),
            Self::ZeroDimension => write!(f, "tensor dimensions must be non-zero"),
            Self::SizeOverflow => write!(f, "requested byte size overflows u64"),
            Self::InvalidKvDimensions => write!(f, "KV cache dimensions and element size must be non-zero"),
            Self::BudgetExceeded { requested, available } => {
                write!(f, "memory budget exceeded: requested {requested} bytes, available {available} bytes")
            }
            Self::UnknownReservation(id) => write!(f, "unknown or already released reservation {id}"),
        }
    }
}

impl std::error::Error for MemoryError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TensorDescriptor {
    shape: Vec<u64>,
    dtype: DType,
    bytes: u64,
}

impl TensorDescriptor {
    pub fn new(shape: &[u64], dtype: DType) -> Result<Self, MemoryError> {
        if shape.is_empty() {
            return Err(MemoryError::EmptyShape);
        }
        if shape.iter().any(|&dimension| dimension == 0) {
            return Err(MemoryError::ZeroDimension);
        }
        let elements = shape.iter().try_fold(1_u64, |total, &dimension| {
            total.checked_mul(dimension).ok_or(MemoryError::SizeOverflow)
        })?;
        let bytes = elements.checked_mul(dtype.bytes()).ok_or(MemoryError::SizeOverflow)?;
        Ok(Self { shape: shape.to_vec(), dtype, bytes })
    }

    pub fn shape(&self) -> &[u64] { &self.shape }
    pub fn dtype(&self) -> DType { self.dtype }
    pub fn elements(&self) -> u64 { self.bytes / self.dtype.bytes() }
    pub fn bytes(&self) -> u64 { self.bytes }
}

/// Computes the combined key + value cache size for a decoder-only transformer.
pub fn kv_cache_bytes(
    layers: u64,
    context_tokens: u64,
    kv_heads: u64,
    head_dim: u64,
    bytes_per_element: u64,
) -> Result<u64, MemoryError> {
    if [layers, context_tokens, kv_heads, head_dim, bytes_per_element]
        .iter().any(|&value| value == 0)
    {
        return Err(MemoryError::InvalidKvDimensions);
    }

    // Two tensors (keys and values), with checked arithmetic at every step.
    [2_u64, layers, context_tokens, kv_heads, head_dim, bytes_per_element]
        .iter()
        .try_fold(1_u64, |total, &value| {
            total.checked_mul(value).ok_or(MemoryError::SizeOverflow)
        })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Reservation {
    id: u64,
    bytes: u64,
}

impl Reservation {
    pub fn bytes(self) -> u64 { self.bytes }
}

#[derive(Debug)]
pub struct MemoryBudget {
    limit: u64,
    used: u64,
    next_id: u64,
    active: HashMap<u64, u64>,
}

impl MemoryBudget {
    pub fn new(limit_bytes: u64) -> Self {
        Self { limit: limit_bytes, used: 0, next_id: 1, active: HashMap::new() }
    }

    pub fn limit(&self) -> u64 { self.limit }
    pub fn used(&self) -> u64 { self.used }
    pub fn available(&self) -> u64 { self.limit - self.used }
    pub fn active_reservations(&self) -> usize { self.active.len() }

    /// Reserves the exact metadata size of a validated tensor descriptor.
    pub fn reserve_tensor(&mut self, tensor: &TensorDescriptor) -> Result<Reservation, MemoryError> {
        self.reserve(tensor.bytes())
    }

    /// Computes and reserves the combined key/value cache budget.
    pub fn reserve_kv_cache(
        &mut self,
        layers: u64,
        context_tokens: u64,
        kv_heads: u64,
        head_dim: u64,
        bytes_per_element: u64,
    ) -> Result<Reservation, MemoryError> {
        let bytes = kv_cache_bytes(
            layers,
            context_tokens,
            kv_heads,
            head_dim,
            bytes_per_element,
        )?;
        self.reserve(bytes)
    }

    pub fn reserve(&mut self, bytes: u64) -> Result<Reservation, MemoryError> {
        let available = self.available();
        if bytes > available {
            return Err(MemoryError::BudgetExceeded { requested: bytes, available });
        }
        let id = self.next_id;
        self.next_id = self.next_id.checked_add(1).ok_or(MemoryError::SizeOverflow)?;
        self.used = self.used.checked_add(bytes).ok_or(MemoryError::SizeOverflow)?;
        self.active.insert(id, bytes);
        Ok(Reservation { id, bytes })
    }

    /// Releases a reservation exactly once. Unknown and duplicate releases fail.
    pub fn release(&mut self, reservation: Reservation) -> Result<(), MemoryError> {
        let bytes = self.active.remove(&reservation.id)
            .ok_or(MemoryError::UnknownReservation(reservation.id))?;
        // The stored amount is authoritative; never trust a caller-modified token.
        self.used -= bytes;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tensor_size_is_checked() {
        let tensor = TensorDescriptor::new(&[2, 3, 4], DType::F16).unwrap();
        assert_eq!(tensor.elements(), 24);
        assert_eq!(tensor.bytes(), 48);
    }

    #[test]
    fn rejects_empty_and_zero_dimensions() {
        assert_eq!(TensorDescriptor::new(&[], DType::F32), Err(MemoryError::EmptyShape));
        assert_eq!(TensorDescriptor::new(&[2, 0], DType::F32), Err(MemoryError::ZeroDimension));
    }

    #[test]
    fn rejects_tensor_overflow() {
        assert_eq!(
            TensorDescriptor::new(&[u64::MAX, 2], DType::F32),
            Err(MemoryError::SizeOverflow)
        );
    }

    #[test]
    fn computes_key_and_value_cache_size() {
        // 2 * 32 layers * 4096 tokens * 8 KV heads * 128 dims * 2 bytes.
        assert_eq!(kv_cache_bytes(32, 4096, 8, 128, 2).unwrap(), 536_870_912);
    }

    #[test]
    fn rejects_invalid_or_overflowing_kv_dimensions() {
        assert_eq!(kv_cache_bytes(0, 1, 1, 1, 2), Err(MemoryError::InvalidKvDimensions));
        assert_eq!(
            kv_cache_bytes(u64::MAX, 2, 1, 1, 2),
            Err(MemoryError::SizeOverflow)
        );
    }

    #[test]
    fn budget_reserve_and_release_are_accounted() {
        let mut budget = MemoryBudget::new(100);
        let reservation = budget.reserve(60).unwrap();
        assert_eq!(budget.used(), 60);
        assert_eq!(budget.available(), 40);
        budget.release(reservation).unwrap();
        assert_eq!(budget.used(), 0);
        assert_eq!(budget.active_reservations(), 0);
    }

    #[test]
    fn budget_can_reserve_tensor_descriptor_directly() {
        let tensor = TensorDescriptor::new(&[1024, 1024], DType::F16).unwrap();
        let mut budget = MemoryBudget::new(4 * 1024 * 1024);
        let reservation = budget.reserve_tensor(&tensor).unwrap();
        assert_eq!(reservation.bytes(), 2 * 1024 * 1024);
        assert_eq!(budget.used(), 2 * 1024 * 1024);
    }

    #[test]
    fn kv_cache_reservation_uses_checked_estimate() {
        let mut budget = MemoryBudget::new(1024);
        let reservation = budget.reserve_kv_cache(1, 8, 2, 8, 2).unwrap();
        assert_eq!(reservation.bytes(), 512);
        assert_eq!(budget.used(), 512);
    }

    #[test]
    fn failed_kv_reservation_does_not_change_budget() {
        let mut budget = MemoryBudget::new(100);
        assert!(budget.reserve_kv_cache(1, 100, 2, 8, 2).is_err());
        assert_eq!(budget.used(), 0);
        assert_eq!(budget.active_reservations(), 0);
    }

    #[test]
    fn budget_rejects_overcommit_and_double_release() {
        let mut budget = MemoryBudget::new(10);
        let reservation = budget.reserve(8).unwrap();
        assert_eq!(
            budget.reserve(3),
            Err(MemoryError::BudgetExceeded { requested: 3, available: 2 })
        );
        budget.release(reservation).unwrap();
        assert_eq!(budget.release(reservation), Err(MemoryError::UnknownReservation(1)));
    }
}
