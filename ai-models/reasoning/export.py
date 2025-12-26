import torch
import torch.nn as nn
from safetensors.torch import save_file
import os

class SimpleReasoningModel(nn.Module):
    def __init__(self):
        super().__init__()
        self.weight = nn.Parameter(torch.randn(10, 10))

    def forward(self, x):
        return x @ self.weight

def export_model():
    model = SimpleReasoningModel()
    model.eval()
    
    # Export to safetensors for Candle (Pure Rust)
    tensors = {
        "weight": model.weight.data
    }
    
    save_file(tensors, "reasoning_model.safetensors")
    print("Model exported to reasoning_model.safetensors (Format: SafeTensors)")

if __name__ == "__main__":
    export_model()
