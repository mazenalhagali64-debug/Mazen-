//! Bounded GGUF header and metadata validator prototype.
//!
//! Reads the fixed header and validates metadata records. Tensor descriptors,
//! alignment, offsets, and weight data are intentionally not parsed yet.

use std::fmt;
use std::io::{self, Read, Seek, SeekFrom};

pub const GGUF_HEADER_LEN: u64 = 24;
pub const MAX_TENSORS: u64 = 1_000_000;
pub const MAX_METADATA_ENTRIES: u64 = 1_000_000;
pub const MAX_METADATA_BYTES: u64 = 16 * 1024 * 1024;
pub const MAX_STRING_BYTES: u64 = 1024 * 1024;
pub const MAX_ARRAY_ITEMS: u64 = 1_000_000;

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
    let mut summary = MetadataSummary { entries_read: 0, values_by_type: [0; 13], bytes_consumed: 0 };

    for _ in 0..header.metadata_count {
        let _key = bounded.read_string()?;
        let value_type = bounded.read_u32()?;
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
