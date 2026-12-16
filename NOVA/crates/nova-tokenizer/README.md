# NOVA Tokenizer

This crate currently contains a bounded Viterbi unigram segmentation core.

## Current behavior
- Builds a character trie from token pieces and finite scores.
- Finds the highest-scoring segmentation of caller-supplied normalized Unicode text.
- Can construct its vocabulary from GGUF `tokenizer.ggml.tokens` and `tokenizer.ggml.scores` metadata arrays.
- Bounds vocabulary size, token length, and input length.

## Not yet implemented
This is not yet a complete GGUF tokenizer. Model-specific normalization, dummy-prefix and whitespace handling, byte fallback, special-token policy, SentencePiece BPE, GPT-2 byte-level BPE, and architecture-specific pre-tokenization still need dedicated implementations and tests. The caller must currently normalize text before calling `encode_normalized`.
