# Voxlor v1 — Maintenance Checklist

> **Goal**: Ensure Voxlor continues to work exactly as designed for the next 6–12 months
> 
> **Rule**: Maintenance improves reliability and trust, not intelligence

---

## 🔒 1. Stability Maintenance (TOP PRIORITY)

Before merging any change, confirm:

- [ ] Existing CLI commands still work:
  - `voxlor info`
  - `voxlor validate`
  - `voxlor run`
  - `voxlor replay`
  - `voxlor memory explain`

- [ ] All existing tests pass without modification

- [ ] No core trait signatures were changed:
  - `InferenceModel`
  - `MemoryProvider`
  - `CognitiveCore`
  - `Agent`

- [ ] Storage schema changes are backward-compatible
  (use `#[serde(default)]` or migration logic)

- [ ] Old data does not crash the system

- [ ] Errors fail gracefully with clear messages

❌ **Reject PR if:**
- It breaks backward compatibility without a version bump
- It silently changes behavior

---

## 🔐 2. Security Maintenance

Verify regularly:

- [ ] All config values are strictly validated at startup
- [ ] Capability permissions cannot be bypassed via config or SDK
- [ ] Unauthorized model usage is explicitly rejected
- [ ] `memory explain` respects job ownership and permissions
- [ ] Replay fails if traces are tampered with
- [ ] No cross-job or cross-tenant memory leaks

❌ **Reject PR if:**
- It weakens permission checks
- It introduces implicit trust assumptions

---

## ⏱ 3. Performance Consistency (NOT Optimization)

On every release or significant change:

- [ ] Run benchmarks (`cargo bench`)
- [ ] Compare results with `docs/PERFORMANCE_BASELINE.md`
- [ ] Ensure:
  - Latency does not regress
  - Replay overhead is stable
  - Memory lookup time remains bounded

✅ **Allowed:**
- Measuring
- Alerting on regressions

❌ **Not allowed:**
- Optimizing without evidence
- Trading determinism for speed

---

## 🧯 4. Operational Reliability

Verify operational behavior:

- [ ] Startup validation catches misconfigurations
- [ ] Clear errors when:
  - Config is invalid
  - Models are missing
  - Storage is unavailable
- [ ] Runtime shuts down cleanly
- [ ] Logs are structured, readable, actionable
- [ ] Crash recovery does not corrupt memory or traces

---

## 🧪 5. Testing Discipline

Every maintenance change must:

- [ ] Add or update tests if behavior changes
- [ ] Include unit tests and failure tests (where applicable)
- [ ] Never remove tests to "make CI pass"

**Minimum bar:**
- All existing tests pass
- New edge cases are covered

---

## 📄 6. Documentation Integrity

Keep docs accurate:

- [ ] Update docs when behavior or constraints change
- [ ] Keep these files consistent:
  - `SYSTEM_CONTRACT.md`
  - `WHAT_VOXLOR_IS.md`
  - `WHAT_VOXLOR_IS_NOT.md`
- [ ] No undocumented behavior changes

---

## 🚫 7. Explicitly NOT Allowed During Maintenance

Do NOT:

- ❌ Add new AI models
- ❌ Change model routing logic
- ❌ Modify agent lifecycle
- ❌ Add new capabilities
- ❌ Introduce Python runtime logic
- ❌ Change kernel behavior

These require **v2 design approval**, not maintenance.

---

## 🧠 Final Rule (Non-Negotiable)

> **If a change improves "intelligence" but weakens trust, it is rejected.**

Maintenance exists to protect guarantees — nothing else.
