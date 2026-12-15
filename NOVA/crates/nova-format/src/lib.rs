//! Bounded GGUF header parser prototype.
//!
//! This parser reads only the fixed 24-byte GGUF header. It does not parse
//! metadata entries, tensor descriptors, offsets, or weight data.

use std::fmt;
use std::io::{self, Read, Seek, SeekFrom};

pub const GGUF_HEADER_LEN: u64 = 24;
pub const MAX_TENSORS: u64 = 1_000_000;
pub const MAX_METADATA_ENTRIES: u64 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GgufHeader {
    pub version: u32,
    pub tensor_count: u64,
    pub metadata_count: u64,
    pub file_len: u64,
}

#[derive(Debug)]
pub enum GgufHeaderError {
    Io(io::Error),
    InvalidMagic,
    UnsupportedVersion(u32),
    FileTooShort { actual: u64 },
    TooManyTensors(u64),
    TooManyMetadataEntries(u64),
}

impl fmt::Display for GgufHeaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error while reading GGUF header: {e}"),
            Self::InvalidMagic => write!(f, "invalid GGUF magic; expected GGUF"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported GGUF version: {v}"),
            Self::FileTooShort { actual } => write!(f, "file is too short for a GGUF header: {actual} bytes"),
            Self::TooManyTensors(n) => write!(f, "tensor count exceeds configured limit: {n}"),
            Self::TooManyMetadataEntries(n) => write!(f, "metadata count exceeds configured limit: {n}"),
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

/// Reads and validates the fixed GGUF header without allocating based on
/// untrusted counts. The reader is left immediately after the 24-byte header.
pub fn read_gguf_header<R: Read + Seek>(reader: &mut R) -> Result<GgufHeader, GgufHeaderError> {
    let file_len = reader.seek(SeekFrom::End(0))?;
    if file_len < GGUF_HEADER_LEN {
        return Err(GgufHeaderError::FileTooShort { actual: file_len });
    }
    reader.seek(SeekFrom::Start(0))?;

    let mut bytes = [0u8; GGUF_HEADER_LEN as usize];
    reader.read_exact(&mut bytes)?;

    if &bytes[0..4] != b"GGUF" {
        return Err(GgufHeaderError::InvalidMagic);
    }

    let version = u32::from_le_bytes(bytes[4..8].try_into().expect("fixed slice"));
    if !(2..=3).contains(&version) {
        return Err(GgufHeaderError::UnsupportedVersion(version));
    }

    let tensor_count = u64::from_le_bytes(bytes[8..16].try_into().expect("fixed slice"));
    let metadata_count = u64::from_le_bytes(bytes[16..24].try_into().expect("fixed slice"));

    if tensor_count > MAX_TENSORS {
        return Err(GgufHeaderError::TooManyTensors(tensor_count));
    }
    if metadata_count > MAX_METADATA_ENTRIES {
        return Err(GgufHeaderError::TooManyMetadataEntries(metadata_count));
    }

    Ok(GgufHeader { version, tensor_count, metadata_count, file_len })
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
}
