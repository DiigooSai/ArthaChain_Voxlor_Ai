# Voxlor AI Operating System

> **Heavy intelligence in architecture, light intelligence in models**

Voxlor is a decentralized AI Operating System (Cognitive Mesh) built in pure Rust. Intelligence is distributed across specialized models, memory is stored in SVDB, and AI evolution is governed by blockchain rules.

## Quick Start

```bash
# Export model (Python)
cd ai-models && python3 reasoning/export.py

# Run AI OS (Rust)
cd voxlor-runtime
RUST_LOG=info cargo run -- \
  --prompt "Your question here" \
  --model-path ../ai-models/reasoning_model.safetensors \
  --db-path ./voxlor_storage
```

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Voxlor AI OS                         │
├─────────────────────────────────────────────────────────┤
│  Cognitive Core (Rust)                                  │
│  ├── Intent Analysis                                    │
│  ├── Task Planning                                      │
│  └── Memory Retrieval                                   │
├─────────────────────────────────────────────────────────┤
│  Inference Engine (ndarray + safetensors)               │
│  ├── Text Tokenization                                  │
│  └── Matrix Operations                                  │
├─────────────────────────────────────────────────────────┤
│  SVDB (sled)                                            │
│  ├── Persistent Storage                                 │
│  ├── Vector Search                                      │
│  └── CID-based Audit Trail                              │
├─────────────────────────────────────────────────────────┤
│  Governance (ethers-rs)                                 │
│  ├── AIJobManager                                       │
│  └── ProofOfCompute                                     │
└─────────────────────────────────────────────────────────┘
```

## Project Structure

```
voxlor/
├── ai-models/           # Python: Model training & export
│   └── reasoning/       # Reasoning model export scripts
├── voxlor-runtime/      # Rust: AI OS Runtime
│   ├── src/
│   │   ├── cognitive/   # Thinking engine
│   │   ├── inference/   # Model execution
│   │   └── svdb/        # Memory interface
│   └── tests/           # Integration tests
├── svdb-core/           # Rust: Persistent storage
└── contracts/           # Rust: Blockchain governance
```

## Core Principles

| Principle | Implementation |
|-----------|----------------|
| Rust-Owned Logic | All orchestration in Cognitive Core |
| Stateless Models | Python exports weights only |
| SVDB Mandatory | All memory through persistent store |
| Verifiable Compute | Proof generated per job |

## Tests

```bash
cd voxlor-runtime && cargo test
# ✅ 6 tests pass
```

## License

MIT
