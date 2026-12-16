# NOVA Tokenizer

This crate currently contains a bounded Viterbi unigram segmentation core and
GGUF tokenizer metadata readers.

## Implemented
- Builds a character trie from token pieces and finite scores.
- Finds the highest-scoring segmentation of caller-supplied normalized Unicode text.
- Constructs its unigram vocabulary from GGUF `tokenizer.ggml.tokens` and
  `tokenizer.ggml.scores` arrays.
- Reads optional `tokenizer.ggml.token_type` classifications (NORMAL, UNKNOWN,
  CONTROL, USER_DEFINED, UNUSED, BYTE).
- Reads and range-checks optional unknown, BOS, EOS, and padding token IDs.
- Bounds vocabulary size, token length, and input length.
- Recognizes inline Control/UserDefined pieces using longest-match selection.
- Supports GGUF UTF-8 byte fallback for unsegmentable Unicode scalars, with explicit errors for missing byte pieces.
- Decodes token IDs back to UTF-8 text, including contiguous GGUF byte-token runs; rejects invalid IDs and malformed UTF-8.

## Not yet implemented
This is not yet a complete GGUF tokenizer. Model-specific normalization,
dummy-prefix and whitespace handling,  SentencePiece BPE, GPT-2 byte-level BPE, and
architecture-specific pre-tokenization still need dedicated implementations
and tests. The caller must currently normalize text before calling
`encode_normalized`. Inline special-token recognition is available through `encode_with_special_tokens`;
Control and UserDefined pieces are matched longest-first, while ordinary spans use
Viterbi segmentation. The caller must pass the vocabulary pieces and parsed token
metadata. UTF-8 byte fallback is available through `encode_with_byte_fallback` and is also used for ordinary spans by `encode_with_special_tokens`. Byte pieces must be classified as BYTE and use the `<0xHH>` spelling; missing byte IDs return an explicit error. BOS/EOS insertion remains caller-controlled. `decode` restores byte-token runs but intentionally leaves model-specific whitespace detokenization and normalization to the caller.
