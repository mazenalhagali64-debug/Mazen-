//! Bounded SentencePiece-style unigram segmentation core.
//!
//! Input normalization (including SentencePiece whitespace/dummy-prefix rules) is
//! intentionally caller-owned. This crate currently provides Viterbi segmentation
//! over already-normalized Unicode text; it is not yet a drop-in tokenizer for every
//! GGUF tokenizer family.

use nova_format::{GgufMetadataIndex, GgufMetadataScalar, GgufMetadataValue};
use std::collections::HashMap;

pub const MAX_VOCAB_ITEMS: usize = 1_000_000;
pub const MAX_TOKEN_CHARS: usize = 4096;
pub const MAX_TOTAL_TOKEN_CHARS: usize = 512_000;
pub const MAX_INPUT_CHARS: usize = 16_384;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenizerError {
    MissingMetadata(&'static str),
    WrongMetadataType(&'static str),
    EmptyVocabulary,
    VocabularyTooLarge(usize),
    VocabularyTextTooLarge(usize),
    ScoreCountMismatch { tokens: usize, scores: usize },
    TokenTooLong { index: usize, chars: usize },
    InvalidScore { index: usize },
    InputTooLong(usize),
    Unsegmentable { char_offset: usize },
    BrokenBacktrace,
    InvalidTokenTypeCount { tokens: usize, token_types: usize },
    InvalidTokenType { index: usize, value: u32 },
    SpecialTokenOutOfRange { key: &'static str, id: u32, vocab_size: usize },
}
impl std::fmt::Display for TokenizerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for TokenizerError {}

#[derive(Default)]
struct TrieNode {
    edges: HashMap<char, usize>,
    terminal: Option<(u32, f32)>,
}
#[derive(Clone)]
struct Step {
    previous: usize,
    token_id: u32,
}

/// GGUF token type values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GgufTokenType { Normal, Unknown, Control, UserDefined, Unused, Byte }
impl TryFrom<u32> for GgufTokenType {
    type Error = u32;
    fn try_from(v:u32)->Result<Self,u32>{match v{1=>Ok(Self::Normal),2=>Ok(Self::Unknown),3=>Ok(Self::Control),4=>Ok(Self::UserDefined),5=>Ok(Self::Unused),6=>Ok(Self::Byte),x=>Err(x)}}
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpecialTokenIds { pub unknown:Option<u32>, pub bos:Option<u32>, pub eos:Option<u32>, pub padding:Option<u32> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenizerMetadata { pub token_types:Option<Vec<GgufTokenType>>, pub special_tokens:SpecialTokenIds }

fn optional_token_id(metadata:&GgufMetadataIndex,key:&'static str,vocab_size:usize)->Result<Option<u32>,TokenizerError>{
    let id=match metadata.values.get(key){
        None=>return Ok(None),
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::U32(v)))=>*v,
        Some(GgufMetadataValue::Scalar(GgufMetadataScalar::U64(v)))=>u32::try_from(*v).map_err(|_|TokenizerError::SpecialTokenOutOfRange{key,id:u32::MAX,vocab_size})?,
        Some(_)=>return Err(TokenizerError::WrongMetadataType(key)),
    };
    if id as usize>=vocab_size{return Err(TokenizerError::SpecialTokenOutOfRange{key,id,vocab_size});}
    Ok(Some(id))
}

/// Reads optional token classifications and standard special-token IDs from GGUF.
pub fn read_tokenizer_metadata(metadata:&GgufMetadataIndex,vocab_size:usize)->Result<TokenizerMetadata,TokenizerError>{
    let token_types=match metadata.values.get("tokenizer.ggml.token_type"){
        None=>None,
        Some(GgufMetadataValue::Array{element_type:4,values})=>{
            if values.len()!=vocab_size{return Err(TokenizerError::InvalidTokenTypeCount{tokens:vocab_size,token_types:values.len()});}
            let mut out=Vec::with_capacity(values.len());
            for (index,value) in values.iter().enumerate(){
                let raw=match value{GgufMetadataScalar::U32(v)=>*v,_=>return Err(TokenizerError::WrongMetadataType("tokenizer.ggml.token_type"))};
                out.push(GgufTokenType::try_from(raw).map_err(|value|TokenizerError::InvalidTokenType{index,value})?);
            }
            Some(out)
        },
        Some(_)=>return Err(TokenizerError::WrongMetadataType("tokenizer.ggml.token_type")),
    };
    Ok(TokenizerMetadata{token_types,special_tokens:SpecialTokenIds{
        unknown:optional_token_id(metadata,"tokenizer.ggml.unknown_token_id",vocab_size)?,
        bos:optional_token_id(metadata,"tokenizer.ggml.bos_token_id",vocab_size)?,
        eos:optional_token_id(metadata,"tokenizer.ggml.eos_token_id",vocab_size)?,
        padding:optional_token_id(metadata,"tokenizer.ggml.padding_token_id",vocab_size)?,
    }})
}

pub struct UnigramTokenizer {
    trie: Vec<TrieNode>,
    vocab_size: usize,
}
impl UnigramTokenizer {
    pub fn new(tokens: &[String], scores: &[f32]) -> Result<Self, TokenizerError> {
        if tokens.is_empty() { return Err(TokenizerError::EmptyVocabulary); }
        if tokens.len() > MAX_VOCAB_ITEMS { return Err(TokenizerError::VocabularyTooLarge(tokens.len())); }
        if tokens.len() != scores.len() {
            return Err(TokenizerError::ScoreCountMismatch { tokens: tokens.len(), scores: scores.len() });
        }
        let mut trie = vec![TrieNode::default()];
        let mut total_chars = 0usize;
        for (id, (token, &score)) in tokens.iter().zip(scores).enumerate() {
            let count = token.chars().count();
            total_chars = total_chars.checked_add(count).ok_or(TokenizerError::VocabularyTextTooLarge(usize::MAX))?;
            if total_chars > MAX_TOTAL_TOKEN_CHARS { return Err(TokenizerError::VocabularyTextTooLarge(total_chars)); }
            if count > MAX_TOKEN_CHARS { return Err(TokenizerError::TokenTooLong { index:id, chars:count }); }
            if !score.is_finite() { return Err(TokenizerError::InvalidScore { index:id }); }
            if token.is_empty() { continue; }
            let mut node = 0usize;
            for ch in token.chars() {
                let next = if let Some(&next) = trie[node].edges.get(&ch) {
                    next
                } else {
                    let next = trie.len();
                    trie.push(TrieNode::default());
                    trie[node].edges.insert(ch, next);
                    next
                };
                node = next;
            }
            // Duplicate pieces retain the highest-scoring vocabulary entry.
            match trie[node].terminal {
                Some((_, old)) if old >= score => {}
                _ => trie[node].terminal = Some((id as u32, score)),
            }
        }
        Ok(Self { trie, vocab_size:tokens.len() })
    }

    pub fn from_gguf_metadata(metadata: &GgufMetadataIndex) -> Result<Self, TokenizerError> {
        let tokens = match metadata.values.get("tokenizer.ggml.tokens") {
            Some(GgufMetadataValue::Array { element_type:8, values }) => values.iter().map(|v| {
                if let GgufMetadataScalar::String(s)=v { Some(s.clone()) } else { None }
            }).collect::<Option<Vec<_>>>(),
            Some(_) => return Err(TokenizerError::WrongMetadataType("tokenizer.ggml.tokens")),
            None => return Err(TokenizerError::MissingMetadata("tokenizer.ggml.tokens")),
        }.ok_or(TokenizerError::WrongMetadataType("tokenizer.ggml.tokens"))?;
        let scores = match metadata.values.get("tokenizer.ggml.scores") {
            Some(GgufMetadataValue::Array { element_type:6, values }) => values.iter().map(|v| {
                if let GgufMetadataScalar::F32(s)=v { Some(*s) } else { None }
            }).collect::<Option<Vec<_>>>(),
            Some(_) => return Err(TokenizerError::WrongMetadataType("tokenizer.ggml.scores")),
            None => return Err(TokenizerError::MissingMetadata("tokenizer.ggml.scores")),
        }.ok_or(TokenizerError::WrongMetadataType("tokenizer.ggml.scores"))?;
        Self::new(&tokens, &scores)
    }

    pub fn vocab_size(&self) -> usize { self.vocab_size }

    /// Segments text exactly as supplied. The caller must apply the model's
    /// normalization and whitespace-prefix rules before calling this method.
    pub fn encode_normalized(&self, input: &str) -> Result<Vec<u32>, TokenizerError> {
        let chars: Vec<char> = input.chars().collect();
        if chars.len() > MAX_INPUT_CHARS { return Err(TokenizerError::InputTooLong(chars.len())); }
        if chars.is_empty() { return Ok(Vec::new()); }
        let mut best = vec![f32::NEG_INFINITY; chars.len()+1];
        let mut back: Vec<Option<Step>> = vec![None; chars.len()+1];
        best[0]=0.0;
        for start in 0..chars.len() {
            if !best[start].is_finite() { continue; }
            let mut node=0usize;
            for end in start..chars.len() {
                let Some(&next)=self.trie[node].edges.get(&chars[end]) else { break; };
                node=next;
                if let Some((token_id,score))=self.trie[node].terminal {
                    let candidate=best[start]+score;
                    if candidate>best[end+1] {
                        best[end+1]=candidate;
                        back[end+1]=Some(Step { previous:start, token_id });
                    }
                }
            }
        }
        if !best[chars.len()].is_finite() {
            let offset=(0..chars.len()).find(|&i| !best[i].is_finite()).unwrap_or(chars.len());
            return Err(TokenizerError::Unsegmentable { char_offset:offset });
        }
        let mut ids=Vec::new();
        let mut at=chars.len();
        while at>0 {
            let step=back[at].as_ref().ok_or(TokenizerError::BrokenBacktrace)?;
            ids.push(step.token_id);
            at=step.previous;
        }
        ids.reverse();
        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_token_types_and_special_token_ids() {
        use std::collections::HashMap;
        let mut values=HashMap::new();
        values.insert("tokenizer.ggml.token_type".into(),GgufMetadataValue::Array{element_type:4,values:vec![GgufMetadataScalar::U32(1),GgufMetadataScalar::U32(3),GgufMetadataScalar::U32(6)]});
        values.insert("tokenizer.ggml.bos_token_id".into(),GgufMetadataValue::Scalar(GgufMetadataScalar::U32(1)));
        values.insert("tokenizer.ggml.eos_token_id".into(),GgufMetadataValue::Scalar(GgufMetadataScalar::U32(2)));
        let metadata=GgufMetadataIndex{values,bytes_consumed:0};
        let parsed=read_tokenizer_metadata(&metadata,3).unwrap();
        assert_eq!(parsed.token_types,Some(vec![GgufTokenType::Normal,GgufTokenType::Control,GgufTokenType::Byte]));
        assert_eq!(parsed.special_tokens.bos,Some(1));
        assert_eq!(parsed.special_tokens.eos,Some(2));
    }
    #[test]
    fn rejects_special_token_outside_vocab() {
        use std::collections::HashMap;
        let mut values=HashMap::new();
        values.insert("tokenizer.ggml.eos_token_id".into(),GgufMetadataValue::Scalar(GgufMetadataScalar::U32(4)));
        let metadata=GgufMetadataIndex{values,bytes_consumed:0};
        assert!(matches!(read_tokenizer_metadata(&metadata,3),Err(TokenizerError::SpecialTokenOutOfRange{id:4,..})));
    }
    #[test]
    fn rejects_token_type_count_mismatch() {
        use std::collections::HashMap;
        let mut values=HashMap::new();
        values.insert("tokenizer.ggml.token_type".into(),GgufMetadataValue::Array{element_type:4,values:vec![GgufMetadataScalar::U32(1)]});
        let metadata=GgufMetadataIndex{values,bytes_consumed:0};
        assert!(matches!(read_tokenizer_metadata(&metadata,2),Err(TokenizerError::InvalidTokenTypeCount{tokens:2,token_types:1})));
    }
    #[test]
    fn viterbi_chooses_highest_scoring_segmentation() {
        let tokens=vec!["ab".into(),"a".into(),"b".into()];
        let tokenizer=UnigramTokenizer::new(&tokens,&[-2.0,-0.1,-0.1]).unwrap();
        assert_eq!(tokenizer.encode_normalized("ab").unwrap(),vec![1,2]);
    }
    #[test]
    fn reports_unsegmentable_input() {
        let tokenizer=UnigramTokenizer::new(&["a".into()],&[0.0]).unwrap();
        assert!(matches!(tokenizer.encode_normalized("z"),Err(TokenizerError::Unsegmentable{char_offset:0})));
    }
    #[test]
    fn enforces_vocabulary_score_alignment() {
        assert!(matches!(UnigramTokenizer::new(&["a".into()],&[]),Err(TokenizerError::ScoreCountMismatch{..})));
    }
}
