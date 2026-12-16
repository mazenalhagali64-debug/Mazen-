//! Portable CPU reference kernels for NOVA.
//!
//! These routines are correctness baselines, not optimized SIMD/GPU kernels and
//! not a complete neural-network inference runtime.

/// Errors returned by reference tensor kernels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelError {
    DimensionOverflow,
    ShapeMismatch,
    AccumulatorOverflow,
}

/// Multiply two row-major matrices: A[m, k] × B[k, n] = C[m, n].
///
/// The returned vector is row-major with length m * n. No external dependencies
/// or hardware-specific instructions are required.
pub fn matmul_f32(
    a: &[f32],
    b: &[f32],
    m: usize,
    k: usize,
    n: usize,
) -> Result<Vec<f32>, KernelError> {
    let a_len = m.checked_mul(k).ok_or(KernelError::DimensionOverflow)?;
    let b_len = k.checked_mul(n).ok_or(KernelError::DimensionOverflow)?;
    let out_len = m.checked_mul(n).ok_or(KernelError::DimensionOverflow)?;

    if a.len() != a_len || b.len() != b_len {
        return Err(KernelError::ShapeMismatch);
    }

    let mut output = vec![0.0; out_len];
    for row in 0..m {
        for col in 0..n {
            let mut sum = 0.0_f32;
            for inner in 0..k {
                sum += a[row * k + inner] * b[inner * n + col];
            }
            output[row * n + col] = sum;
        }
    }
    Ok(output)
}

/// Dot product for signed 8-bit quantized vectors, dequantized by the product of scales.
///
/// Accumulation uses i64 and reports overflow instead of silently wrapping.
pub fn quantized_dot_i8(
    a: &[i8],
    b: &[i8],
    scale_a: f32,
    scale_b: f32,
) -> Result<f32, KernelError> {
    if a.len() != b.len() {
        return Err(KernelError::ShapeMismatch);
    }

    let mut accumulator = 0_i64;
    for (&left, &right) in a.iter().zip(b.iter()) {
        let product = i64::from(left) * i64::from(right);
        accumulator = accumulator
            .checked_add(product)
            .ok_or(KernelError::AccumulatorOverflow)?;
    }
    Ok(accumulator as f32 * scale_a * scale_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies_non_square_matrices() {
        let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let b = [7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
        assert_eq!(
            matmul_f32(&a, &b, 2, 3, 2).unwrap(),
            vec![58.0, 64.0, 139.0, 154.0]
        );
    }

    #[test]
    fn multiplies_a_dequantized_q4_1_weight_tensor() {
        let mut payload = vec![0x00, 0x38, 0x00, 0x3c]; // d=0.5, m=1
        payload.extend(std::iter::repeat(0x21).take(16));
        let weights = nova_quant::dequantize_tensor(
            3, &[32], &payload, nova_quant::DecodeLimits::default(),
        ).unwrap();
        let input = vec![1.0_f32; 32];
        let output = matmul_f32(&input, &weights, 1, 32, 1).unwrap();
        assert_eq!(output, vec![56.0]);
    }
    #[test]
    fn supports_zero_sized_dimensions() {
        assert_eq!(matmul_f32(&[], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 0, 3, 2).unwrap(), Vec::<f32>::new());
    }

    #[test]
    fn rejects_invalid_matrix_shapes() {
        assert_eq!(
            matmul_f32(&[1.0], &[1.0], 2, 2, 1),
            Err(KernelError::ShapeMismatch)
        );
    }

    #[test]
    fn computes_scaled_quantized_dot_product() {
        let a = [2_i8, -3, 4];
        let b = [5_i8, 6, -2];
        assert_eq!(quantized_dot_i8(&a, &b, 0.5, 0.25).unwrap(), -2.0);
    }

    #[test]
    fn rejects_quantized_shape_mismatch() {
        assert_eq!(
            quantized_dot_i8(&[1_i8], &[1_i8, 2], 1.0, 1.0),
            Err(KernelError::ShapeMismatch)
        );
    }
}
