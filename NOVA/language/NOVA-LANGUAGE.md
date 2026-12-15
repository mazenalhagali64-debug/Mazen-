# NOVA Workload Language (draft)

NOVA-L is a proposed declarative format for describing inference workloads and runtime constraints. It is not yet a general-purpose programming language and does not execute by itself.

## Example

```nova
model "local-assistant"
  format = "gguf"
  quantization = "Q4_K_M"

runtime
  network = "disabled"
  memory_budget_mb = 2800
  thermal_policy = "balanced"

backend
  cpu = "allowed"
  gpu = "auto"
  npu = "auto"

generation
  max_tokens = 256
  kv_cache = "enabled"
  speculative_decoding = "auto"
```

## Design rules
- The format describes intent and constraints, not guaranteed hardware placement.
- `auto` means capability detection and measurement, never blind accelerator use.
- Unknown fields must produce a clear validation error or be safely ignored only when explicitly marked optional.
- Secrets and raw user prompts do not belong in configuration files.
- A future compiler may translate NOVA-L into backend-specific execution plans.

## Planned implementation stages
1. Define a versioned grammar.
2. Add parser and schema validation.
3. Convert parsed configuration into a typed runtime configuration.
4. Add capability detection and backend planning.
5. Add compatibility and malformed-input tests.
