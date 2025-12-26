import torch
import torch.nn as nn
from safetensors.torch import save_file

class IntentClassifier(nn.Module):
    """
    Intent/Topic classifier: maps 128-dim input to 8 classes
    Classes: [question, statement, command, greeting, request, opinion, factual, other]
    """
    def __init__(self, input_dim=128, num_classes=8):
        super().__init__()
        self.fc1 = nn.Linear(input_dim, 64)
        self.fc2 = nn.Linear(64, 32)
        self.fc3 = nn.Linear(32, num_classes)
        self.relu = nn.ReLU()
    
    def forward(self, x):
        x = self.relu(self.fc1(x))
        x = self.relu(self.fc2(x))
        return self.fc3(x)

def export_classifier():
    model = IntentClassifier()
    model.eval()
    
    # Initialize weights (in real training these would be learned)
    with torch.no_grad():
        nn.init.xavier_uniform_(model.fc1.weight)
        nn.init.xavier_uniform_(model.fc2.weight)
        nn.init.xavier_uniform_(model.fc3.weight)
    
    tensors = {
        "intent.fc1.weight": model.fc1.weight.data,
        "intent.fc1.bias": model.fc1.bias.data,
        "intent.fc2.weight": model.fc2.weight.data,
        "intent.fc2.bias": model.fc2.bias.data,
        "intent.fc3.weight": model.fc3.weight.data,
        "intent.fc3.bias": model.fc3.bias.data,
    }
    
    save_file(tensors, "intent_classifier.safetensors")
    
    classes = ["question", "statement", "command", "greeting", 
               "request", "opinion", "factual", "other"]
    print("Intent Classifier exported to intent_classifier.safetensors")
    print(f"  Input: {128} dimensions")
    print(f"  Output: {len(classes)} classes")
    print(f"  Classes: {classes}")

if __name__ == "__main__":
    export_classifier()
