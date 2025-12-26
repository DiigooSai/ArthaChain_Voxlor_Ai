# Voxlor v1 Maintenance Policy

## Status: STABLE INFRASTRUCTURE

Voxlor v1.x is now in **maintenance mode**.

---

## What Maintenance Means

Maintenance is **NOT** about:
- Adding intelligence
- New features
- Making it smarter

Maintenance **IS** about:
- Protecting what already works
- Ensuring it continues to work unchanged for 6–12 months
- Building trust with enterprises, developers, and auditors

---

## Four Pillars of Maintenance

### 1. Stability
> Anything that works today must still work 6–12 months from now.

- Fix real bugs (not add features)
- Handle edge cases cleanly
- Ensure backward compatibility
- Tighten error messages
- Improve diagnostics

### 2. Security
> Close doors, not open new ones.

- Strict validation of config inputs
- Capabilities cannot be bypassed
- No cross-job memory leaks
- Detect tampered traces

### 3. Performance Consistency
> Not optimization — just consistency.

- Latency does not regress
- Replay overhead stays predictable
- Memory lookup remains bounded

### 4. Operational Reliability
> Safe in real environments.

- Clear startup errors
- Clean shutdown behavior
- Safe crash recovery
- Structured logs

---

## What v1 Accepts

| Type | Accept? | Example |
|------|---------|---------|
| 🐛 Bug fixes | ✅ Yes | Fix memory leak |
| 🔒 Security fixes | ✅ Yes | Patch CVE |
| 📚 Documentation | ✅ Yes | Clarify API |
| ⚡ Performance fix | ✅ Yes | Fix regression |
| ✨ New features | ❌ No | Add model |
| 🔄 Breaking changes | ❌ No | Change trait |

---

## Rule

> **"No new features without a v2 RFC"**

---

## Why This Matters

**Maintenance is not about making Voxlor smarter.**
**It's about making Voxlor trustworthy.**

Once trust is established, everything else becomes easier.
