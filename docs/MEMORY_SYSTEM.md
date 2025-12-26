# Memory System

How Voxlor's memory works.

## Architecture

```
┌─────────────────┐
│   Cognitive     │
│     Core        │
└────────┬────────┘
         │ store/retrieve
         ▼
┌─────────────────┐
│  MemoryPolicy   │
│  (Rust logic)   │
└────────┬────────┘
         │ score = sim × conf × fresh
         ▼
┌─────────────────┐
│     SVDB        │
│   (sled db)     │
└─────────────────┘
```

## Memory Policy

Score formula:
```
score = (similarity × sim_weight) + 
        (confidence × conf_weight) + 
        (freshness × fresh_weight)
```

Where:
- `similarity`: Cosine similarity to query
- `confidence`: How confident we are in this memory
- `freshness`: Decay based on age

## Presets

```rust
// Favor recent memories
MemoryPolicy::recent_first()

// Favor relevant memories
MemoryPolicy::relevant_first()

// Custom
MemoryPolicy {
    similarity_weight: 0.5,
    confidence_weight: 0.3,
    freshness_weight: 0.2,
    decay_half_life_secs: 86400,
    ..Default::default()
}
```

## Pruning

```bash
# Prune memories older than 30 days
cargo run -- memory prune --older-than 30d
```

## What NOT To Do

- Don't store in local variables
- Don't bypass SVDB
- Don't use external databases
