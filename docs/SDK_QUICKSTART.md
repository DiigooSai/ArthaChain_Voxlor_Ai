# SDK Quickstart

Get started with the Voxlor SDK in 5 minutes.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
voxlor-sdk = { path = "../voxlor-sdk" }
tokio = { version = "1.0", features = ["full"] }
```

## Basic Usage

```rust
use voxlor_sdk::{VoxlorClient, ClientConfig};

#[tokio::main]
async fn main() {
    // Create client
    let config = ClientConfig {
        model_path: "reasoning_model.safetensors".into(),
        db_path: "storage/voxlor_db".into(),
    };
    let client = VoxlorClient::new(config).unwrap();
    
    // Run inference
    let result = client.run("What is Voxlor?").await.unwrap();
    println!("Output: {:?}", result.job.output);
    println!("Job ID: {}", result.job.id);
    
    // Get trace
    let trace = client.get_trace(&result.job.id).await;
}
```

## Key Methods

| Method | Purpose |
|--------|---------|
| `VoxlorClient::new()` | Initialize client |
| `client.run(prompt)` | Run inference |
| `client.replay(job_id)` | Verify determinism |
| `client.get_trace(job_id)` | Get job trace |
| `client.list_memory(query)` | List memory items |

## What NOT To Do

- Don't duplicate inference logic outside the SDK
- Don't bypass SVDB for memory operations
- Don't modify model weights at runtime
