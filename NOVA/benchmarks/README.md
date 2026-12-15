# NOVA Benchmark Plan

No speedup is claimed until these tests run on physical devices.

## Required measurements
- Time to first token (TTFT), p50 and p95.
- Generation throughput (tokens/second), p50 and p95.
- Peak resident memory and KV-cache size.
- Battery/energy estimate where a trustworthy measurement is available.
- Device temperature and sustained performance after repeated runs.
- Output correctness and quality against the same model/runtime baseline.

## Fair comparison
Keep model weights, tokenizer, prompt, context length, output length, quantization and warm/cold cache state identical. Report runtime and backend versions. Repeat enough runs to account for noise and thermal throttling.

## Device matrix
Start with the user's Redmi 15C, then add at least one device with a documented NPU and one different GPU vendor. Record exact SoC, RAM, Android version and available backend delegates.

## First milestone
Benchmark a small, locally stored model through one established inference runtime. Then compare baseline CPU execution with each supported accelerator. Only after that should NOVA's scheduler be evaluated.

## Portable CPU kernel microbenchmark

A small Rust microbenchmark is available for the reference kernels:

```sh
cargo run --release -p nova-kernels --example kernel_bench
```

It reports total elapsed time and average time per iteration for a 64×64
F32 matrix multiplication and an INT8 dot product. Run it on the target
physical device and record the CPU model, OS version, power mode, temperature,
and whether the device was thermally throttled. Repeat runs; this simple
harness is an initial diagnostic, not a statistically rigorous benchmark
suite and not evidence of model token-generation speed.
