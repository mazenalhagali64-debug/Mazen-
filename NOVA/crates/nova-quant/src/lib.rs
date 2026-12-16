//! Bounded GGML tensor dequantization for NOVA.
//!
//! Supported GGML types: F32 (0), F16 (1), Q4_0 (2), Q4_1 (3), Q5_0 (6), Q5_1 (7), Q8_0 (8).
//! Quantized layouts and decode order follow ggml-org/ggml's reference
//! dequantize_row_q4_0, dequantize_row_q4_1 and dequantize_row_q8_0 routines.

use std::fmt;

pub const QK4: usize = 32;
pub const QK8: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeLimits {
    pub max_elements: usize,
    pub max_output_bytes: usize,
}
impl Default for DecodeLimits {
    fn default() -> Self {
        Self { max_elements: 16 * 1024 * 1024, max_output_bytes: 64 * 1024 * 1024 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DequantError {
    EmptyShape,
    ZeroDimension,
    ShapeOverflow,
    TooManyElements { requested: usize, limit: usize },
    OutputBudgetExceeded { requested_bytes: usize, limit: usize },
    PayloadLength { expected: usize, actual: usize },
    UnsupportedType(u32),
    AllocationFailed,
}
impl fmt::Display for DequantError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyShape => write!(f, "tensor shape must not be empty"),
            Self::ZeroDimension => write!(f, "tensor dimensions must be non-zero"),
            Self::ShapeOverflow => write!(f, "tensor element count or payload size overflow"),
            Self::TooManyElements { requested, limit } => write!(f, "tensor has {requested} elements; limit is {limit}"),
            Self::OutputBudgetExceeded { requested_bytes, limit } => write!(f, "decoded output needs {requested_bytes} bytes; limit is {limit}"),
            Self::PayloadLength { expected, actual } => write!(f, "tensor payload length mismatch: expected {expected}, got {actual}"),
            Self::UnsupportedType(t) => write!(f, "GGML tensor type {t} is not supported by this decoder"),
            Self::AllocationFailed => write!(f, "could not reserve decoded tensor memory"),
        }
    }
}
impl std::error::Error for DequantError {}

fn element_count(shape: &[u64]) -> Result<usize, DequantError> {
    if shape.is_empty() { return Err(DequantError::EmptyShape); }
    let mut count = 1u64;
    for &d in shape {
        if d == 0 { return Err(DequantError::ZeroDimension); }
        count = count.checked_mul(d).ok_or(DequantError::ShapeOverflow)?;
    }
    usize::try_from(count).map_err(|_| DequantError::ShapeOverflow)
}

fn f16_to_f32(bits: u16) -> f32 {
    let sign = ((bits as u32) & 0x8000) << 16;
    let exp = ((bits >> 10) & 0x1f) as u32;
    let frac = (bits & 0x03ff) as u32;
    let out = match exp {
        0 if frac == 0 => sign,
        0 => {
            let mut mant = frac;
            let mut e = -14i32;
            while (mant & 0x0400) == 0 { mant <<= 1; e -= 1; }
            mant &= 0x03ff;
            sign | (((e + 127) as u32) << 23) | (mant << 13)
        }
        0x1f => sign | 0x7f80_0000 | (frac << 13),
        _ => sign | ((exp + 112) << 23) | (frac << 13),
    };
    f32::from_bits(out)
}

fn expected_payload_bytes(ty: u32, elements: usize) -> Result<usize, DequantError> {
    let (block_elements, block_bytes) = match ty {
        0 => (1usize, 4usize),
        1 => (1, 2),
        2 => (QK4, 18),
        3 => (QK4, 20),
        6 => (QK4, 22),
        7 => (QK4, 24),
        8 => (QK8, 34),
        other => return Err(DequantError::UnsupportedType(other)),
    };
    if elements % block_elements != 0 { return Err(DequantError::ShapeOverflow); }
    (elements / block_elements).checked_mul(block_bytes).ok_or(DequantError::ShapeOverflow)
}

/// Decodes a complete tensor payload into row-major F32 values.
///
/// The caller must pass the tensor's full shape and the exact payload bytes
/// for the GGML type. Both element count and output byte size are bounded
/// before allocating. No implicit padding or truncated blocks are accepted.
pub fn dequantize_tensor(
    ggml_type: u32,
    shape: &[u64],
    payload: &[u8],
    limits: DecodeLimits,
) -> Result<Vec<f32>, DequantError> {
    let elements = element_count(shape)?;
    if elements > limits.max_elements {
        return Err(DequantError::TooManyElements { requested: elements, limit: limits.max_elements });
    }
    let output_bytes = elements.checked_mul(std::mem::size_of::<f32>()).ok_or(DequantError::ShapeOverflow)?;
    if output_bytes > limits.max_output_bytes {
        return Err(DequantError::OutputBudgetExceeded { requested_bytes: output_bytes, limit: limits.max_output_bytes });
    }
    let expected = expected_payload_bytes(ggml_type, elements)?;
    if payload.len() != expected {
        return Err(DequantError::PayloadLength { expected, actual: payload.len() });
    }

    let mut output = Vec::new();
    output.try_reserve_exact(elements).map_err(|_| DequantError::AllocationFailed)?;

    match ggml_type {
        0 => {
            for b in payload.chunks_exact(4) {
                output.push(f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
            }
        }
        1 => {
            for b in payload.chunks_exact(2) {
                output.push(f16_to_f32(u16::from_le_bytes([b[0], b[1]])));
            }
        }
        2 => {
            for block in payload.chunks_exact(18) {
                let d = f16_to_f32(u16::from_le_bytes([block[0], block[1]]));
                for j in 0..16 {
                    let packed = block[2 + j];
                    output.push(((packed & 0x0f) as i32 - 8) as f32 * d);
                }
                for j in 0..16 {
                    let packed = block[2 + j];
                    output.push(((packed >> 4) as i32 - 8) as f32 * d);
                }
            }
        }
        3 => {
            for block in payload.chunks_exact(20) {
                let d = f16_to_f32(u16::from_le_bytes([block[0], block[1]]));
                let m = f16_to_f32(u16::from_le_bytes([block[2], block[3]]));
                for j in 0..16 {
                    let packed = block[4 + j];
                    output.push((packed & 0x0f) as f32 * d + m);
                }
                for j in 0..16 {
                    let packed = block[4 + j];
                    output.push((packed >> 4) as f32 * d + m);
                }
            }
        }
        6 => {
            for block in payload.chunks_exact(22) {
                let d = f16_to_f32(u16::from_le_bytes([block[0], block[1]]));
                let qh = u32::from_le_bytes([block[2], block[3], block[4], block[5]]);
                for j in 0..16 {
                    let packed = block[6 + j];
                    let high = ((qh >> j) & 1) << 4;
                    let value = ((packed & 0x0f) as u32 | high) as i32 - 16;
                    output.push(value as f32 * d);
                }
                for j in 0..16 {
                    let packed = block[6 + j];
                    let high = ((qh >> (j + 16)) & 1) << 4;
                    let value = ((packed >> 4) as u32 | high) as i32 - 16;
                    output.push(value as f32 * d);
                }
            }
        }
        7 => {
            for block in payload.chunks_exact(24) {
                let d = f16_to_f32(u16::from_le_bytes([block[0], block[1]]));
                let m = f16_to_f32(u16::from_le_bytes([block[2], block[3]]));
                let qh = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
                for j in 0..16 {
                    let packed = block[8 + j];
                    let high = ((qh >> j) & 1) << 4;
                    let value = ((packed & 0x0f) as u32 | high) as f32;
                    output.push(value * d + m);
                }
                for j in 0..16 {
                    let packed = block[8 + j];
                    let high = ((qh >> (j + 16)) & 1) << 4;
                    let value = ((packed >> 4) as u32 | high) as f32;
                    output.push(value * d + m);
                }
            }
        }
        8 => {
            for block in payload.chunks_exact(34) {
                let d = f16_to_f32(u16::from_le_bytes([block[0], block[1]]));
                for &q in &block[2..34] {
                    output.push((q as i8) as f32 * d);
                }
            }
        }
        other => return Err(DequantError::UnsupportedType(other)),
    }
    debug_assert_eq!(output.len(), elements);
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> DecodeLimits {
        DecodeLimits { max_elements: 1024, max_output_bytes: 4096 }
    }

    #[test]
    fn decodes_f32_little_endian() {
        let bytes = [1.5f32.to_le_bytes(), (-2.0f32).to_le_bytes()].concat();
        assert_eq!(dequantize_tensor(0, &[2], &bytes, limits()).unwrap(), vec![1.5, -2.0]);
    }

    #[test]
    fn decodes_f16_normal_subnormal_and_negative_zero() {
        let mut bytes = Vec::new();
        for h in [0x3c00u16, 0x0001, 0x8000] { bytes.extend_from_slice(&h.to_le_bytes()); }
        let got = dequantize_tensor(1, &[3], &bytes, limits()).unwrap();
        assert_eq!(got[0], 1.0);
        assert_eq!(got[1], 2f32.powi(-24));
        assert_eq!(got[2].to_bits(), (-0.0f32).to_bits());
    }

    #[test]
    fn q4_0_matches_reference_nibble_order_and_offset() {
        let mut block = vec![0x00, 0x3c]; // fp16 d = 1
        block.extend(std::iter::repeat(0x98).take(16)); // low=8 -> 0; high=9 -> 1
        let got = dequantize_tensor(2, &[32], &block, limits()).unwrap();
        assert!(got[..16].iter().all(|&v| v == 0.0));
        assert!(got[16..].iter().all(|&v| v == 1.0));
    }

    #[test]
    fn q4_1_matches_reference_affine_decode() {
        let mut block = vec![0x00, 0x38, 0x00, 0x3c]; // d=0.5, m=1
        block.extend(std::iter::repeat(0x21).take(16)); // low=1, high=2
        let got = dequantize_tensor(3, &[32], &block, limits()).unwrap();
        assert!(got[..16].iter().all(|&v| v == 1.5));
        assert!(got[16..].iter().all(|&v| v == 2.0));
    }

    #[test]
    fn q8_0_matches_signed_byte_decode() {
        let mut block = vec![0x00, 0x38]; // d=0.5
        block.push((-2i8) as u8);
        block.push(0);
        block.push(3);
        block.extend(std::iter::repeat(0u8).take(29));
        let got = dequantize_tensor(8, &[32], &block, limits()).unwrap();
        assert_eq!(&got[..3], &[-1.0, 0.0, 1.5]);
        assert!(got[3..].iter().all(|&v| v == 0.0));
    }

    #[test]
    fn q5_0_matches_reference_high_bit_planes() {
        let mut block = vec![0x00, 0x3c]; // d = 1
        block.extend_from_slice(&[0, 0, 0, 0]);
        block.extend(std::iter::repeat(0x10).take(16));
        let got = dequantize_tensor(6, &[32], &block, limits()).unwrap();
        assert!(got[..16].iter().all(|&v| v == -16.0));
        assert!(got[16..].iter().all(|&v| v == -15.0));
    }

    #[test]
    fn q5_1_matches_reference_affine_high_bit_planes() {
        let mut block = vec![0x00, 0x38, 0x00, 0x3c]; // d = 0.5, m = 1
        block.extend_from_slice(&[0xff, 0xff, 0xff, 0xff]); // set all fifth bits
        block.extend(std::iter::repeat(0x10).take(16));
        let got = dequantize_tensor(7, &[32], &block, limits()).unwrap();
        assert!(got[..16].iter().all(|&v| v == 9.0));
        assert!(got[16..].iter().all(|&v| v == 9.5));
    }
    #[test]
    fn rejects_wrong_payload_length() {
        assert_eq!(
            dequantize_tensor(2, &[32], &[0; 17], limits()),
            Err(DequantError::PayloadLength { expected: 18, actual: 17 })
        );
    }

    #[test]
    fn rejects_unaligned_quantized_shape() {
        assert_eq!(dequantize_tensor(2, &[31], &[0; 18], limits()), Err(DequantError::ShapeOverflow));
    }

    #[test]
    fn rejects_limits_before_allocation() {
        let small = DecodeLimits { max_elements: 16, max_output_bytes: 64 };
        assert!(matches!(dequantize_tensor(0, &[32], &[0; 128], small), Err(DequantError::TooManyElements { .. })));
        let small_bytes = DecodeLimits { max_elements: 32, max_output_bytes: 64 };
        assert!(matches!(dequantize_tensor(0, &[32], &[0; 128], small_bytes), Err(DequantError::OutputBudgetExceeded { .. })));
    }

    #[test]
    fn rejects_unsupported_type_and_zero_dimension() {
        assert_eq!(dequantize_tensor(6, &[32], &[0; 22], limits()), Err(DequantError::UnsupportedType(6)));
        assert_eq!(dequantize_tensor(0, &[0], &[], limits()), Err(DequantError::ZeroDimension));
    }
}
