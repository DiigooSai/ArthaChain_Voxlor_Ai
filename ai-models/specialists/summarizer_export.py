import torch
import torch.nn as nn
from safetensors.torch import save_file

class Summarizer(nn.Module):
    """
    Simple extractive summarizer: maps 128-dim input to 32-dim summary
    Uses attention-like scoring to extract key features
    """
    def __init__(self, input_dim=128, output_dim=32):
        super().__init__()
        self.attention = nn.Linear(input_dim, input_dim)
        self.compress = nn.Linear(input_dim, output_dim)
        self.softmax = nn.Softmax(dim=-1)
    
    def forward(self, x):
        # Compute attention weights
        weights = self.softmax(self.attention(x))
        # Apply attention
        attended = x * weights
        # Compress to summary
        return self.compress(attended)

def export_summarizer():
    model = Summarizer()
    model.eval()
    
    tensors = {
        "summarizer.attention.weight": model.attention.weight.data,
        "summarizer.attention.bias": model.attention.bias.data,
        "summarizer.compress.weight": model.compress.weight.data,
        "summarizer.compress.bias": model.compress.bias.data,
    }
    
    save_file(tensors, "summarizer_model.safetensors")
    print("Summarizer exported to summarizer_model.safetensors")
    print(f"  Input: {128} dimensions")
    print(f"  Output: 32 dimensions (summary vector)")

if __name__ == "__main__":
    export_summarizer()
