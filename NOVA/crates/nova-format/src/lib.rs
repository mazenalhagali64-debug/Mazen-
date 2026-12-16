//! Bounded GGUF header, metadata and tensor-descriptor validator prototype.
//!
//! Validates tensor storage ranges and offers fixed-buffer payload streaming;
//! model-specific tensor mapping and full model loading live in later crates.

use std::fmt;
use std::io::{self, Read, Seek, SeekFrom};

pub const GGUF_HEADER_LEN: u64 = 24;
pub const MAX_TENSORS: u64 = 1_000_000;
pub const MAX_METADATA_ENTRIES: u64 = 1_000_000;
pub const MAX_METADATA_BYTES: u64 = 16 * 1024 * 1024;
pub const MAX_STRING_BYTES: u64 = 1024 * 1024;
pub const MAX_ARRAY_ITEMS: u64 = 1_000_000;
pub const MAX_TENSOR_DESCRIPTORS: u64 = 100_000;
pub const MAX_DESCRIPTOR_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_TENSOR_DIMS: u32 = 4;
pub const MAX_GGUF_ALIGNMENT: u32 = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GgufHeader {
    pub version: u32,
    pub tensor_count: u64,
    pub metadata_count: u64,
    pub file_len: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataSummary {
    pub entries_read: u64,
    /// Number of values seen for each GGUF metadata type ID (0 through 12).
    pub values_by_type: [u64; 13],
    pub bytes_consumed: u64,
    pub alignment: Option<u32>,
}

#[derive(Debug)]
pub enum GgufHeaderError {
    Io(io::Error),
    InvalidMagic,
    UnsupportedVersion(u32),
    FileTooShort { actual: u64 },
    TooManyTensors(u64),
    TooManyMetadataEntries(u64),
    InvalidMetadataType(u32),
    NestedArray,
    InvalidBoolean(u8),
    InvalidUtf8,
    StringTooLong(u64),
    ArrayTooLong(u64),
    MetadataBudgetExceeded,
    UnexpectedEof,
    OffsetOverflow,
    InvalidAlignment(u32), DuplicateAlignment, DuplicateMetadataKey,
    InvalidTensorDimensions(u32), UnsupportedTensorType(u32), DuplicateTensorName,
    DescriptorBudgetExceeded, MisalignedTensorOffset(u64),
    TensorDataOutOfBounds { end: u64, file_len: u64 },
    OverlappingTensorData { first_end: u64, second_start: u64 },
}

impl fmt::Display for GgufHeaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error while reading GGUF: {e}"),
            Self::InvalidMagic => write!(f, "invalid GGUF magic; expected GGUF"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported GGUF version: {v}"),
            Self::FileTooShort { actual } => write!(f, "file is too short for a GGUF header: {actual} bytes"),
            Self::TooManyTensors(n) => write!(f, "tensor count exceeds configured limit: {n}"),
            Self::TooManyMetadataEntries(n) => write!(f, "metadata count exceeds configured limit: {n}"),
            Self::InvalidMetadataType(t) => write!(f, "invalid or unsupported GGUF metadata type: {t}"),
            Self::NestedArray => write!(f, "nested GGUF metadata arrays are not supported"),
            Self::InvalidBoolean(v) => write!(f, "invalid GGUF boolean value: {v}"),
            Self::InvalidUtf8 => write!(f, "GGUF metadata string is not valid UTF-8"),
            Self::StringTooLong(n) => write!(f, "GGUF string exceeds configured limit: {n} bytes"),
            Self::ArrayTooLong(n) => write!(f, "GGUF array exceeds configured item limit: {n}"),
            Self::MetadataBudgetExceeded => write!(f, "GGUF metadata exceeds configured byte budget"),
            Self::UnexpectedEof => write!(f, "GGUF metadata extends beyond end of file"),
            Self::OffsetOverflow => write!(f, "GGUF metadata offset arithmetic overflow"),
            Self::InvalidAlignment(v) => write!(f, "invalid GGUF alignment: {v}"),
            Self::DuplicateAlignment => write!(f, "duplicate general.alignment metadata key"),
            Self::DuplicateMetadataKey => write!(f, "duplicate GGUF metadata key"),
            Self::InvalidTensorDimensions(v) => write!(f, "invalid GGUF tensor dimension count: {v}"),
            Self::UnsupportedTensorType(v) => write!(f, "unsupported GGUF tensor type: {v}"),
            Self::DuplicateTensorName => write!(f, "duplicate GGUF tensor name"),
            Self::DescriptorBudgetExceeded => write!(f, "GGUF tensor descriptors exceed byte budget"),
            Self::MisalignedTensorOffset(v) => write!(f, "GGUF tensor offset is not aligned: {v}"),
            Self::TensorDataOutOfBounds { end, file_len } => write!(f, "GGUF tensor data ends at {end}, beyond file length {file_len}"),
            Self::OverlappingTensorData { first_end, second_start } => write!(f, "GGUF tensor data ranges overlap: end {first_end}, next start {second_start}"),
        }
    }
}

impl std::error::Error for GgufHeaderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { Self::Io(e) => Some(e), _ => None }
    }
}
impl From<io::Error> for GgufHeaderError {
    fn from(value: io::Error) -> Self { Self::Io(value) }
}

pub fn read_gguf_header<R: Read + Seek>(reader: &mut R) -> Result<GgufHeader, GgufHeaderError> {
    let file_len = reader.seek(SeekFrom::End(0))?;
    if file_len < GGUF_HEADER_LEN {
        return Err(GgufHeaderError::FileTooShort { actual: file_len });
    }
    reader.seek(SeekFrom::Start(0))?;
    let mut bytes = [0u8; GGUF_HEADER_LEN as usize];
    reader.read_exact(&mut bytes)?;
    if &bytes[0..4] != b"GGUF" { return Err(GgufHeaderError::InvalidMagic); }

    let version = u32::from_le_bytes(bytes[4..8].try_into().expect("fixed slice"));
    if !(2..=3).contains(&version) { return Err(GgufHeaderError::UnsupportedVersion(version)); }
    let tensor_count = u64::from_le_bytes(bytes[8..16].try_into().expect("fixed slice"));
    let metadata_count = u64::from_le_bytes(bytes[16..24].try_into().expect("fixed slice"));
    if tensor_count > MAX_TENSORS { return Err(GgufHeaderError::TooManyTensors(tensor_count)); }
    if metadata_count > MAX_METADATA_ENTRIES { return Err(GgufHeaderError::TooManyMetadataEntries(metadata_count)); }
    Ok(GgufHeader { version, tensor_count, metadata_count, file_len })
}

struct BoundedReader<'a, R> {
    reader: &'a mut R,
    file_len: u64,
    metadata_start: u64,
}

impl<'a, R: Read + Seek> BoundedReader<'a, R> {
    fn new(reader: &'a mut R, file_len: u64) -> Result<Self, GgufHeaderError> {
        let metadata_start = reader.stream_position()?;
        Ok(Self { reader, file_len, metadata_start })
    }

    fn read<const N: usize>(&mut self) -> Result<[u8; N], GgufHeaderError> {
        let pos = self.reader.stream_position()?;
        let end = pos.checked_add(N as u64).ok_or(GgufHeaderError::OffsetOverflow)?;
        let budget_end = self.metadata_start.checked_add(MAX_METADATA_BYTES).ok_or(GgufHeaderError::OffsetOverflow)?;
        if end > self.file_len { return Err(GgufHeaderError::UnexpectedEof); }
        if end > budget_end { return Err(GgufHeaderError::MetadataBudgetExceeded); }
        let mut bytes = [0u8; N];
        self.reader.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    fn read_u32(&mut self) -> Result<u32, GgufHeaderError> {
        Ok(u32::from_le_bytes(self.read::<4>()?))
    }
    fn read_u64(&mut self) -> Result<u64, GgufHeaderError> {
        Ok(u64::from_le_bytes(self.read::<8>()?))
    }

    fn read_string(&mut self) -> Result<String, GgufHeaderError> {
        let len = self.read_u64()?;
        if len > MAX_STRING_BYTES { return Err(GgufHeaderError::StringTooLong(len)); }
        let pos = self.reader.stream_position()?;
        let end = pos.checked_add(len).ok_or(GgufHeaderError::OffsetOverflow)?;
        let budget_end = self.metadata_start.checked_add(MAX_METADATA_BYTES).ok_or(GgufHeaderError::OffsetOverflow)?;
        if end > self.file_len { return Err(GgufHeaderError::UnexpectedEof); }
        if end > budget_end { return Err(GgufHeaderError::MetadataBudgetExceeded); }
        let mut bytes = vec![0u8; len as usize];
        self.reader.read_exact(&mut bytes)?;
        String::from_utf8(bytes).map_err(|_| GgufHeaderError::InvalidUtf8)
    }

    fn skip_primitive(&mut self, ty: u32) -> Result<(), GgufHeaderError> {
        match ty {
            0 | 1 | 7 => {
                let v = self.read::<1>()?[0];
                if ty == 7 && v > 1 { return Err(GgufHeaderError::InvalidBoolean(v)); }
            }
            2 | 3 => { self.read::<2>()?; }
            4 | 5 | 6 => { self.read::<4>()?; }
            8 => { self.read_string()?; }
            10 | 11 | 12 => { self.read::<8>()?; }
            9 => return Err(GgufHeaderError::NestedArray),
            other => return Err(GgufHeaderError::InvalidMetadataType(other)),
        }
        Ok(())
    }
}

/// Validates all metadata keys and values after a successfully parsed header.
/// It retains only a compact summary, never a vector of attacker-controlled values.
/// The reader is left at the first tensor descriptor (or EOF if none follow).
pub fn validate_gguf_metadata<R: Read + Seek>(
    reader: &mut R,
    header: &GgufHeader,
) -> Result<MetadataSummary, GgufHeaderError> {
    let mut bounded = BoundedReader::new(reader, header.file_len)?;
    let mut summary = MetadataSummary { entries_read: 0, values_by_type: [0; 13], bytes_consumed: 0, alignment: None };

    for _ in 0..header.metadata_count {
        let key = bounded.read_string()?;
        let value_type = bounded.read_u32()?;
        if key == "general.alignment" {
            if summary.alignment.is_some() { return Err(GgufHeaderError::DuplicateAlignment); }
            if value_type != 4 { return Err(GgufHeaderError::InvalidAlignment(0)); }
            let value = bounded.read_u32()?;
            if value == 0 || !value.is_power_of_two() || value > MAX_GGUF_ALIGNMENT { return Err(GgufHeaderError::InvalidAlignment(value)); }
            summary.alignment = Some(value);
            summary.values_by_type[4] = summary.values_by_type[4].checked_add(1).ok_or(GgufHeaderError::OffsetOverflow)?;
            summary.entries_read += 1;
            continue;
        }
        if value_type == 9 {
            let item_type = bounded.read_u32()?;
            if item_type == 9 { return Err(GgufHeaderError::NestedArray); }
            let count = bounded.read_u64()?;
            if count > MAX_ARRAY_ITEMS { return Err(GgufHeaderError::ArrayTooLong(count)); }
            if item_type > 12 { return Err(GgufHeaderError::InvalidMetadataType(item_type)); }
            for _ in 0..count { bounded.skip_primitive(item_type)?; }
        } else {
            bounded.skip_primitive(value_type)?;
        }
        summary.values_by_type[value_type as usize] = summary.values_by_type[value_type as usize]
            .checked_add(1).ok_or(GgufHeaderError::OffsetOverflow)?;
        summary.entries_read += 1;
    }

    let end = bounded.reader.stream_position()?;
    summary.bytes_consumed = end.checked_sub(bounded.metadata_start).ok_or(GgufHeaderError::OffsetOverflow)?;
    Ok(summary)
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GgufTensorDescriptor {
    pub name: String,
    pub dimensions: Vec<u64>,
    pub ggml_type: u32,
    pub relative_offset: u64,
    pub byte_len: u64,
    pub absolute_data_start: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TensorDescriptorSummary {
    pub tensors: Vec<GgufTensorDescriptor>,
    pub alignment: u32,
    pub data_section_start: u64,
}
fn align_up(value: u64, alignment: u32) -> Result<u64, GgufHeaderError> {
    let a = alignment as u64;
    let rem = value % a;
    if rem == 0 { Ok(value) } else { value.checked_add(a-rem).ok_or(GgufHeaderError::OffsetOverflow) }
}
fn read_descriptor_string<R: Read + Seek>(reader: &mut R, file_len: u64, start: u64) -> Result<String, GgufHeaderError> {
    let mut b=[0u8;8]; let p=reader.stream_position()?; let e=p.checked_add(8).ok_or(GgufHeaderError::OffsetOverflow)?;
    if e>file_len { return Err(GgufHeaderError::UnexpectedEof); }
    if e.checked_sub(start).ok_or(GgufHeaderError::OffsetOverflow)?>MAX_DESCRIPTOR_BYTES { return Err(GgufHeaderError::DescriptorBudgetExceeded); }
    reader.read_exact(&mut b)?; let len=u64::from_le_bytes(b);
    if len==0 || len>MAX_STRING_BYTES { return Err(GgufHeaderError::StringTooLong(len)); }
    let p=reader.stream_position()?; let e=p.checked_add(len).ok_or(GgufHeaderError::OffsetOverflow)?;
    if e>file_len { return Err(GgufHeaderError::UnexpectedEof); }
    if e.checked_sub(start).ok_or(GgufHeaderError::OffsetOverflow)?>MAX_DESCRIPTOR_BYTES { return Err(GgufHeaderError::DescriptorBudgetExceeded); }
    let mut bytes=vec![0u8;len as usize]; reader.read_exact(&mut bytes)?;
    String::from_utf8(bytes).map_err(|_|GgufHeaderError::InvalidUtf8)
}


fn read_descriptor_exact<R: Read + Seek>(
    reader: &mut R, out: &mut [u8], file_len: u64, start: u64,
) -> Result<(), GgufHeaderError> {
    let pos=reader.stream_position()?;
    let end=pos.checked_add(out.len() as u64).ok_or(GgufHeaderError::OffsetOverflow)?;
    if end>file_len { return Err(GgufHeaderError::UnexpectedEof); }
    if end.checked_sub(start).ok_or(GgufHeaderError::OffsetOverflow)?>MAX_DESCRIPTOR_BYTES {
        return Err(GgufHeaderError::DescriptorBudgetExceeded);
    }
    reader.read_exact(out).map_err(|e| if e.kind()==io::ErrorKind::UnexpectedEof {
        GgufHeaderError::UnexpectedEof
    } else { GgufHeaderError::Io(e) })
}


fn ggml_storage_size(ty: u32, dimensions: &[u64]) -> Result<u64, GgufHeaderError> {
    let (block_elements, block_bytes) = match ty {
        0 => (1u64, 4u64),  // F32
        1 => (1, 2),        // F16
        2 => (32, 18),      // Q4_0: fp16 scale + 16 packed bytes
        3 => (32, 20),      // Q4_1: two fp16 values + 16 packed bytes
        6 => (32, 22),      // Q5_0: fp16 scale + 4 high bits + 16 packed bytes
        7 => (32, 24),      // Q5_1: two fp16 values + 4 high bits + 16 packed bytes
        8 => (32, 34),      // Q8_0: fp16 scale + 32 signed bytes
        other => return Err(GgufHeaderError::UnsupportedTensorType(other)),
    };
    let first = *dimensions.first().ok_or(GgufHeaderError::InvalidTensorDimensions(0))?;
    if first % block_elements != 0 {
        return Err(GgufHeaderError::InvalidTensorDimensions(dimensions.len() as u32));
    }
    let blocks_in_first = first / block_elements;
    let mut rows = 1u64;
    for &dimension in dimensions.iter().skip(1) {
        rows = rows.checked_mul(dimension).ok_or(GgufHeaderError::OffsetOverflow)?;
    }
    rows.checked_mul(blocks_in_first)
        .and_then(|v| v.checked_mul(block_bytes))
        .ok_or(GgufHeaderError::OffsetOverflow)
}

/// Reads descriptor metadata only. Weight bytes are never read or allocated.
/// Supports exact storage sizing for F32/F16 and selected GGML block types.
pub fn read_gguf_tensor_descriptors<R: Read + Seek>(
    reader: &mut R, header: &GgufHeader, metadata: &MetadataSummary,
) -> Result<TensorDescriptorSummary, GgufHeaderError> {
    let alignment=metadata.alignment.unwrap_or(32);
    if alignment==0 || !alignment.is_power_of_two() || alignment>MAX_GGUF_ALIGNMENT { return Err(GgufHeaderError::InvalidAlignment(alignment)); }
    if header.tensor_count>MAX_TENSOR_DESCRIPTORS { return Err(GgufHeaderError::TooManyTensors(header.tensor_count)); }
    let start=reader.stream_position()?;
    let mut tensors=Vec::new();
    let mut names=std::collections::HashSet::new();
    for _ in 0..header.tensor_count {
        let name=read_descriptor_string(reader,header.file_len,start)?;
        if !names.insert(name.clone()) { return Err(GgufHeaderError::DuplicateTensorName); }
        let mut b4=[0u8;4]; read_descriptor_exact(reader,&mut b4,header.file_len,start)?;
        let n_dims=u32::from_le_bytes(b4);
        if n_dims==0 || n_dims>MAX_TENSOR_DIMS { return Err(GgufHeaderError::InvalidTensorDimensions(n_dims)); }
        let mut dims=Vec::with_capacity(n_dims as usize);
        for _ in 0..n_dims {
            let mut b8=[0u8;8]; read_descriptor_exact(reader,&mut b8,header.file_len,start)?; let d=u64::from_le_bytes(b8);
            if d==0 { return Err(GgufHeaderError::InvalidTensorDimensions(n_dims)); }
            dims.push(d);
        }
        let mut bt=[0u8;4]; read_descriptor_exact(reader,&mut bt,header.file_len,start)?; let ty=u32::from_le_bytes(bt);
        let byte_len=ggml_storage_size(ty,&dims)?;
        let mut bo=[0u8;8]; read_descriptor_exact(reader,&mut bo,header.file_len,start)?; let offset=u64::from_le_bytes(bo);
        if offset % alignment as u64 != 0 { return Err(GgufHeaderError::MisalignedTensorOffset(offset)); }
        let consumed=reader.stream_position()?.checked_sub(start).ok_or(GgufHeaderError::OffsetOverflow)?;
        if consumed>MAX_DESCRIPTOR_BYTES { return Err(GgufHeaderError::DescriptorBudgetExceeded); }
        tensors.push(GgufTensorDescriptor { name, dimensions:dims, ggml_type:ty, relative_offset:offset, byte_len, absolute_data_start:0 });
    }
    let descriptor_end=reader.stream_position()?;
    let data_start=align_up(descriptor_end,alignment)?;
    if data_start>header.file_len { return Err(GgufHeaderError::UnexpectedEof); }
    let mut ranges=Vec::with_capacity(tensors.len());
    for t in &mut tensors {
        let absolute=data_start.checked_add(t.relative_offset).ok_or(GgufHeaderError::OffsetOverflow)?;
        let end=absolute.checked_add(t.byte_len).ok_or(GgufHeaderError::OffsetOverflow)?;
        if end>header.file_len { return Err(GgufHeaderError::TensorDataOutOfBounds{end,file_len:header.file_len}); }
        t.absolute_data_start=absolute;
        ranges.push((absolute,end));
    }
    ranges.sort_unstable_by_key(|range| range.0);
    for pair in ranges.windows(2) {
        if pair[1].0 < pair[0].1 {
            return Err(GgufHeaderError::OverlappingTensorData { first_end: pair[0].1, second_start: pair[1].0 });
        }
    }
    Ok(TensorDescriptorSummary { tensors, alignment, data_section_start:data_start })
}


/// Streams one already-validated tensor payload to a caller-provided sink.
/// Uses a fixed 64 KiB stack buffer, never allocates the full tensor, and
/// refuses descriptors whose declared byte range exceeds the GGUF file length.
/// The caller remains responsible for choosing an appropriate destination and
/// for any model-specific decoding or integrity checks.
pub fn stream_gguf_tensor<R: Read + Seek, W: io::Write>(
    reader: &mut R,
    header: &GgufHeader,
    tensor: &GgufTensorDescriptor,
    sink: &mut W,
) -> Result<u64, GgufHeaderError> {
    let end = tensor.absolute_data_start
        .checked_add(tensor.byte_len)
        .ok_or(GgufHeaderError::OffsetOverflow)?;
    if end > header.file_len {
        return Err(GgufHeaderError::TensorDataOutOfBounds { end, file_len: header.file_len });
    }
    reader.seek(SeekFrom::Start(tensor.absolute_data_start))?;
    let mut remaining = tensor.byte_len;
    let mut buffer = [0u8; 64 * 1024];
    let mut written = 0u64;
    while remaining > 0 {
        let take = remaining.min(buffer.len() as u64) as usize;
        reader.read_exact(&mut buffer[..take]).map_err(|e| {
            if e.kind() == io::ErrorKind::UnexpectedEof {
                GgufHeaderError::UnexpectedEof
            } else {
                GgufHeaderError::Io(e)
            }
        })?;
        sink.write_all(&buffer[..take])?;
        remaining -= take as u64;
        written = written.checked_add(take as u64).ok_or(GgufHeaderError::OffsetOverflow)?;
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn fixture(version: u32, tensors: u64, metadata: u64) -> Cursor<Vec<u8>> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"GGUF");
        bytes.extend_from_slice(&version.to_le_bytes());
        bytes.extend_from_slice(&tensors.to_le_bytes());
        bytes.extend_from_slice(&metadata.to_le_bytes());
        Cursor::new(bytes)
    }
    fn push_string(out: &mut Vec<u8>, value: &[u8]) {
        out.extend_from_slice(&(value.len() as u64).to_le_bytes());
        out.extend_from_slice(value);
    }

    #[test]
    fn parses_minimal_v3_header() {
        let mut input = fixture(3, 12, 7);
        let header = read_gguf_header(&mut input).unwrap();
        assert_eq!(header, GgufHeader { version: 3, tensor_count: 12, metadata_count: 7, file_len: 24 });
        assert_eq!(input.position(), 24);
    }
    #[test]
    fn accepts_version_two() {
        let mut input = fixture(2, 0, 0);
        assert_eq!(read_gguf_header(&mut input).unwrap().version, 2);
    }
    #[test]
    fn rejects_wrong_magic() {
        let mut input = fixture(3, 1, 1);
        input.get_mut()[0] = b'X';
        assert!(matches!(read_gguf_header(&mut input), Err(GgufHeaderError::InvalidMagic)));
    }
    #[test]
    fn rejects_truncated_header() {
        let mut input = Cursor::new(b"GGUF".to_vec());
        assert!(matches!(read_gguf_header(&mut input), Err(GgufHeaderError::FileTooShort { actual: 4 })));
    }
    #[test]
    fn rejects_unsupported_version() {
        let mut input = fixture(99, 0, 0);
        assert!(matches!(read_gguf_header(&mut input), Err(GgufHeaderError::UnsupportedVersion(99))));
    }
    #[test]
    fn rejects_excessive_tensor_count() {
        let mut input = fixture(3, MAX_TENSORS + 1, 0);
        assert!(matches!(read_gguf_header(&mut input), Err(GgufHeaderError::TooManyTensors(_))));
    }
    #[test]
    fn rejects_excessive_metadata_count() {
        let mut input = fixture(3, 0, MAX_METADATA_ENTRIES + 1);
        assert!(matches!(read_gguf_header(&mut input), Err(GgufHeaderError::TooManyMetadataEntries(_))));
    }
    #[test]
    fn accepts_counts_at_limits_without_allocating() {
        let mut input = fixture(3, MAX_TENSORS, MAX_METADATA_ENTRIES);
        let header = read_gguf_header(&mut input).unwrap();
        assert_eq!(header.tensor_count, MAX_TENSORS);
        assert_eq!(header.metadata_count, MAX_METADATA_ENTRIES);
    }
    #[test]
    fn validates_scalar_and_array_metadata() {
        let mut input = fixture(3, 0, 2);
        push_string(input.get_mut(), b"general.name");
        input.get_mut().extend_from_slice(&8u32.to_le_bytes());
        push_string(input.get_mut(), b"tiny-model");
        push_string(input.get_mut(), b"tokenizer.tokens");
        input.get_mut().extend_from_slice(&9u32.to_le_bytes());
        input.get_mut().extend_from_slice(&8u32.to_le_bytes());
        input.get_mut().extend_from_slice(&2u64.to_le_bytes());
        push_string(input.get_mut(), b"a");
        push_string(input.get_mut(), b"b");
        let header = read_gguf_header(&mut input).unwrap();
        let summary = validate_gguf_metadata(&mut input, &header).unwrap();
        assert_eq!(summary.entries_read, 2);
        assert_eq!(summary.values_by_type[8], 1);
        assert_eq!(summary.values_by_type[9], 1);
        assert_eq!(summary.bytes_consumed, (input.position() - GGUF_HEADER_LEN));
    }
    #[test]
    fn rejects_invalid_utf8_metadata_key() {
        let mut input = fixture(3, 0, 1);
        push_string(input.get_mut(), &[0xff]);
        let header = read_gguf_header(&mut input).unwrap();
        assert!(matches!(validate_gguf_metadata(&mut input, &header), Err(GgufHeaderError::InvalidUtf8)));
    }
    #[test]
    fn rejects_truncated_metadata_value() {
        let mut input = fixture(3, 0, 1);
        push_string(input.get_mut(), b"general.alignment");
        input.get_mut().extend_from_slice(&4u32.to_le_bytes());
        input.get_mut().extend_from_slice(&32u16.to_le_bytes());
        let header = read_gguf_header(&mut input).unwrap();
        assert!(matches!(validate_gguf_metadata(&mut input, &header), Err(GgufHeaderError::UnexpectedEof)));
    }
    #[test]
    fn rejects_invalid_boolean() {
        let mut input = fixture(3, 0, 1);
        push_string(input.get_mut(), b"test.bool");
        input.get_mut().extend_from_slice(&7u32.to_le_bytes());
        input.get_mut().push(2);
        let header = read_gguf_header(&mut input).unwrap();
        assert!(matches!(validate_gguf_metadata(&mut input, &header), Err(GgufHeaderError::InvalidBoolean(2))));
    }
    #[test]
    fn rejects_nested_arrays() {
        let mut input = fixture(3, 0, 1);
        push_string(input.get_mut(), b"test.array");
        input.get_mut().extend_from_slice(&9u32.to_le_bytes());
        input.get_mut().extend_from_slice(&9u32.to_le_bytes());
        input.get_mut().extend_from_slice(&0u64.to_le_bytes());
        let header = read_gguf_header(&mut input).unwrap();
        assert!(matches!(validate_gguf_metadata(&mut input, &header), Err(GgufHeaderError::NestedArray)));
    }
    #[test]
    fn rejects_oversized_string_before_allocating() {
        let mut input = fixture(3, 0, 1);
        input.get_mut().extend_from_slice(&(MAX_STRING_BYTES + 1).to_le_bytes());
        let header = read_gguf_header(&mut input).unwrap();
        assert!(matches!(validate_gguf_metadata(&mut input, &header), Err(GgufHeaderError::StringTooLong(_))));
    }
}


#[cfg(test)]
mod tensor_descriptor_tests {
 use super::*; use std::io::Cursor;
 fn ps(b:&mut Vec<u8>,s:&[u8]) { b.extend_from_slice(&(s.len() as u64).to_le_bytes()); b.extend_from_slice(s); }
 fn head(n:u64,m:u64)->Cursor<Vec<u8>> { let mut b=Vec::new(); b.extend_from_slice(b"GGUF"); b.extend_from_slice(&3u32.to_le_bytes()); b.extend_from_slice(&n.to_le_bytes()); b.extend_from_slice(&m.to_le_bytes()); Cursor::new(b) }
 fn info(b:&mut Vec<u8>,name:&str,dims:&[u64],ty:u32,off:u64) { ps(b,name.as_bytes()); b.extend_from_slice(&(dims.len() as u32).to_le_bytes()); for d in dims {b.extend_from_slice(&d.to_le_bytes());} b.extend_from_slice(&ty.to_le_bytes()); b.extend_from_slice(&off.to_le_bytes()); }
 fn parse(c:&mut Cursor<Vec<u8>>)->Result<TensorDescriptorSummary,GgufHeaderError> { let h=read_gguf_header(c)?; let m=validate_gguf_metadata(c,&h)?; read_gguf_tensor_descriptors(c,&h,&m) }
 #[test] fn parses_f32() { let mut c=head(1,0); info(c.get_mut(),"w",&[2,3],0,0); let n=(c.get_ref().len()+31)/32*32; c.get_mut().resize(n+24,0); let p=parse(&mut c).unwrap(); assert_eq!(p.tensors[0].byte_len,24); assert_eq!(p.alignment,32); }
 #[test] fn parses_f16() { let mut c=head(1,0); info(c.get_mut(),"h",&[4],1,0); let n=(c.get_ref().len()+31)/32*32; c.get_mut().resize(n+8,0); assert_eq!(parse(&mut c).unwrap().tensors[0].byte_len,8); }
 #[test] fn reads_custom_alignment() { let mut c=head(0,1); ps(c.get_mut(),b"general.alignment"); c.get_mut().extend_from_slice(&4u32.to_le_bytes()); c.get_mut().extend_from_slice(&64u32.to_le_bytes()); c.get_mut().resize(64,0); let p=parse(&mut c).unwrap(); assert_eq!(p.alignment,64); }
 #[test] fn rejects_bad_alignment_type() { let mut c=head(0,1); ps(c.get_mut(),b"general.alignment"); c.get_mut().extend_from_slice(&5u32.to_le_bytes()); c.get_mut().extend_from_slice(&64u32.to_le_bytes()); assert!(matches!(parse(&mut c),Err(GgufHeaderError::InvalidAlignment(0)))); }
 #[test] fn rejects_duplicate_alignment() { let mut c=head(0,2); for _ in 0..2 {ps(c.get_mut(),b"general.alignment");c.get_mut().extend_from_slice(&4u32.to_le_bytes());c.get_mut().extend_from_slice(&32u32.to_le_bytes());} assert!(matches!(parse(&mut c),Err(GgufHeaderError::DuplicateAlignment))); }
 #[test] fn rejects_zero_dim() { let mut c=head(1,0); info(c.get_mut(),"x",&[0],0,0); assert!(matches!(parse(&mut c),Err(GgufHeaderError::InvalidTensorDimensions(1)))); }
 #[test] fn rejects_bad_rank() { let mut c=head(1,0); ps(c.get_mut(),b"x"); c.get_mut().extend_from_slice(&5u32.to_le_bytes()); assert!(matches!(parse(&mut c),Err(GgufHeaderError::InvalidTensorDimensions(5)))); }
 #[test] fn parses_q4_0_block_size() { let mut c=head(1,0); info(c.get_mut(),"q",&[32],2,0); let n=(c.get_ref().len()+31)/32*32; c.get_mut().resize(n+18,0); assert_eq!(parse(&mut c).unwrap().tensors[0].byte_len,18); }
 #[test] fn parses_q4_1_block_size() { let mut c=head(1,0); info(c.get_mut(),"q",&[32],3,0); let n=(c.get_ref().len()+31)/32*32; c.get_mut().resize(n+20,0); assert_eq!(parse(&mut c).unwrap().tensors[0].byte_len,20); }
 #[test] fn parses_q5_0_and_q5_1_block_sizes() { for (ty,bytes) in [(6,22usize),(7,24usize)] { let mut c=head(1,0); info(c.get_mut(),"q",&[32],ty,0); let n=(c.get_ref().len()+31)/32*32; c.get_mut().resize(n+bytes,0); assert_eq!(parse(&mut c).unwrap().tensors[0].byte_len,bytes as u64); } }
 #[test] fn parses_q8_0_block_size() { let mut c=head(1,0); info(c.get_mut(),"q",&[32],8,0); let n=(c.get_ref().len()+31)/32*32; c.get_mut().resize(n+34,0); assert_eq!(parse(&mut c).unwrap().tensors[0].byte_len,34); }
 #[test] fn rejects_quantized_first_dimension_not_multiple_of_block() { let mut c=head(1,0); info(c.get_mut(),"q",&[31,2],2,0); assert!(matches!(parse(&mut c),Err(GgufHeaderError::InvalidTensorDimensions(2)))); }
 #[test] fn rejects_unimplemented_quantized_type() { let mut c=head(1,0); info(c.get_mut(),"q",&[64],10,0); assert!(matches!(parse(&mut c),Err(GgufHeaderError::UnsupportedTensorType(10)))); }
 #[test] fn rejects_duplicate_names() { let mut c=head(2,0); info(c.get_mut(),"x",&[1],0,0); info(c.get_mut(),"x",&[1],0,32); assert!(matches!(parse(&mut c),Err(GgufHeaderError::DuplicateTensorName))); }
 #[test] fn rejects_unaligned_offset() { let mut c=head(1,0); info(c.get_mut(),"x",&[1],0,1); assert!(matches!(parse(&mut c),Err(GgufHeaderError::MisalignedTensorOffset(1)))); }
 #[test] fn rejects_data_beyond_eof() { let mut c=head(1,0); info(c.get_mut(),"x",&[100],0,0); let n=(c.get_ref().len()+31)/32*32; c.get_mut().resize(n+8,0); assert!(matches!(parse(&mut c),Err(GgufHeaderError::TensorDataOutOfBounds{..}))); }
 #[test] fn rejects_overlapping_tensor_data_ranges() { let mut c=head(2,0); info(c.get_mut(),"a",&[16],0,0); info(c.get_mut(),"b",&[16],0,32); let n=(c.get_ref().len()+31)/32*32; c.get_mut().resize(n+128,0); assert!(matches!(parse(&mut c),Err(GgufHeaderError::OverlappingTensorData{..}))); }
 #[test] fn rejects_truncated_descriptor() { let mut c=head(1,0); ps(c.get_mut(),b"short"); assert!(matches!(parse(&mut c),Err(GgufHeaderError::UnexpectedEof))); }
}


#[cfg(test)]
mod tensor_stream_tests {
 use super::*; use std::io::Cursor;
 #[test]
 fn streams_tensor_payload_without_changing_declared_length() {
    let payload: Vec<u8>=(0..200_000).map(|i|(i%251) as u8).collect();
    let mut file=vec![0u8;128]; file.extend_from_slice(&payload);
    let mut input=Cursor::new(file);
    let header=GgufHeader{version:3,tensor_count:1,metadata_count:0,file_len:input.get_ref().len() as u64};
    let descriptor=GgufTensorDescriptor{name:"payload".into(),dimensions:vec![payload.len() as u64],ggml_type:0,relative_offset:0,byte_len:payload.len() as u64,absolute_data_start:128};
    let mut output=Vec::new();
    let n=stream_gguf_tensor(&mut input,&header,&descriptor,&mut output).unwrap();
    assert_eq!(n,payload.len() as u64); assert_eq!(output,payload);
 }
 #[test]
 fn refuses_tensor_range_outside_header_file_length() {
    let mut input=Cursor::new(vec![0u8;64]);
    let header=GgufHeader{version:3,tensor_count:1,metadata_count:0,file_len:64};
    let descriptor=GgufTensorDescriptor{name:"bad".into(),dimensions:vec![8],ggml_type:0,relative_offset:0,byte_len:32,absolute_data_start:48};
    assert!(matches!(stream_gguf_tensor(&mut input,&header,&descriptor,&mut Vec::new()),Err(GgufHeaderError::TensorDataOutOfBounds{..})));
 }
 #[test]
 fn reports_truncated_underlying_payload() {
    let mut input=Cursor::new(vec![0u8;64]);
    let header=GgufHeader{version:3,tensor_count:1,metadata_count:0,file_len:128};
    let descriptor=GgufTensorDescriptor{name:"short".into(),dimensions:vec![8],ggml_type:0,relative_offset:0,byte_len:32,absolute_data_start:96};
    assert!(matches!(stream_gguf_tensor(&mut input,&header,&descriptor,&mut Vec::new()),Err(GgufHeaderError::UnexpectedEof)));
 }
}


/// Typed GGUF metadata retained for model configuration and tokenizer setup.
#[derive(Debug, Clone, PartialEq)]
pub enum GgufMetadataScalar {
    U8(u8), I8(i8), U16(u16), I16(i16), U32(u32), I32(i32),
    F32(f32), Bool(bool), String(String), U64(u64), I64(i64), F64(f64),
}
#[derive(Debug, Clone, PartialEq)]
pub enum GgufMetadataValue {
    Scalar(GgufMetadataScalar),
    Array { element_type: u32, values: Vec<GgufMetadataScalar> },
}
#[derive(Debug, Clone, PartialEq)]
pub struct GgufMetadataIndex {
    pub values: std::collections::HashMap<String, GgufMetadataValue>,
    pub bytes_consumed: u64,
}
fn read_metadata_scalar<R: Read + Seek>(r: &mut BoundedReader<'_, R>, ty: u32) -> Result<GgufMetadataScalar, GgufHeaderError> {
    Ok(match ty {
        0 => GgufMetadataScalar::U8(r.read::<1>()?[0]),
        1 => GgufMetadataScalar::I8(r.read::<1>()?[0] as i8),
        2 => GgufMetadataScalar::U16(u16::from_le_bytes(r.read::<2>()?)),
        3 => GgufMetadataScalar::I16(i16::from_le_bytes(r.read::<2>()?)),
        4 => GgufMetadataScalar::U32(r.read_u32()?),
        5 => GgufMetadataScalar::I32(i32::from_le_bytes(r.read::<4>()?)),
        6 => GgufMetadataScalar::F32(f32::from_bits(r.read_u32()?)),
        7 => { let v=r.read::<1>()?[0]; if v>1 { return Err(GgufHeaderError::InvalidBoolean(v)); } GgufMetadataScalar::Bool(v!=0) },
        8 => GgufMetadataScalar::String(r.read_string()?),
        10 => GgufMetadataScalar::U64(r.read_u64()?),
        11 => GgufMetadataScalar::I64(i64::from_le_bytes(r.read::<8>()?)),
        12 => GgufMetadataScalar::F64(f64::from_bits(r.read_u64()?)),
        9 => return Err(GgufHeaderError::NestedArray),
        other => return Err(GgufHeaderError::InvalidMetadataType(other)),
    })
}
/// Reads and retains metadata values and arrays; reader ends at tensor descriptors.
/// Enforces the same 16 MiB metadata byte budget and per-array item limit.
pub fn read_gguf_metadata_index<R: Read + Seek>(reader: &mut R, header: &GgufHeader) -> Result<GgufMetadataIndex, GgufHeaderError> {
    let mut r=BoundedReader::new(reader,header.file_len)?;
    let mut values=std::collections::HashMap::new();
    for _ in 0..header.metadata_count {
        let key=r.read_string()?;
        if values.contains_key(&key) { return Err(GgufHeaderError::DuplicateMetadataKey); }
        let ty=r.read_u32()?;
        let value=if ty==9 {
            let item_ty=r.read_u32()?;
            if item_ty==9 { return Err(GgufHeaderError::NestedArray); }
            if item_ty>12 { return Err(GgufHeaderError::InvalidMetadataType(item_ty)); }
            let count=r.read_u64()?;
            if count>MAX_ARRAY_ITEMS { return Err(GgufHeaderError::ArrayTooLong(count)); }
            let mut items=Vec::with_capacity(count as usize);
            for _ in 0..count { items.push(read_metadata_scalar(&mut r,item_ty)?); }
            GgufMetadataValue::Array { element_type:item_ty, values:items }
        } else {
            GgufMetadataValue::Scalar(read_metadata_scalar(&mut r,ty)?)
        };
        values.insert(key,value);
    }
    let end=r.reader.stream_position()?;
    let bytes_consumed=end.checked_sub(r.metadata_start).ok_or(GgufHeaderError::OffsetOverflow)?;
    Ok(GgufMetadataIndex { values, bytes_consumed })
}
#[cfg(test)]
mod retained_metadata_tests {
    use super::*;
    use std::io::Cursor;
    fn push_string(b:&mut Vec<u8>,s:&[u8]) { b.extend_from_slice(&(s.len() as u64).to_le_bytes()); b.extend_from_slice(s); }
    #[test]
    fn retains_architecture_and_tokenizer_token_array() {
        let mut b=Vec::new(); b.extend_from_slice(b"GGUF"); b.extend_from_slice(&3u32.to_le_bytes());
        b.extend_from_slice(&0u64.to_le_bytes()); b.extend_from_slice(&2u64.to_le_bytes());
        push_string(&mut b,b"general.architecture"); b.extend_from_slice(&8u32.to_le_bytes()); push_string(&mut b,b"llama");
        push_string(&mut b,b"tokenizer.ggml.tokens"); b.extend_from_slice(&9u32.to_le_bytes());
        b.extend_from_slice(&8u32.to_le_bytes()); b.extend_from_slice(&2u64.to_le_bytes());
        push_string(&mut b,b"<unk>"); push_string(&mut b,b"a");
        let mut c=Cursor::new(b); let h=read_gguf_header(&mut c).unwrap();
        let m=read_gguf_metadata_index(&mut c,&h).unwrap();
        assert_eq!(m.values.get("general.architecture"),Some(&GgufMetadataValue::Scalar(GgufMetadataScalar::String("llama".into()))));
        assert_eq!(m.values.get("tokenizer.ggml.tokens"),Some(&GgufMetadataValue::Array{element_type:8,values:vec![GgufMetadataScalar::String("<unk>".into()),GgufMetadataScalar::String("a".into())]}));
    }
    #[test]
    fn rejects_duplicate_keys() {
        let mut b=Vec::new(); b.extend_from_slice(b"GGUF"); b.extend_from_slice(&3u32.to_le_bytes());
        b.extend_from_slice(&0u64.to_le_bytes()); b.extend_from_slice(&2u64.to_le_bytes());
        for _ in 0..2 { push_string(&mut b,b"x"); b.extend_from_slice(&4u32.to_le_bytes()); b.extend_from_slice(&1u32.to_le_bytes()); }
        let mut c=Cursor::new(b); let h=read_gguf_header(&mut c).unwrap();
        assert!(matches!(read_gguf_metadata_index(&mut c,&h),Err(GgufHeaderError::DuplicateMetadataKey)));
    }
}


/// Typed metadata values retained for model configuration and tokenizer setup.
#[derive(Debug, Clone, PartialEq)]
pub enum GgufMetadataScalar {
    U8(u8), I8(i8), U16(u16), I16(i16), U32(u32), I32(i32),
    F32(f32), Bool(bool), String(String), U64(u64), I64(i64), F64(f64),
}
#[derive(Debug, Clone, PartialEq)]
pub enum GgufMetadataValue {
    Scalar(GgufMetadataScalar),
    Array { element_type: u32, values: Vec<GgufMetadataScalar> },
}
#[derive(Debug, Clone, PartialEq)]
pub struct GgufMetadataIndex {
    pub values: std::collections::HashMap<String, GgufMetadataValue>,
    pub bytes_consumed: u64,
}

fn read_metadata_scalar<R: Read + Seek>(
    reader: &mut BoundedReader<'_, R>, ty: u32,
) -> Result<GgufMetadataScalar, GgufHeaderError> {
    Ok(match ty {
        0 => GgufMetadataScalar::U8(reader.read::<1>()?[0]),
        1 => GgufMetadataScalar::I8(reader.read::<1>()?[0] as i8),
        2 => GgufMetadataScalar::U16(u16::from_le_bytes(reader.read::<2>()?)),
        3 => GgufMetadataScalar::I16(i16::from_le_bytes(reader.read::<2>()?)),
        4 => GgufMetadataScalar::U32(reader.read_u32()?),
        5 => GgufMetadataScalar::I32(i32::from_le_bytes(reader.read::<4>()?)),
        6 => GgufMetadataScalar::F32(f32::from_bits(reader.read_u32()?)),
        7 => {
            let value = reader.read::<1>()?[0];
            if value > 1 { return Err(GgufHeaderError::InvalidBoolean(value)); }
            GgufMetadataScalar::Bool(value != 0)
        }
        8 => GgufMetadataScalar::String(reader.read_string()?),
        10 => GgufMetadataScalar::U64(reader.read_u64()?),
        11 => GgufMetadataScalar::I64(i64::from_le_bytes(reader.read::<8>()?)),
        12 => GgufMetadataScalar::F64(f64::from_bits(reader.read_u64()?)),
        9 => return Err(GgufHeaderError::NestedArray),
        other => return Err(GgufHeaderError::InvalidMetadataType(other)),
    })
}

/// Reads and retains all GGUF metadata values, including tokenizer arrays.
/// Call after read_gguf_header; the stream is left at the tensor descriptors.
pub fn read_gguf_metadata_index<R: Read + Seek>(
    reader: &mut R,
    header: &GgufHeader,
) -> Result<GgufMetadataIndex, GgufHeaderError> {
    let mut bounded = BoundedReader::new(reader, header.file_len)?;
    let mut values = std::collections::HashMap::new();
    for _ in 0..header.metadata_count {
        let key = bounded.read_string()?;
        if values.contains_key(&key) {
            return Err(if key == "general.alignment" {
                GgufHeaderError::DuplicateAlignment
            } else {
                GgufHeaderError::DuplicateMetadataKey
            });
        }
        let ty = bounded.read_u32()?;
        let value = if ty == 9 {
            let element_type = bounded.read_u32()?;
            if element_type == 9 { return Err(GgufHeaderError::NestedArray); }
            if element_type > 12 { return Err(GgufHeaderError::InvalidMetadataType(element_type)); }
            let count = bounded.read_u64()?;
            if count > MAX_ARRAY_ITEMS { return Err(GgufHeaderError::ArrayTooLong(count)); }
            let mut items = Vec::with_capacity(count as usize);
            for _ in 0..count {
                items.push(read_metadata_scalar(&mut bounded, element_type)?);
            }
            GgufMetadataValue::Array { element_type, values: items }
        } else {
            GgufMetadataValue::Scalar(read_metadata_scalar(&mut bounded, ty)?)
        };
        values.insert(key, value);
    }
    let end = bounded.reader.stream_position()?;
    let bytes_consumed = end.checked_sub(bounded.metadata_start).ok_or(GgufHeaderError::OffsetOverflow)?;
    Ok(GgufMetadataIndex { values, bytes_consumed })
}

#[cfg(test)]
mod retained_metadata_tests {
    use super::*;
    use std::io::Cursor;

    fn push_string(out: &mut Vec<u8>, value: &[u8]) {
        out.extend_from_slice(&(value.len() as u64).to_le_bytes());
        out.extend_from_slice(value);
    }

    #[test]
    fn retains_architecture_and_tokenizer_token_array() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"GGUF");
        bytes.extend_from_slice(&3u32.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        bytes.extend_from_slice(&2u64.to_le_bytes());
        push_string(&mut bytes, b"general.architecture");
        bytes.extend_from_slice(&8u32.to_le_bytes());
        push_string(&mut bytes, b"llama");
        push_string(&mut bytes, b"tokenizer.ggml.tokens");
        bytes.extend_from_slice(&9u32.to_le_bytes());
        bytes.extend_from_slice(&8u32.to_le_bytes());
        bytes.extend_from_slice(&2u64.to_le_bytes());
        push_string(&mut bytes, b"<unk>");
        push_string(&mut bytes, b"a");

        let mut cursor = Cursor::new(bytes);
        let header = read_gguf_header(&mut cursor).unwrap();
        let metadata = read_gguf_metadata_index(&mut cursor, &header).unwrap();
        assert_eq!(
            metadata.values.get("general.architecture"),
            Some(&GgufMetadataValue::Scalar(GgufMetadataScalar::String("llama".into())))
        );
        assert_eq!(
            metadata.values.get("tokenizer.ggml.tokens"),
            Some(&GgufMetadataValue::Array {
                element_type: 8,
                values: vec![
                    GgufMetadataScalar::String("<unk>".into()),
                    GgufMetadataScalar::String("a".into()),
                ],
            })
        );
    }

    #[test]
    fn rejects_duplicate_metadata_keys() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"GGUF");
        bytes.extend_from_slice(&3u32.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        bytes.extend_from_slice(&2u64.to_le_bytes());
        for _ in 0..2 {
            push_string(&mut bytes, b"duplicate");
            bytes.extend_from_slice(&4u32.to_le_bytes());
            bytes.extend_from_slice(&7u32.to_le_bytes());
        }
        let mut cursor = Cursor::new(bytes);
        let header = read_gguf_header(&mut cursor).unwrap();
        assert!(matches!(
            read_gguf_metadata_index(&mut cursor, &header),
            Err(GgufHeaderError::DuplicateMetadataKey)
        ));
    }
}
