# Voxlor System Contract

## What This Document Is

This document defines the rules, guarantees, and constraints of the Voxlor AI OS.
Any runtime behavior not documented here is undefined and may change without notice.

---

## Core Guarantees

### 1. Determinism

**Guarantee**: Given the same input, model, and tokenizer version, Voxlor produces the same output.

**Implementation**:
- Fixed-seed random where needed
- Deterministic tokenization (BPE)
- Immutable model weights (SafeTensors)
- Hash-based verification (Job traces)

**Verification**: Use `replay --diff` to verify determinism.

### 2. Auditability

**Guarantee**: Every inference is traceable via job traces stored in SVDB.

**Stored Data**:
- Input hash
- Output hash  
- Model CID
- Tokenizer version
- Resource usage

**Verification**: Use `trace export --format json` for audit reports.

### 3. Memory Provenance

**Guarantee**: Every memory item has tracked provenance.

**Tracked Fields**:
- Source job
- Confidence history
- Creation time
- Last access time

**Verification**: Use `memory explain --cid` for provenance reports.

---

## API Stability

### SDK v1.0.0

| API | Status |
|-----|--------|
| `VoxlorClient::new()` | Stable |
| `VoxlorClient::run()` | Stable |
| `VoxlorClient::replay()` | Stable |
| `VoxlorClient::inspect_memory()` | Stable |

See `docs/SDK_API_GUARANTEES.md` for full details.

### CLI Commands

| Command | Status |
|---------|--------|
| `voxlor run` | Stable |
| `voxlor replay` | Stable |
| `voxlor trace export` | Stable |
| `voxlor memory explain` | Stable |
| `voxlor validate` | Stable |
| `voxlor info` | Stable |

---

## Constraints

### Resource Limits

| Resource | Limit |
|----------|-------|
| Max prompt size | 32KB |
| Max memory items | Configurable |
| Job timeout | Configurable |

### What Voxlor Does NOT Do

- ❌ Web browsing
- ❌ Dynamic plugin loading
- ❌ Python runtime
- ❌ Multimodal inference
- ❌ Self-modification
- ❌ GPU orchestration

These are explicit non-features for v1.x.

---

## Security Model

### Capability Permissions

Capabilities can be enabled/disabled via `voxlor.toml`:

```toml
[permissions]
allow_reasoning = true
allow_summarization = true
allow_classification = true
allow_intent = false
```

Unauthorized capability requests are rejected with an explicit error.

### Memory Access

- Memory is scoped by job
- No cross-job memory leaks
- Provenance is mandatory

---

## Versioning

- **Kernel**: v1.0 FROZEN - no breaking changes
- **SDK**: v1.0.0 - semantic versioning
- **Config**: Backward compatible additions only

---

## Correct Framing

Voxlor is:
> "Deterministic AI infrastructure for governed, auditable intelligence."

Voxlor is NOT:
- An AGI system
- A ChatGPT replacement
- A "thinking" system
- A general-purpose AI platform
