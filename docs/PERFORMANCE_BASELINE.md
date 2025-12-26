# Performance Baseline

## Overview

This document captures baseline performance measurements for Voxlor v1.0.
These serve as comparison anchors for future optimization work.

## Test Environment

- **Date**: 2024-12
- **Rust Version**: 1.75+
- **Build**: Release (`cargo build --release`)

## Baseline Metrics

### Cold Start Latency

| Operation | Target | Notes |
|-----------|--------|-------|
| Model Load | <100ms | SafeTensors format |
| Tokenizer Init | <10ms | BPE vocabulary |
| SVDB Open | <50ms | Sled backend |
| Full Init | <200ms | All components |

### Inference Latency

| Model | Target | Notes |
|-------|--------|-------|
| Reasoning | <50ms | Single inference |
| Classification | <20ms | 8-class |
| Summarization | <100ms | Variable length |

### Memory Operations

| Operation | Target | Notes |
|-----------|--------|-------|
| Store | <5ms | Single item |
| Retrieve | <2ms | By CID |
| Vector Search | <50ms | Top-10, 1M items |

### Tokenizer

| Input Length | Target |
|--------------|--------|
| 10 chars | <1ms |
| 100 chars | <2ms |
| 1000 chars | <10ms |

### Replay Overhead

| Operation | Target | Notes |
|-----------|--------|-------|
| Hash Compute | <1ms | 64-bit xxhash |
| Trace Load | <5ms | From SVDB |
| Full Replay | <10ms overhead | vs original |

## Running Benchmarks

```bash
cd voxlor-runtime
cargo bench
```

Results saved to `target/criterion/`.

## Notes

- Benchmarks run on debug builds may be 10-100x slower
- SVDB performance degrades with item count
- First inference is slower (cold cache)
