# NOVA — Mobile AI Inference Engine

NOVA is an experimental, offline-first inference runtime focused on making local AI models run efficiently on Android devices.

## Project goals
- Measure and reduce time-to-first-token and token-generation latency.
- Use CPU, GPU and NPU only through supported device backends.
- Schedule operations according to measured latency, memory, power and thermal constraints.
- Keep model data and inference local by default.
- Preserve model correctness: optimizations must be checked against a baseline.

## Important scope
NOVA does not claim to run Claude-class models on a mid-range phone. The first milestone is a measurable runtime prototype and benchmark harness. Model quality is determined primarily by model architecture, weights and training; a runtime can improve execution efficiency but cannot create missing model capability.

## Repository layout
- `docs/ARCHITECTURE.md` — system design and constraints.
- `language/NOVA-LANGUAGE.md` — proposed declarative workload language.
- `crates/nova-scheduler/` — first Rust scheduling prototype.
- `crates/nova-kernels/` — portable CPU reference kernels for F32 matrix multiplication and INT8 dot products, with unit tests and a microbenchmark example.
- `crates/nova-tensor/` — owned row-major F32 tensor buffers with checked shapes, fallible allocation and caller-defined element/byte limits.
- `crates/nova-ops/` — Linear (W*x+b), Embedding, RMSNorm, SiLU and residual-add reference operations, including a quantized-decode-to-tensor-to-Linear integration test.
- `crates/nova-attention/` — bounded F32 KV cache with append-only token storage, standard multi-head attention, and GQA attention where multiple query heads share compact KV heads.
- `crates/nova-generation/` — vocabulary-logit projection, greedy/top-k token selection, and a bounded autoregressive greedy loop connecting prompt token IDs, embedding lookup, transformer layers/KV caches, final RMSNorm, output projection and EOS stopping.
- `crates/nova-transformer/` — validated adjacent-pair RoPE, GQA/MQA mapping, RoPE-aware KV cache, compact GQA attention, and a composed single-token pre-norm Transformer block with SwiGLU feed-forward plus ordered multi-layer orchestration with one independent KV cache per layer, plus sequential causal prefill over caller-supplied token embeddings.
- `crates/nova-memory/` — checked tensor/KV-cache sizing plus bounded reservations (metadata only).
- `crates/nova-model/` — model-manifest metadata validation and minimum weights + KV-cache memory estimates (no model files loaded).
- `crates/nova-quant/` — bounded F32/F16 decoding and GGML Q4_0, Q4_1 and Q8_0 dequantization into F32 with exact payload-length and output-memory checks.
- `crates/nova-format/` — bounded GGUF header, metadata and tensor-descriptor validator; it validates supported tensor storage ranges and streams payload bytes.
- `crates/nova-loader/` — bounded single-tensor GGUF payload loading, dequantization and conversion into row-major F32 tensors; it is not yet a full model importer.
- `crates/nova-llama/` — conservative Llama-style GGUF tensor-name indexing and required-weight/shape validation; it does not yet load a complete architecture.
- `benchmarks/README.md` — reproducible measurement plan.

## Current status
Early prototype. Includes tested portable CPU reference tensor kernels, a cost-based backend planner, runtime planning interfaces, inference metric helpers, a draft workload-language specification, a microbenchmark example, checked tensor and KV-cache sizing, direct bounded tensor/KV-cache reservations, validated model metadata and minimum memory estimation, a bounded GGUF header, metadata and tensor-descriptor validator, and GitHub Actions CI. The GGUF code validates the fixed 24-byte header, magic, versions 2–3, file length and conservative count limits. It then validates metadata keys and scalar/array values with UTF-8, boolean, string-length, array-length and total-byte limits; it retains only a compact summary and rejects nested arrays. It also parses tensor names, ranks, dimensions, supported F32/F16 plus selected Q4_0, Q4_1, Q5_0, Q5_1 and Q8_0 block types, and relative offsets, validates the configured/default alignment and checks tensor byte ranges against file length. Other quantized tensor types are deliberately rejected until their exact block-size rules are implemented; supported block-quantized types also require the first dimension to be divisible by the block width. It includes an opt-in fixed-buffer streaming API for copying one validated tensor payload to a caller-provided sink; it does not allocate whole tensors. The `nova-quant` crate decodes F32/F16 and dequantizes Q4_0, Q4_1, Q5_0, Q5_1 and Q8_0 payloads into bounded F32 output buffers, checking full shape, exact payload length and caller-provided element/byte limits. The CPU kernels consume decoded Q4_1 weights in a decode-then-matmul test. The new `nova-tensor` crate adds owned, bounded F32 buffers and row-major indexing; `nova-ops` adds Linear and Embedding reference operations, with a decode → tensor → Linear integration test. Other GGML quantization formats remain unsupported. The kernels are correctness baselines, not optimized SIMD/GPU implementations. The memory crate is a sizing/accounting prototype; it does not allocate tensor buffers or implement a live KV cache. The attention crate provides a bounded in-memory append-only KV cache and single-token scaled dot-product attention. `nova-transformer` now composes RMSNorm, Q/K/V projections, RoPE, GQA attention, output projection, residual connections and a SwiGLU feed-forward network into a single-token F32 CPU reference block. Cache updates are staged and committed only after the block succeeds. This is still not end-to-end inference: prompt prefill, tokenizer, complete model loader, optimized/fused kernels, quantized block execution, cache paging/eviction, Android integration and GPU/NPU delegates are not implemented. Multi-layer orchestration processes one token through caller-supplied layer weights. `prefill_embeddings` now processes a sequence of already-computed token embeddings sequentially, advancing one KV cache per layer and returning one hidden-state output per input token. It is a correctness-first causal prefill path, not parallel/optimized prefill; it does not tokenize text, look up token embeddings, or load model weights. The separate `nova-generation` crate now projects hidden states through caller-supplied vocabulary weights and offers greedy/top-k token selection, and generate_greedy now connects prompt token IDs, embedding lookup, the multi-layer transformer/KV caches, final RMSNorm, vocabulary projection and greedy next-token selection, with a maximum-token bound and optional EOS stop. This is a token-ID reference loop using caller-supplied F32 weights; it is not raw-text chat, tokenizer support, a GGUF model loader, or optimized mobile inference. If a later token fails, caches retain the successfully processed prefix and must be reset before retrying.

## Development principles
1. Establish a reproducible baseline before optimizing.
2. Never assume a hardware accelerator exists or is faster.
3. Fall back safely when an operation is unsupported.
4. Measure latency, memory, energy and temperature together.
5. Keep experimental features behind explicit configuration.

## License
TBD. Choose a license before publishing reusable code or accepting contributions.
