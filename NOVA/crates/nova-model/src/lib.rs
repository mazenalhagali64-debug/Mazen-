//! Validated model metadata and conservative memory estimates.
//!
//! This crate does not load model weights or execute inference. It validates
//! caller-provided metadata before a future loader touches large files/buffers.

use nova_memory::{kv_cache_bytes, DType, MemoryError};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFormat {
    Gguf,
    SafeTensors,
    LiteRt,
    ExecuTorch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelConfig {
    pub vocabulary_size: u64,
    pub layers: u64,
    pub hidden_size: u64,
    pub attention_heads: u64,
    pub kv_heads: u64,
    pub head_dim: u64,
    pub context_length: u64,
    pub weight_dtype: DType,
    pub kv_dtype: DType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    EmptyModelId,
    ZeroDimension(&'static str),
    HiddenSizeMismatch,
    InvalidHeadGrouping,
    EmptyWeights,
    SizeOverflow,
    Memory(MemoryError),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyModelId => write!(f, "model id must not be empty"),
            Self::ZeroDimension(name) => write!(f, "{name} must be non-zero"),
            Self::HiddenSizeMismatch => write!(f, "hidden_size must equal attention_heads * head_dim"),
            Self::InvalidHeadGrouping => write!(f, "KV heads must not exceed attention heads and must divide them evenly"),
            Self::EmptyWeights => write!(f, "model weights must not be empty"),
            Self::SizeOverflow => write!(f, "model memory estimate overflows u64"),
            Self::Memory(error) => write!(f, "memory estimate failed: {error}"),
        }
    }
}

impl std::error::Error for ModelError {}

impl From<MemoryError> for ModelError {
    fn from(value: MemoryError) -> Self { Self::Memory(value) }
}

impl ModelConfig {
    pub fn validate(&self) -> Result<(), ModelError> {
        for (name, value) in [
            ("vocabulary_size", self.vocabulary_size),
            ("layers", self.layers),
            ("hidden_size", self.hidden_size),
            ("attention_heads", self.attention_heads),
            ("kv_heads", self.kv_heads),
            ("head_dim", self.head_dim),
            ("context_length", self.context_length),
        ] {
            if value == 0 { return Err(ModelError::ZeroDimension(name)); }
        }

        let expected_hidden = self.attention_heads
            .checked_mul(self.head_dim)
            .ok_or(ModelError::SizeOverflow)?;
        if expected_hidden != self.hidden_size {
            return Err(ModelError::HiddenSizeMismatch);
        }
        if self.kv_heads > self.attention_heads
            || self.attention_heads % self.kv_heads != 0
        {
            return Err(ModelError::InvalidHeadGrouping);
        }
        Ok(())
    }

    pub fn kv_cache_bytes(&self) -> Result<u64, ModelError> {
        self.validate()?;
        Ok(kv_cache_bytes(
            self.layers,
            self.context_length,
            self.kv_heads,
            self.head_dim,
            self.kv_dtype.bytes(),
        )?)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelManifest {
    pub model_id: String,
    pub format: ModelFormat,
    pub config: ModelConfig,
    /// Expected weight-file size obtained from trusted file metadata.
    pub weight_file_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryEstimate {
    pub weights_bytes: u64,
    pub kv_cache_bytes: u64,
    pub minimum_total_bytes: u64,
}

impl ModelManifest {
    pub fn validate(&self) -> Result<MemoryEstimate, ModelError> {
        if self.model_id.trim().is_empty() { return Err(ModelError::EmptyModelId); }
        if self.weight_file_bytes == 0 { return Err(ModelError::EmptyWeights); }
        self.config.validate()?;

        let kv = self.config.kv_cache_bytes()?;
        let total = self.weight_file_bytes
            .checked_add(kv)
            .ok_or(ModelError::SizeOverflow)?;
        Ok(MemoryEstimate {
            weights_bytes: self.weight_file_bytes,
            kv_cache_bytes: kv,
            minimum_total_bytes: total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ModelConfig {
        ModelConfig {
            vocabulary_size: 32_000,
            layers: 32,
            hidden_size: 4096,
            attention_heads: 32,
            kv_heads: 8,
            head_dim: 128,
            context_length: 4096,
            weight_dtype: DType::F16,
            kv_dtype: DType::F16,
        }
    }

    fn manifest() -> ModelManifest {
        ModelManifest {
            model_id: "example/tiny-model".into(),
            format: ModelFormat::Gguf,
            config: config(),
            weight_file_bytes: 2_000_000_000,
        }
    }

    #[test]
    fn validates_manifest_and_estimates_memory() {
        let estimate = manifest().validate().unwrap();
        assert_eq!(estimate.kv_cache_bytes, 536_870_912);
        assert_eq!(estimate.minimum_total_bytes, 2_536_870_912);
    }

    #[test]
    fn rejects_empty_model_id_and_weights() {
        let mut item = manifest();
        item.model_id = "  ".into();
        assert_eq!(item.validate(), Err(ModelError::EmptyModelId));
        item.model_id = "model".into();
        item.weight_file_bytes = 0;
        assert_eq!(item.validate(), Err(ModelError::EmptyWeights));
    }

    #[test]
    fn rejects_inconsistent_hidden_size() {
        let mut item = manifest();
        item.config.hidden_size = 2048;
        assert_eq!(item.validate(), Err(ModelError::HiddenSizeMismatch));
    }

    #[test]
    fn rejects_invalid_grouped_query_heads() {
        let mut item = manifest();
        item.config.kv_heads = 6;
        assert_eq!(item.validate(), Err(ModelError::InvalidHeadGrouping));
    }

    #[test]
    fn rejects_zero_dimensions_and_overflow() {
        let mut item = manifest();
        item.config.context_length = 0;
        assert_eq!(item.validate(), Err(ModelError::ZeroDimension("context_length")));
        item.config = config();
        item.config.attention_heads = u64::MAX;
        item.config.head_dim = 2;
        item.config.hidden_size = u64::MAX;
        assert_eq!(item.validate(), Err(ModelError::SizeOverflow));
    }

    #[test]
    fn rejects_total_memory_overflow() {
        let mut item = manifest();
        item.weight_file_bytes = u64::MAX;
        assert_eq!(item.validate(), Err(ModelError::SizeOverflow));
    }
}
