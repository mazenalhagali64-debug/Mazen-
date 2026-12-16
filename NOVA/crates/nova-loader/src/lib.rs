//! Bounded bridge from validated GGUF tensor payloads to NOVA F32 tensors.
//!
//! This loads individual tensors only. It is not yet a model architecture
//! importer, tokenizer loader, or complete model loader.

use nova_format::{
    read_gguf_header, read_gguf_tensor_descriptors, stream_gguf_tensor,
    validate_gguf_metadata, GgufHeader, GgufHeaderError, GgufTensorDescriptor,
    MetadataSummary, TensorDescriptorSummary,
};
use nova_quant::{dequantize_tensor, DecodeLimits, DequantError};
use nova_tensor::{TensorError, TensorF32, TensorLimits};
use std::fmt;
use std::io::{Read, Seek};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadLimits {
    pub max_payload_bytes: usize,
    pub decode: DecodeLimits,
    pub tensor: TensorLimits,
}
impl Default for LoadLimits {
    fn default() -> Self {
        Self {
            max_payload_bytes: 64 * 1024 * 1024,
            decode: DecodeLimits::default(),
            tensor: TensorLimits::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    Format(String),
    Dequant(DequantError),
    Tensor(TensorError),
    PayloadTooLarge { requested: u64, limit: usize },
    ShapeOverflow,
    AllocationFailed,
    NonFiniteWeight,
}
impl From<DequantError> for LoadError {
    fn from(value: DequantError) -> Self { Self::Dequant(value) }
}
impl From<TensorError> for LoadError {
    fn from(value: TensorError) -> Self { Self::Tensor(value) }
}
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for LoadError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GgufIndex {
    pub header: GgufHeader,
    pub metadata: MetadataSummary,
    pub tensors: TensorDescriptorSummary,
}

/// Reads and validates the GGUF header, metadata records and tensor descriptors.
/// No tensor payloads are loaded by this function.
pub fn inspect_gguf<R: Read + Seek>(reader: &mut R) -> Result<GgufIndex, GgufHeaderError> {
    let header = read_gguf_header(reader)?;
    let metadata = validate_gguf_metadata(reader, &header)?;
    let tensors = read_gguf_tensor_descriptors(reader, &header, &metadata)?;
    Ok(GgufIndex { header, metadata, tensors })
}

/// Loads one previously validated GGUF tensor and converts it to a bounded F32 tensor.
///
/// GGUF dimensions are stored with dimension zero as the fastest-varying axis.
/// The returned row-major TensorF32 therefore reverses the dimension list while
/// preserving the underlying flattened element order.
pub fn load_tensor_f32<R: Read + Seek>(
    reader: &mut R,
    header: &GgufHeader,
    descriptor: &GgufTensorDescriptor,
    limits: LoadLimits,
) -> Result<TensorF32, LoadError> {
    if descriptor.byte_len > u64::try_from(limits.max_payload_bytes).unwrap_or(u64::MAX) {
        return Err(LoadError::PayloadTooLarge {
            requested: descriptor.byte_len,
            limit: limits.max_payload_bytes,
        });
    }

    let payload_len = usize::try_from(descriptor.byte_len)
        .map_err(|_| LoadError::ShapeOverflow)?;
    let mut payload = Vec::new();
    payload.try_reserve_exact(payload_len).map_err(|_| LoadError::AllocationFailed)?;
    let written = stream_gguf_tensor(reader, header, descriptor, &mut payload)
        .map_err(|error| LoadError::Format(error.to_string()))?;
    if written != descriptor.byte_len || payload.len() != payload_len {
        return Err(LoadError::Format("tensor payload length mismatch".into()));
    }

    let decode_limits = DecodeLimits {
        max_elements: limits.decode.max_elements.min(limits.tensor.max_elements),
        max_output_bytes: limits.decode.max_output_bytes.min(limits.tensor.max_bytes),
    };
    let decoded = dequantize_tensor(
        descriptor.ggml_type,
        &descriptor.dimensions,
        &payload,
        decode_limits,
    )?;
    drop(payload);

    if decoded.iter().any(|value| !value.is_finite()) {
        return Err(LoadError::NonFiniteWeight);
    }

    let mut shape = Vec::new();
    shape.try_reserve_exact(descriptor.dimensions.len())
        .map_err(|_| LoadError::AllocationFailed)?;
    for dimension in descriptor.dimensions.iter().rev() {
        shape.push(usize::try_from(*dimension).map_err(|_| LoadError::ShapeOverflow)?);
    }
    Ok(TensorF32::from_vec(&shape, decoded, limits.tensor)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn limits() -> LoadLimits {
        LoadLimits {
            max_payload_bytes: 1024,
            decode: DecodeLimits { max_elements: 64, max_output_bytes: 256 },
            tensor: TensorLimits { max_elements: 64, max_bytes: 256 },
        }
    }

    #[test]
    fn inspects_gguf_index_then_loads_selected_tensor() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"GGUF");
        bytes.extend_from_slice(&3u32.to_le_bytes());
        bytes.extend_from_slice(&1u64.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());

        bytes.extend_from_slice(&1u64.to_le_bytes());
        bytes.extend_from_slice(b"x");
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&2u64.to_le_bytes());
        bytes.extend_from_slice(&3u64.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());

        while bytes.len() < 96 { bytes.push(0); }
        for value in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }

        let mut reader = Cursor::new(bytes);
        let index = inspect_gguf(&mut reader).unwrap();
        assert_eq!(index.header.tensor_count, 1);
        assert_eq!(index.tensors.tensors.len(), 1);
        assert_eq!(index.tensors.tensors[0].absolute_data_start, 96);

        let tensor = load_tensor_f32(
            &mut reader, &index.header, &index.tensors.tensors[0], limits(),
        ).unwrap();
        assert_eq!(tensor.shape(), &[3, 2]);
        assert_eq!(tensor.as_slice(), &[1., 2., 3., 4., 5., 6.]);
    }

    #[test]
    fn loads_f32_payload_and_reverses_gguf_dimensions_for_row_major_tensor() {
        let values = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mut bytes = Vec::new();
        for value in values { bytes.extend_from_slice(&value.to_le_bytes()); }
        let header = GgufHeader {
            version: 3, tensor_count: 1, metadata_count: 0,
            file_len: bytes.len() as u64,
        };
        let descriptor = GgufTensorDescriptor {
            name: "test.weight".into(),
            dimensions: vec![2, 3],
            ggml_type: 0,
            relative_offset: 0,
            byte_len: bytes.len() as u64,
            absolute_data_start: 0,
        };
        let tensor = load_tensor_f32(
            &mut Cursor::new(bytes), &header, &descriptor, limits(),
        ).unwrap();
        assert_eq!(tensor.shape(), &[3, 2]);
        assert_eq!(tensor.as_slice(), &[1., 2., 3., 4., 5., 6.]);
    }

    #[test]
    fn rejects_payload_over_limit_before_reading_or_allocating() {
        let header = GgufHeader {
            version: 3, tensor_count: 1, metadata_count: 0, file_len: 64,
        };
        let descriptor = GgufTensorDescriptor {
            name: "large.weight".into(),
            dimensions: vec![32],
            ggml_type: 0,
            relative_offset: 0,
            byte_len: 128,
            absolute_data_start: 0,
        };
        let mut small = limits();
        small.max_payload_bytes = 64;
        let error = load_tensor_f32(
            &mut Cursor::new(vec![0u8; 64]), &header, &descriptor, small,
        ).unwrap_err();
        assert_eq!(error, LoadError::PayloadTooLarge { requested: 128, limit: 64 });
    }

    #[test]
    fn rejects_non_finite_f32_weights() {
        let bytes = f32::NAN.to_le_bytes().to_vec();
        let header = GgufHeader {
            version: 3, tensor_count: 1, metadata_count: 0, file_len: 4,
        };
        let descriptor = GgufTensorDescriptor {
            name: "bad.weight".into(),
            dimensions: vec![1],
            ggml_type: 0,
            relative_offset: 0,
            byte_len: 4,
            absolute_data_start: 0,
        };
        assert_eq!(
            load_tensor_f32(&mut Cursor::new(bytes), &header, &descriptor, limits()).unwrap_err(),
            LoadError::NonFiniteWeight,
        );
    }
}
