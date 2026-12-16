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
