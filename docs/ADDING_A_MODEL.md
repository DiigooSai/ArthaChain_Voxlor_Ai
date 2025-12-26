# Adding a Model

How to add a specialist model to Voxlor.

## Step 1: Python Export

Create a new file in `ai-models/specialists/`:

```python
import torch
import torch.nn as nn
from safetensors.torch import save_file

class MyModel(nn.Module):
    def __init__(self, input_dim=128, output_dim=10):
        super().__init__()
        self.fc = nn.Linear(input_dim, output_dim)
    
    def forward(self, x):
        return self.fc(x)

def export():
    model = MyModel()
    model.eval()
    
    tensors = {
        "my_model.fc.weight": model.fc.weight.data,
        "my_model.fc.bias": model.fc.bias.data,
    }
    save_file(tensors, "my_model.safetensors")

if __name__ == "__main__":
    export()
```

## Step 2: Add Capability

In `mesh/mod.rs`, add to the enum:

```rust
pub enum ModelCapability {
    // ... existing
    MyNewCapability,
}
```

## Step 3: Register in Mesh

```rust
let model = Arc::new(NdarrayModel::load("my_model.safetensors")?);
mesh.register(ModelCapability::MyNewCapability, model);
```

## Step 4: Add Tests

```rust
#[test]
fn test_my_model() {
    let model = NdarrayModel::load("my_model.safetensors").unwrap();
    let result = model.infer(json!({"text": "test"}));
    assert!(result.is_ok());
}
```

## Constraints

- Models MUST be stateless
- Export to SafeTensors only
- Use same tokenizer version
- All inference in Rust
