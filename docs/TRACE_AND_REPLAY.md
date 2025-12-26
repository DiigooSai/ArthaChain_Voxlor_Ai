# Trace and Replay

How Voxlor ensures determinism and auditability.

## Job Trace

Every job stores:

```rust
struct JobTrace {
    job_id: String,
    input_cid: String,
    output_cid: String,
    model_cid: String,
    tokenizer_version: String,
    input_hash: u64,
    output_hash: u64,
    resources: ResourceUsage,
}
```

## Replay

Replay verifies determinism:

```bash
cargo run -- replay --job_id job_xxx
```

Output:
```
✅ Match: input_hash == replay_hash
```

Or:
```
❌ Mismatch: expected 123 got 456
```

## SDK Replay

```rust
let result = client.replay("job_xxx").await?;
if result.is_match() {
    println!("Determinism verified!");
}
```

## Resource Usage

Every job tracks:

```rust
struct ResourceUsage {
    latency_ms: u64,
    tokens: u32,
    memory_bytes: u64,
    model_size_bytes: u64,
}
```

## Structured Logs

Every job emits JSON logs:

```json
{
  "timestamp": 1703001600,
  "level": "INFO",
  "job_id": "job_xxx",
  "model_cid": "reasoning_model.safetensors",
  "latency_ms": 50,
  "memory_hits": 2,
  "proof_hash": 12345678
}
```

## What NOT To Do

- Don't skip trace storage
- Don't modify traces after creation
- Don't use different tokenizers for replay
