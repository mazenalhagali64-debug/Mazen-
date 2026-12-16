//! Bounded, owned row-major F32 tensors for NOVA's CPU reference runtime.
//!
//! This is an actual host-memory buffer, unlike nova-memory's accounting-only
//! descriptors. Allocation is bounded by caller-supplied limits and uses
//! fallible reservation before initializing storage.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TensorLimits {
    pub max_elements: usize,
    pub max_bytes: usize,
}

impl Default for TensorLimits {
    fn default() -> Self {
        Self {
            max_elements: 16 * 1024 * 1024,
            max_bytes: 64 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TensorError {
    EmptyShape,
    ZeroDimension,
    ShapeOverflow,
    TooManyElements { requested: usize, limit: usize },
    ByteLimitExceeded { requested: usize, limit: usize },
    DataLength { expected: usize, actual: usize },
    AllocationFailed,
    RankMismatch,
    IndexOutOfBounds,
}

impl fmt::Display for TensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyShape => write!(f, "tensor shape must not be empty"),
            Self::ZeroDimension => write!(f, "tensor dimensions must be non-zero"),
            Self::ShapeOverflow => write!(f, "tensor shape or byte size overflow"),
            Self::TooManyElements { requested, limit } => write!(f, "tensor needs {requested} elements; limit is {limit}"),
            Self::ByteLimitExceeded { requested, limit } => write!(f, "tensor needs {requested} bytes; limit is {limit}"),
            Self::DataLength { expected, actual } => write!(f, "tensor data length mismatch: expected {expected}, got {actual}"),
            Self::AllocationFailed => write!(f, "unable to reserve tensor memory"),
            Self::RankMismatch => write!(f, "index rank does not match tensor rank"),
            Self::IndexOutOfBounds => write!(f, "tensor index is out of bounds"),
        }
    }
}
impl std::error::Error for TensorError {}

fn checked_elements(shape: &[usize], limits: TensorLimits) -> Result<usize, TensorError> {
    if shape.is_empty() { return Err(TensorError::EmptyShape); }
    if shape.iter().any(|&d| d == 0) { return Err(TensorError::ZeroDimension); }
    let count = shape.iter().try_fold(1usize, |n, &d| n.checked_mul(d))
        .ok_or(TensorError::ShapeOverflow)?;
    if count > limits.max_elements {
        return Err(TensorError::TooManyElements { requested: count, limit: limits.max_elements });
    }
    let bytes = count.checked_mul(std::mem::size_of::<f32>())
        .ok_or(TensorError::ShapeOverflow)?;
    if bytes > limits.max_bytes {
        return Err(TensorError::ByteLimitExceeded { requested: bytes, limit: limits.max_bytes });
    }
    Ok(count)
}

/// Contiguous row-major F32 tensor with owned host-memory storage.
#[derive(Debug, Clone, PartialEq)]
pub struct TensorF32 {
    shape: Vec<usize>,
    data: Vec<f32>,
}

impl TensorF32 {
    pub fn from_vec(
        shape: &[usize],
        data: Vec<f32>,
        limits: TensorLimits,
    ) -> Result<Self, TensorError> {
        let expected = checked_elements(shape, limits)?;
        if data.len() != expected {
            return Err(TensorError::DataLength { expected, actual: data.len() });
        }
        let mut owned_shape = Vec::new();
        owned_shape.try_reserve_exact(shape.len()).map_err(|_| TensorError::AllocationFailed)?;
        owned_shape.extend_from_slice(shape);
        Ok(Self { shape: owned_shape, data })
    }

    pub fn zeros(shape: &[usize], limits: TensorLimits) -> Result<Self, TensorError> {
        let count = checked_elements(shape, limits)?;
        let mut data = Vec::new();
        data.try_reserve_exact(count).map_err(|_| TensorError::AllocationFailed)?;
        data.resize(count, 0.0);
        Self::from_vec(shape, data, limits)
    }

    pub fn shape(&self) -> &[usize] { &self.shape }
    pub fn rank(&self) -> usize { self.shape.len() }
    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    pub fn byte_len(&self) -> usize { self.data.len() * std::mem::size_of::<f32>() }
    pub fn as_slice(&self) -> &[f32] { &self.data }
    pub fn as_mut_slice(&mut self) -> &mut [f32] { &mut self.data }

    /// Converts a multidimensional index to a row-major flat offset.
    pub fn offset(&self, indices: &[usize]) -> Result<usize, TensorError> {
        if indices.len() != self.rank() { return Err(TensorError::RankMismatch); }
        let mut offset = 0usize;
        for (&index, &dimension) in indices.iter().zip(self.shape.iter()) {
            if index >= dimension { return Err(TensorError::IndexOutOfBounds); }
            offset = offset.checked_mul(dimension)
                .and_then(|v| v.checked_add(index))
                .ok_or(TensorError::ShapeOverflow)?;
        }
        Ok(offset)
    }

    pub fn get(&self, indices: &[usize]) -> Result<f32, TensorError> {
        Ok(self.data[self.offset(indices)?])
    }

    pub fn set(&mut self, indices: &[usize], value: f32) -> Result<(), TensorError> {
        let offset = self.offset(indices)?;
        self.data[offset] = value;
        Ok(())
    }

    /// Returns one contiguous row from a rank-2 tensor.
    pub fn row(&self, row: usize) -> Result<&[f32], TensorError> {
        if self.rank() != 2 { return Err(TensorError::RankMismatch); }
        let columns = self.shape[1];
        if row >= self.shape[0] { return Err(TensorError::IndexOutOfBounds); }
        let start = row * columns;
        Ok(&self.data[start..start + columns])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> TensorLimits {
        TensorLimits { max_elements: 1024, max_bytes: 4096 }
    }

    #[test]
    fn creates_and_indexes_row_major_tensor() {
        let mut tensor = TensorF32::from_vec(&[2, 3], vec![0., 1., 2., 3., 4., 5.], limits()).unwrap();
        assert_eq!(tensor.get(&[1, 2]).unwrap(), 5.0);
        tensor.set(&[0, 2], 9.0).unwrap();
        assert_eq!(tensor.as_slice(), &[0., 1., 9., 3., 4., 5.]);
        assert_eq!(tensor.row(1).unwrap(), &[3., 4., 5.]);
        assert_eq!(tensor.byte_len(), 24);
    }

    #[test]
    fn allocates_zeroed_storage_within_budget() {
        let tensor = TensorF32::zeros(&[2, 4], limits()).unwrap();
        assert_eq!(tensor.as_slice(), &[0.; 8]);
    }

    #[test]
    fn rejects_invalid_shapes_and_data_lengths() {
        assert_eq!(TensorF32::zeros(&[], limits()).unwrap_err(), TensorError::EmptyShape);
        assert_eq!(TensorF32::zeros(&[2, 0], limits()).unwrap_err(), TensorError::ZeroDimension);
        assert_eq!(
            TensorF32::from_vec(&[2, 2], vec![1.], limits()).unwrap_err(),
            TensorError::DataLength { expected: 4, actual: 1 }
        );
    }

    #[test]
    fn enforces_element_and_byte_limits_before_allocation() {
        let tiny = TensorLimits { max_elements: 2, max_bytes: 8 };
        assert!(matches!(TensorF32::zeros(&[3], tiny), Err(TensorError::TooManyElements { .. })));
        let bytes = TensorLimits { max_elements: 10, max_bytes: 8 };
        assert!(matches!(TensorF32::zeros(&[3], bytes), Err(TensorError::ByteLimitExceeded { .. })));
    }

    #[test]
    fn validates_index_rank_and_bounds() {
        let tensor = TensorF32::zeros(&[2, 3], limits()).unwrap();
        assert_eq!(tensor.offset(&[1]), Err(TensorError::RankMismatch));
        assert_eq!(tensor.offset(&[2, 0]), Err(TensorError::IndexOutOfBounds));
    }
}
