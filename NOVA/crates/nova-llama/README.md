# NOVA Llama Metadata and Tensor Mapping

This crate currently provides two conservative GGUF helpers for the common
Llama tensor layout:

- Extracts architecture, vocabulary size, layer count, hidden size, attention
  heads, KV heads, context length, and RoPE frequency base from retained GGUF
  metadata.
- Builds a validated role index for the expected global and per-layer tensor
  descriptors.

## Safety and support boundaries

- Missing required metadata and unsupported architecture names are errors;
  dimensions are not guessed.
- If `llama.attention.head_count_kv` is absent, the GGUF default of one KV
  head per attention head is used.
- This is not a full model loader. It does not read weight payloads, assemble
  transformer weights, infer all architecture variants, or prove that a
  checkpoint can run on a particular device.
- Tensor mapping currently targets the listed common Llama names and layouts.
