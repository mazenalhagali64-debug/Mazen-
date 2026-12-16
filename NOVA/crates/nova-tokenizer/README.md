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

## Not yet implemented
This is not yet a complete GGUF tokenizer. Model-specific normalization,
dummy-prefix and whitespace handling, byte fallback encoding, special-token
recognition in input text, SentencePiece BPE, GPT-2 byte-level BPE, and
architecture-specific pre-tokenization still need dedicated implementations
and tests. The caller must currently normalize text before calling
`encode_normalized`. Token classifications and special-token IDs are exposed
as metadata; they are not yet applied automatically during encoding.
