# NOVA Runtime Architecture

## 1. Execution pipeline

`Model + tokenizer -> graph importer -> graph optimizer -> backend planner -> memory planner -> runtime scheduler -> CPU/GPU/NPU backend`

The initial implementation should not write a model format or tensor compiler from scratch. It should first integrate a proven inference backend, then add NOVA scheduling and measurement around it.

## 2. Device resources

- **CPU:** control flow, unsupported operators, small tensor operations, tokenizer and orchestration.
- **GPU:** supported tensor operators when a compatible Android graphics/compute backend is available.
- **NPU/DSP:** supported operators only through the device vendor or a compatible delegate. Presence and access must be detected at runtime.
- **RAM:** model weights, activations, KV cache and working buffers.
- **Storage:** model files and optional quantized variants. Storage is not a substitute for RAM.
- **Thermal/power signals:** guide throttling and backend selection; do not promise sustained peak performance.

The ISP, display and touch controller are not general-purpose neural-network compute units. They may provide input or presentation services, not arbitrary model execution.

## 3. Scheduling

For each graph partition, enumerate compatible backends. Reject candidates that cannot execute the required operators, exceed memory limits, or violate thermal/power policy. Estimate cost using on-device measurements rather than fixed assumptions.

A first cost model can be:

`score = latency_ms + alpha * energy_cost + beta * memory_pressure + gamma * thermal_risk`

The coefficients are configuration values. The scheduler must record its decision and measured outcome so estimates can be updated.

## 4. Safe optimization order

1. Establish baseline inference and correctness tests.
2. Quantize supported models and compare quality.
3. Reuse KV cache correctly.
4. Optimize memory allocation and tensor layout.
5. Enable existing CPU/GPU/NPU delegates where supported.
6. Evaluate speculative decoding only when a suitable draft model exists and verification overhead is lower than the saved work.
7. Add adaptive scheduling after collecting device measurements.

## 5. Android integration

The first target is an Android library/service, not a replacement operating system. Candidate integration layers include JNI/NDK for native Rust/C++ components and a proven inference runtime such as LiteRT, ExecuTorch or llama.cpp. Backend choice must follow compatibility tests for the target SoC and Android build.

## 6. Correctness and safety

- Compare optimized outputs with a known baseline using deterministic test prompts where possible.
- Record model, tokenizer, quantization, runtime and backend versions.
- Do not silently route private prompts or model data to a network service.
- Treat downloaded models and plugins as untrusted inputs.
- Keep a CPU fallback for unsupported accelerator operations.

## 7. Memory planning prototype

The `nova-memory` crate currently provides metadata-only primitives:
- Checked tensor byte sizing from shape and element type.
- Checked key/value cache sizing: `2 × layers × context_tokens × KV_heads × head_dim × bytes_per_element`.
- A bounded reservation ledger that rejects overcommit and detects duplicate or unknown releases.

This ledger accounts for planned memory; it does not allocate, own, or free tensor buffers. A future allocator must connect reservations to real buffer lifetimes and release them on every success, error, and cancellation path. KV-cache sizing must also account for the selected model's actual architecture, cache dtype, paging strategy, and runtime overhead before it can be treated as a device memory estimate.

### Reservation API

Callers can reserve a validated tensor directly with `MemoryBudget::reserve_tensor`, or calculate and reserve a key/value cache in one checked operation with `MemoryBudget::reserve_kv_cache`. If sizing fails or the budget is insufficient, the ledger remains unchanged. These APIs still reserve accounting capacity only; they do not allocate physical memory.

## 8. Model metadata validation prototype

The `nova-model` crate validates caller-supplied manifest metadata before a future loader opens large model files. It checks non-empty identifiers and weights, non-zero dimensions, hidden-size/head-dimension consistency, grouped-query KV-head divisibility, and checked arithmetic. It then estimates the minimum resident bytes as weight-file bytes plus the configured key/value cache.

This is deliberately not a file parser or model loader. Real loaders must independently validate container headers, tensor names/shapes, offsets, file bounds, tokenizer metadata, architecture compatibility and checksums before mapping or allocating data. The estimate excludes activations, temporary workspaces, allocator fragmentation, runtime overhead and OS memory pressure; it is not a promise that a model will fit.

## 9. GGUF header and metadata validation prototype

The `nova-format` crate reads the fixed 24-byte GGUF header using `Read + Seek`. It validates the `GGUF` magic, accepts versions 2 and 3, checks the file length, decodes tensor and metadata counts as little-endian integers, and rejects counts above configured limits without allocating from those counts.

The metadata validator walks the declared metadata records and supports GGUF scalar types (IDs 0–8 and 10–12) plus flat arrays of supported scalar types. It validates UTF-8 strings and booleans, limits each string to 1 MiB, each array to one million items, and total metadata bytes to 16 MiB. It stores only a compact type-count summary rather than retaining untrusted metadata values. Nested arrays are rejected by this prototype.

This remains a partial parser, not a model loader. It does not parse tensor names/descriptors, tensor dimensions, alignment, tensor data offsets, or weights. A subsequent stage must parse tensor descriptors with checked dimension products and alignment/offset arithmetic, then prove every tensor range is inside the actual file before any mapping or allocation.


## 10. GGUF tensor descriptor validation prototype

After metadata validation, nova-format can parse the tensor-info records without reading the weight payload. It bounds descriptor count and aggregate descriptor bytes, validates UTF-8 names and uniqueness, accepts ranks 1–4 with non-zero dimensions, and uses checked arithmetic for element and byte counts.

The storage-size implementation supports GGML F32 (type 0), F16 (type 1), Q4_0 (type 2), Q4_1 (type 3), Q5_0 (type 6), Q5_1 (type 7), and Q8_0 (type 8). For block-quantized formats it uses the upstream block widths and exact serialized block sizes, and requires the first tensor dimension to be divisible by the block width. Other quantized types are rejected rather than assigned an approximate size; each additional format needs its own verified block-size rule before its file range can be trusted. The parser reads general.alignment as UINT32 when present, rejects duplicate or invalid values, and otherwise uses the GGUF default of 32. It verifies aligned relative offsets, rejects overlapping tensor data ranges, and checks every computed data range against the file length.

This remains a metadata validator, not a model loader: it does not read or map tensor weights, decode quantization blocks, validate architecture-specific tensor naming, load a tokenizer, or run inference. Descriptor validation is not yet a substitute for validating the complete GGUF file against a production loader.


## 11. Bounded tensor payload streaming

The `stream_gguf_tensor` API copies a descriptor's payload to a caller-provided `Write` sink in fixed 64 KiB chunks. It checks the descriptor's absolute byte range against the declared GGUF file length and handles truncated underlying reads without allocating a tensor-sized buffer. This is a bounded byte-streaming primitive only: it is not a model loader, does not decode quantized blocks, does not construct runtime tensors, and does not perform checksum or architecture-level validation.


## 12. Transformer primitives prototype

The `nova-transformer` crate currently provides:
- Adjacent-pair rotary position encoding (RoPE) applied in place to a contiguous [heads, head_dim] slice, with an explicit rotary dimension and preserved non-rotary tail.
- A validated GQA layout that maps consecutive query heads to shared KV heads. Multi-head attention and multi-query attention are represented as special cases.
- A causal-position predicate that rejects attention to future key positions.

These are isolated, unit-tested CPU reference primitives. They are not yet connected to projection weights, the existing KV cache, a complete attention layer, prompt prefill, or token generation. RoPE convention and theta must be matched to each imported model's metadata; model-specific variants such as scaled RoPE are not implemented here.


## 13. RoPE-to-GQA cache path

The transformer crate now composes the rotary and attention primitives:
- `append_rotated_kv` validates that a cache matches the GQA KV-head layout, copies one token's key vector with fallible reservation, applies RoPE to keys only, and appends the rotated keys with unchanged values.
- `attend_gqa` validates the cache layout and invokes compact grouped-query attention. Several query heads reuse the same KV head without expanding or duplicating the cache.
- Runtime errors preserve whether the failure came from transformer validation or the attention/cache layer.

The tests cover a two-token case where RoPE changes the attention weighting, a failed RoPE append that leaves the cache unchanged, and mismatched cache/layout rejection. This remains a one-token decode primitive: it does not yet include Q/K/V projection matrices, RMSNorm, residual connections, full prompt prefill, batching, or end-to-end text generation.


## 14. Single-token Transformer block prototype

`run_transformer_block` now composes the current CPU reference operations into one pre-norm decoder block for one token:
- Attention RMSNorm, Q/K/V linear projections, query/key RoPE, compact GQA attention, output projection and residual addition.
- Second RMSNorm, gate/up projections, SwiGLU (`SiLU(gate) * up`), down projection and the second residual addition.
- Caller-supplied weights, GQA layout, token position, RoPE parameters, epsilon and tensor memory limits.
- The caller owns a separate KV cache for each layer. The block stages cache mutation on a cloned cache and commits it only after the complete block succeeds, so ordinary validation/operation errors do not append a partial token.

This is a single-token F32 CPU reference block, not a complete model runtime. It does not implement prompt prefill, multi-layer orchestration, tokenizer/model loading, model-specific RoPE scaling, optimized fused kernels, quantized weight execution in the block, GPU/NPU delegates, Android integration or text generation. Cache staging currently clones the bounded cache and is correctness-oriented rather than memory/performance optimized.


## 15. Multi-layer single-token runner

`run_transformer_layers` executes a caller-supplied ordered slice of `TransformerLayer` definitions for one token. Every layer carries its own GQA layout and immutable projection/norm weights; the caller supplies a matching KV cache slice, with one cache per layer. The runner checks that the stack is non-empty and that layer/cache counts match before starting, then passes each layer's output hidden vector into the next layer.

Cache updates are committed per layer, not transactionally across the entire stack. If a later layer fails, earlier layer caches may already contain the current token; the caller must reset the sequence caches before retrying. This is intentionally documented rather than hiding partial progress. The runner remains F32 CPU reference code using caller-provided weights; it does not yet load a model, process a prompt sequence, batch requests, or generate token IDs.


## 16. Sequential embedding prompt prefill

`prefill_embeddings` accepts a sequence of token embeddings that have already been produced by an upstream tokenizer/embedding stage. It evaluates each embedding at its absolute position through the complete ordered layer stack, using the existing per-layer KV caches. This token-by-token causal execution is a simple correctness path: each token can attend to the prefix already stored in every layer's cache. The API returns one final hidden-state vector per input embedding.

The implementation pre-validates the full position range and reserves output capacity before processing, so position overflow and output-vector reservation failure occur before cache mutation. Each token still commits cache updates layer by layer. If a model operation fails partway through the prompt, caches may contain a successfully processed prefix (and, in a multi-layer failure, partial progress for the failing token); reset all sequence caches before retrying.

This is not optimized parallel prompt prefill. It does not accept raw text, tokenize, perform embedding-table lookup, load model weights, compute final vocabulary logits, sample tokens, or generate text. It remains F32 CPU reference code with caller-provided weights.


## 17. Vocabulary logits and token selection primitives

The `nova-generation` crate adds two isolated stages:
- `project_logits` applies a caller-supplied output matrix shaped [vocabulary, hidden] to a final hidden vector, optionally with a bias, producing one logit per vocabulary entry.
- `greedy_token` selects the largest logit, resolving ties to the lowest token index.
- `sample_top_k` performs numerically shifted softmax sampling over the highest top-k logits. It accepts a caller-provided uniform random value in [0, 1), so deterministic tests and the application's RNG policy remain outside the crate.

These are token-selection primitives only. There is no tokenizer, stop-token handling, repetition penalty, top-p sampling, random-number generator, autoregressive generation loop, model-specific output-head loader, or end-to-end text generation yet. The caller must ensure the output weights and vocabulary ordering match the model and tokenizer.

## 18. Autoregressive token generation reference loop

The nova-generation generate_greedy API now connects the current CPU reference components into a bounded token-ID generation path:
1. Look up each prompt token in a caller-supplied F32 embedding table.
2. Run each embedding through the ordered Transformer layer stack, advancing one caller-owned KV cache per layer.
3. Apply the caller-supplied final RMSNorm scale and project the final hidden state to vocabulary logits.
4. Select the next token with deterministic greedy argmax, optionally stopping when the selected ID equals the caller's EOS ID.
5. Look up and evaluate each generated token before selecting the following token, up to the configured maximum.

The function validates vocabulary/hidden dimensions and the complete position range before the first cache mutation. It returns generated token IDs, the next absolute position, and whether EOS stopped the request. The caller still owns all weights, cache allocation/capacity, tokenizer, RNG policy for sampling, and model metadata.

This is the first connected autoregressive reference loop, not a production text-generation runtime. It accepts token IDs rather than text, uses F32 CPU operations, and requires already-loaded caller-supplied tensors. It does not yet load GGUF models, map model-specific tensor names, implement tokenizer decoding, sampling policies beyond the separate top-k primitive, repetition penalties, cancellation, batching, optimized prefill, quantized execution inside Transformer layers, or Android hardware delegates.

## 19. Bounded GGUF tensor loading bridge

The nova-loader crate adds two connected operations:
- inspect_gguf reads and validates the fixed header, metadata records and tensor descriptors in sequence, returning an index without loading tensor payloads.
- load_tensor_f32 streams one previously validated tensor payload into a bounded byte buffer, decodes the supported GGML storage type through nova-quant, rejects non-finite decoded weights, and constructs a bounded row-major TensorF32.

The loader enforces a maximum input-payload budget and intersects decode limits with the tensor allocator's element and byte limits before dequantization. It releases the serialized payload buffer after decoding. GGUF stores dimension zero as the fastest-varying axis, so the returned row-major tensor reverses the dimension list while preserving flattened data order.

The current supported payload types are F32, F16, Q4_0, Q4_1, Q5_0, Q5_1 and Q8_0. Unsupported GGML types are rejected by the existing decoder rather than guessed. Tests cover F32 payload loading and dimension order, payload-budget rejection, and non-finite weights.

This is a single-tensor loading bridge, not a complete model loader. It does not yet retain all tokenizer metadata, identify architecture-specific tensor names, assemble layer weights into TransformerLayer structures, tie embeddings/output heads, validate model-specific RoPE settings, or load a complete model into a runtime. The caller must first obtain a validated GGUF index and choose the required tensors.

## 20. Llama tensor-role mapping prototype

The nova-llama crate indexes known Llama-style GGUF tensor names and records the descriptor index for each role: token embeddings, final output norm, optional output projection, and the nine required tensors in each transformer layer. It validates layer indices, required roles, embedding/output dimensions, hidden dimensions, matching K/V projection widths, matching FFN gate/up widths, and FFN down-projection dimensions. Missing output projection is represented as tied output embeddings; the mapper does not synthesize or load that tensor.

The mapping is deliberately conservative and name-based. It does not infer attention-head counts, RoPE parameters, vocabulary tokenizer behavior, architecture variants, or quantization support. It is not yet a complete model assembler and must not be used to claim that arbitrary Llama-family GGUF files are loadable.
