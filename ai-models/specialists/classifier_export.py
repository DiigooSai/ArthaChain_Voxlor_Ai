import torch
import torch.nn as nn
from safetensors.torch import save_file

class TextClassifier(nn.Module):
    """
    Simple text classifier: maps 128-dim input to 5 classes
    Classes: [question, statement, command, greeting, other]
    """
    def __init__(self, input_dim=128, num_classes=5):
        super().__init__()
        self.fc1 = nn.Linear(input_dim, 64)
        self.fc2 = nn.Linear(64, num_classes)
        self.relu = nn.ReLU()
    
    def forward(self, x):
        x = self.relu(self.fc1(x))
        return self.fc2(x)

def export_classifier():
    model = TextClassifier()
    model.eval()
    
    # Initialize with slightly meaningful weights
    # (In real training, these would be learned)
    with torch.no_grad():
        # Bias towards question detection for inputs with '?' patterns
        model.fc2.weight[0, :10] = 0.5  # Question class
        model.fc2.weight[1, 10:20] = 0.5  # Statement class
        model.fc2.weight[2, 20:30] = 0.5  # Command class
        model.fc2.weight[3, 30:40] = 0.5  # Greeting class
    
    tensors = {
        "classifier.fc1.weight": model.fc1.weight.data,
        "classifier.fc1.bias": model.fc1.bias.data,
        "classifier.fc2.weight": model.fc2.weight.data,
        "classifier.fc2.bias": model.fc2.bias.data,
    }
    
    save_file(tensors, "classifier_model.safetensors")
    print("Classifier exported to classifier_model.safetensors")
    print(f"  Input: {128} dimensions")
    print(f"  Output: 5 classes [question, statement, command, greeting, other]")

if __name__ == "__main__":
    export_classifier()
