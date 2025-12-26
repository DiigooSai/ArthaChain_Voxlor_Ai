# What Voxlor IS NOT

This document prevents scope creep and misunderstandings.

## NOT a General LLM

Voxlor does not compete with GPT, Claude, or Gemini.
It is infrastructure, not a foundation model.

## NOT AutoGPT / AutoGen

Voxlor agents are minimal:
- No internet access
- No recursive self-improvement
- No tool use (in v1)
- No autonomous goal-seeking

## NOT Prompt Engineering

There are no "system prompts" or "prompt templates".
Intelligence comes from:
- Model mesh routing
- Memory retrieval
- Deterministic logic

## NOT Python-Based Inference

Python is used ONLY for:
- Model training
- Weight export

Runtime inference is 100% Rust.
No Python interpreters run in production.

## NOT a Database

SVDB stores data, but Voxlor is not a database product.
SVDB is the memory layer of an AI system.

## NOT Magic

Every output is:
- Reproducible
- Traceable
- Verifiable
- Auditable

If you can't explain it, it doesn't belong in Voxlor.
