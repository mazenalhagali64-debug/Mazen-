//! First bounded neural-network operations built on NOVA tensors.

use nova_kernels::{matmul_f32, KernelError};
use nova_tensor::{TensorError, TensorF32, TensorLimits};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpError {
    Tensor(TensorError),
    Kernel(KernelError),
    ShapeMismatch,
    AllocationFailed,
}
impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tensor(e) => write!(f, "tensor error: {e}"),
            Self::Kernel(e) => write!(f, "kernel error: {e:?}"),
            Self::ShapeMismatch => write!(f, "operation tensor shapes do not match"),
            Self::AllocationFailed => write!(f, "operation temporary allocation failed"),
        }
    }
}
impl std::error::Error for OpError {}
impl From<TensorError> for OpError { fn from(value: TensorError) -> Self { Self::Tensor(value) } }
impl From<KernelError> for OpError { fn from(value: KernelError) -> Self { Self::Kernel(value) } }

/// Computes y = W*x + b, where W has shape [output_features, input_features].
pub fn linear(
    input: &TensorF32,
    weights: &TensorF32,
    bias: Option<&TensorF32>,
    limits: TensorLimits,
) -> Result<TensorF32, OpError> {
    if input.rank() != 1 || weights.rank() != 2 || weights.shape()[1] != input.shape()[0] {
        return Err(OpError::ShapeMismatch);
    }
    let output_features = weights.shape()[0];
    if let Some(b) = bias {
        if b.rank() != 1 || b.shape()[0] != output_features {
            return Err(OpError::ShapeMismatch);
        }
    }

    // nova-kernels uses [m,k] x [k,n], while model weights are [out,in].
    // Materialize a bounded transpose for the portable reference kernel.
    let mut transposed = Vec::new();
    transposed.try_reserve_exact(weights.len()).map_err(|_| OpError::AllocationFailed)?;
    for input_index in 0..input.shape()[0] {
        for output_index in 0..output_features {
            transposed.push(weights.as_slice()[output_index * input.shape()[0] + input_index]);
        }
    }

    let mut result = matmul_f32(
        input.as_slice(),
        &transposed,
        1,
        input.shape()[0],
        output_features,
    )?;
    if let Some(b) = bias {
        for (value, offset) in result.iter_mut().zip(b.as_slice()) { *value += *offset; }
    }
    Ok(TensorF32::from_vec(&[output_features], result, limits)?)
}

/// Looks up one token embedding from a [vocabulary, embedding_dim] table.
pub fn embedding(
    table: &TensorF32,
    token_id: usize,
    limits: TensorLimits,
) -> Result<TensorF32, OpError> {
    if table.rank() != 2 { return Err(OpError::ShapeMismatch); }
    let row = table.row(token_id)?;
    let mut values = Vec::new();
    values.try_reserve_exact(row.len()).map_err(|_| OpError::AllocationFailed)?;
    values.extend_from_slice(row);
    Ok(TensorF32::from_vec(&[row.len()], values, limits)?)
}


/// Applies RMS normalization to a vector: x * rsqrt(mean(x*x) + epsilon) * scale.
pub fn rms_norm(
    input: &TensorF32,
    scale: &TensorF32,
    epsilon: f32,
    limits: TensorLimits,
) -> Result<TensorF32, OpError> {
    if input.rank() != 1 || scale.rank() != 1 || input.shape() != scale.shape()
        || !epsilon.is_finite() || epsilon <= 0.0 {
        return Err(OpError::ShapeMismatch);
    }
    let mean_square = input.as_slice().iter()
        .map(|&v| v * v)
        .sum::<f32>() / input.len() as f32;
    let inverse_rms = (mean_square + epsilon).sqrt().recip();
    let mut output = Vec::new();
    output.try_reserve_exact(input.len()).map_err(|_| OpError::AllocationFailed)?;
    for (&value, &gain) in input.as_slice().iter().zip(scale.as_slice()) {
        output.push(value * inverse_rms * gain);
    }
    Ok(TensorF32::from_vec(input.shape(), output, limits)?)
}

/// Applies the SiLU activation element-wise: x / (1 + exp(-x)).
pub fn silu(input: &TensorF32, limits: TensorLimits) -> Result<TensorF32, OpError> {
    let mut output = Vec::new();
    output.try_reserve_exact(input.len()).map_err(|_| OpError::AllocationFailed)?;
    output.extend(input.as_slice().iter().map(|&x| x / (1.0 + (-x).exp())));
    Ok(TensorF32::from_vec(input.shape(), output, limits)?)
}

/// Adds two tensors with identical shapes (residual connection).
pub fn residual_add(
    left: &TensorF32,
    right: &TensorF32,
    limits: TensorLimits,
) -> Result<TensorF32, OpError> {
    if left.shape() != right.shape() { return Err(OpError::ShapeMismatch); }
    let mut output = Vec::new();
    output.try_reserve_exact(left.len()).map_err(|_| OpError::AllocationFailed)?;
    output.extend(left.as_slice().iter().zip(right.as_slice()).map(|(&a, &b)| a + b));
    Ok(TensorF32::from_vec(left.shape(), output, limits)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova_quant::{dequantize_tensor, DecodeLimits};

    fn limits() -> TensorLimits {
        TensorLimits { max_elements: 4096, max_bytes: 16 * 1024 }
    }

    #[test]
    fn runs_linear_with_bias() {
        let input = TensorF32::from_vec(&[2], vec![2., 3.], limits()).unwrap();
        // Two output rows: [1,2] and [3,4].
        let weights = TensorF32::from_vec(&[2, 2], vec![1., 2., 3., 4.], limits()).unwrap();
        let bias = TensorF32::from_vec(&[2], vec![0.5, -1.], limits()).unwrap();
        let output = linear(&input, &weights, Some(&bias), limits()).unwrap();
        assert_eq!(output.as_slice(), &[8.5, 17.]);
    }

    #[test]
    fn performs_embedding_lookup() {
        let table = TensorF32::from_vec(&[3, 2], vec![1., 2., 3., 4., 5., 6.], limits()).unwrap();
        let output = embedding(&table, 1, limits()).unwrap();
        assert_eq!(output.as_slice(), &[3., 4.]);
    }

    #[test]
    fn rejects_incompatible_linear_shapes() {
        let input = TensorF32::from_vec(&[3], vec![1., 2., 3.], limits()).unwrap();
        let weights = TensorF32::from_vec(&[2, 2], vec![1.; 4], limits()).unwrap();
        assert_eq!(linear(&input, &weights, None, limits()).unwrap_err(), OpError::ShapeMismatch);
    }


    #[test]
    fn applies_rms_norm_with_unit_scale() {
        let input = TensorF32::from_vec(&[2], vec![3., 4.], limits()).unwrap();
        let scale = TensorF32::from_vec(&[2], vec![1., 1.], limits()).unwrap();
        let output = rms_norm(&input, &scale, 1e-5, limits()).unwrap();
        assert!((output.as_slice()[0] - 0.848528).abs() < 1e-5);
        assert!((output.as_slice()[1] - 1.131371).abs() < 1e-5);
    }

    #[test]
    fn applies_silu_activation() {
        let input = TensorF32::from_vec(&[3], vec![-2., 0., 2.], limits()).unwrap();
        let output = silu(&input, limits()).unwrap();
        assert!(output.as_slice()[0] < 0.0);
        assert_eq!(output.as_slice()[1], 0.0);
        assert!((output.as_slice()[2] - 1.761594).abs() < 1e-5);
    }

    #[test]
    fn adds_residual_tensors() {
        let left = TensorF32::from_vec(&[2, 2], vec![1., 2., 3., 4.], limits()).unwrap();
        let right = TensorF32::from_vec(&[2, 2], vec![4., 3., 2., 1.], limits()).unwrap();
        let output = residual_add(&left, &right, limits()).unwrap();
        assert_eq!(output.as_slice(), &[5., 5., 5., 5.]);
    }

    #[test]
    fn decodes_quantized_weights_then_runs_linear() {
        let mut payload = vec![0x00, 0x38, 0x00, 0x3c]; // Q4_1: d=0.5, m=1
        payload.extend(std::iter::repeat(0x21).take(16));
        let decoded = dequantize_tensor(3, &[32], &payload, DecodeLimits::default()).unwrap();
        let weights = TensorF32::from_vec(&[1, 32], decoded, limits()).unwrap();
        let input = TensorF32::from_vec(&[32], vec![1.; 32], limits()).unwrap();
        let output = linear(&input, &weights, None, limits()).unwrap();
        assert_eq!(output.as_slice(), &[56.]);
    }
}
