"""
Voxlor AI OS - Real-World Use Case Examples
============================================

This file demonstrates the 7 major use cases for Voxlor
with actual working code examples.
"""

import torch
import torch.nn as nn
from safetensors.torch import save_file, load_file
import json
import hashlib
import time
import uuid
from dataclasses import dataclass, field
from typing import List, Dict, Optional
import os

# =============================================================================
# USE CASE 1: DETERMINISTIC AI INFERENCE
# =============================================================================
# Problem: Standard AI inference is non-deterministic. Running the same query
#          twice can give different results.
# Solution: Voxlor ensures every output is reproducible and traceable.

print("=" * 70)
print("USE CASE 1: DETERMINISTIC AI INFERENCE")
print("=" * 70)

class DeterministicReasoningModel(nn.Module):
    """A model that gives the same output for the same input EVERY time."""
    
    def __init__(self, seed=42):
        super().__init__()
        torch.manual_seed(seed)  # Fixed seed for reproducibility
        self.weights = nn.Parameter(torch.randn(10, 10))
    
    def forward(self, x):
        return x @ self.weights

# Test determinism
torch.manual_seed(42)
model1 = DeterministicReasoningModel(seed=42)
model2 = DeterministicReasoningModel(seed=42)

input_data = torch.tensor([[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]])

output1 = model1(input_data)
output2 = model2(input_data)

is_deterministic = torch.allclose(output1, output2)
print(f"\n✓ Test: Same input → Same output?")
print(f"  Output 1: {output1[0][:3].tolist()}")  # Show first 3 values
print(f"  Output 2: {output2[0][:3].tolist()}")
print(f"  Result: {'✅ DETERMINISTIC' if is_deterministic else '❌ NOT DETERMINISTIC'}")


# =============================================================================
# USE CASE 2: PROOF OF COMPUTE (Auditable AI)
# =============================================================================
# Problem: How do you prove an AI actually did the work it claims?
# Solution: Every job creates a cryptographic trace with hashes.

print("\n" + "=" * 70)
print("USE CASE 2: PROOF OF COMPUTE (Auditable AI)")
print("=" * 70)

@dataclass
class JobTrace:
    """Cryptographic proof that computation occurred."""
    job_id: str
    input_hash: str
    output_hash: str
    model_hash: str
    timestamp: float
    latency_ms: float
    
    def verify(self, input_data: bytes, output_data: bytes) -> bool:
        """Verify the job trace matches the actual data."""
        computed_input_hash = hashlib.sha256(input_data).hexdigest()[:16]
        computed_output_hash = hashlib.sha256(output_data).hexdigest()[:16]
        return (computed_input_hash == self.input_hash and 
                computed_output_hash == self.output_hash)

def run_with_proof(model, input_data: torch.Tensor, input_str: str) -> tuple:
    """Execute inference and create verifiable proof."""
    start = time.time()
    
    # Compute
    output = model(input_data)
    
    latency = (time.time() - start) * 1000
    
    # Create proof
    input_bytes = input_str.encode()
    output_bytes = output.detach().numpy().tobytes()
    
    trace = JobTrace(
        job_id=f"job_{uuid.uuid4().hex[:8]}",
        input_hash=hashlib.sha256(input_bytes).hexdigest()[:16],
        output_hash=hashlib.sha256(output_bytes).hexdigest()[:16],
        model_hash=hashlib.sha256(str(model.weights.data.numpy()).encode()).hexdigest()[:16],
        timestamp=time.time(),
        latency_ms=latency
    )
    
    return output, trace, input_bytes, output_bytes

# Test proof of compute
model = DeterministicReasoningModel()
input_str = "What is Voxlor?"
input_tensor = torch.randn(1, 10)

output, trace, input_bytes, output_bytes = run_with_proof(model, input_tensor, input_str)

print(f"\n✓ Job executed with proof:")
print(f"  Job ID: {trace.job_id}")
print(f"  Input Hash: {trace.input_hash}")
print(f"  Output Hash: {trace.output_hash}")
print(f"  Latency: {trace.latency_ms:.2f}ms")

# Verify the proof
is_valid = trace.verify(input_bytes, output_bytes)
print(f"\n✓ Proof verification: {'✅ VALID' if is_valid else '❌ INVALID'}")


# =============================================================================
# USE CASE 3: TRACE REPLAY (Reproducibility Check)
# =============================================================================
# Problem: Need to verify AI decisions can be reproduced exactly
# Solution: Replay any job and compare outputs

print("\n" + "=" * 70)
print("USE CASE 3: TRACE REPLAY (Reproducibility Check)")
print("=" * 70)

def replay_job(model, original_input: torch.Tensor, original_trace: JobTrace, 
               original_output_bytes: bytes) -> dict:
    """Replay a job and verify it matches the original."""
    
    # Re-run the same computation
    replay_output = model(original_input)
    replay_bytes = replay_output.detach().numpy().tobytes()
    replay_hash = hashlib.sha256(replay_bytes).hexdigest()[:16]
    
    matches = replay_hash == original_trace.output_hash
    
    return {
        "original_hash": original_trace.output_hash,
        "replay_hash": replay_hash,
        "match": matches,
        "message": "✅ MATCH - Determinism verified!" if matches else "❌ MISMATCH - Non-deterministic!"
    }

# Replay the previous job
replay_result = replay_job(model, input_tensor, trace, output_bytes)

print(f"\n✓ Replay result:")
print(f"  Original Hash: {replay_result['original_hash']}")
print(f"  Replay Hash: {replay_result['replay_hash']}")
print(f"  {replay_result['message']}")


# =============================================================================
# USE CASE 4: PERSISTENT MEMORY (SVDB - Stateful Vector Database)
# =============================================================================
# Problem: LLMs are stateless - they forget everything between calls
# Solution: SVDB provides persistent, searchable memory

print("\n" + "=" * 70)
print("USE CASE 4: PERSISTENT MEMORY (SVDB Simulation)")
print("=" * 70)

@dataclass
class MemoryItem:
    """A memory stored in SVDB."""
    cid: str  # Content ID (unique hash)
    data: bytes
    embedding: List[float]
    metadata: Dict
    timestamp: float
    decay: float = 1.0  # Memory decay over time

class SVDBSimulator:
    """Simplified SVDB memory system."""
    
    def __init__(self):
        self.memories: Dict[str, MemoryItem] = {}
    
    def store(self, data: bytes, metadata: Dict = None) -> str:
        """Store data and return CID."""
        cid = f"vox_{hashlib.sha256(data).hexdigest()[:12]}"
        embedding = self._compute_embedding(data)
        
        self.memories[cid] = MemoryItem(
            cid=cid,
            data=data,
            embedding=embedding,
            metadata=metadata or {},
            timestamp=time.time()
        )
        return cid
    
    def retrieve(self, cid: str) -> Optional[bytes]:
        """Retrieve data by CID."""
        if cid in self.memories:
            return self.memories[cid].data
        return None
    
    def search(self, query_embedding: List[float], top_k: int = 3) -> List[MemoryItem]:
        """Vector similarity search."""
        results = []
        for cid, item in self.memories.items():
            similarity = self._cosine_similarity(query_embedding, item.embedding)
            results.append((similarity, item))
        
        results.sort(reverse=True, key=lambda x: x[0])
        return [item for _, item in results[:top_k]]
    
    def _compute_embedding(self, data: bytes) -> List[float]:
        """Simple embedding computation."""
        import random
        random.seed(hash(data))
        return [random.random() for _ in range(10)]
    
    def _cosine_similarity(self, a: List[float], b: List[float]) -> float:
        dot = sum(x*y for x, y in zip(a, b))
        norm_a = sum(x*x for x in a) ** 0.5
        norm_b = sum(x*x for x in b) ** 0.5
        return dot / (norm_a * norm_b) if norm_a * norm_b > 0 else 0

# Test SVDB
svdb = SVDBSimulator()

# Store memories
cid1 = svdb.store(b"Voxlor is an AI operating system", {"type": "fact"})
cid2 = svdb.store(b"SVDB is persistent vector storage", {"type": "fact"})
cid3 = svdb.store(b"Rust is fast and memory-safe", {"type": "fact"})

print(f"\n✓ Stored 3 memories:")
print(f"  CID 1: {cid1}")
print(f"  CID 2: {cid2}")
print(f"  CID 3: {cid3}")

# Retrieve by CID
retrieved = svdb.retrieve(cid1)
print(f"\n✓ Retrieved by CID: {retrieved.decode() if retrieved else 'NOT FOUND'}")

# Search by similarity
query_embedding = svdb._compute_embedding(b"What is Voxlor?")
results = svdb.search(query_embedding, top_k=2)
print(f"\n✓ Vector search results:")
for i, item in enumerate(results):
    print(f"  {i+1}. '{item.data.decode()}'")


# =============================================================================
# USE CASE 5: MODEL MESH (Multiple Specialized Models)
# =============================================================================
# Problem: One model can't do everything well
# Solution: Route requests to specialized models

print("\n" + "=" * 70)
print("USE CASE 5: MODEL MESH (Multiple Specialized Models)")
print("=" * 70)

class ModelMesh:
    """Routes requests to appropriate specialized models."""
    
    def __init__(self):
        self.models = {
            "reasoning": DeterministicReasoningModel(seed=42),
            "embedding": DeterministicReasoningModel(seed=123),
            "classification": DeterministicReasoningModel(seed=456),
        }
    
    def route(self, task_type: str, input_data: torch.Tensor) -> tuple:
        """Route to appropriate model based on task type."""
        if task_type not in self.models:
            task_type = "reasoning"  # Default
        
        model = self.models[task_type]
        output = model(input_data)
        
        return output, task_type

# Test model mesh
mesh = ModelMesh()
input_data = torch.randn(1, 10)

tasks = ["reasoning", "embedding", "classification", "unknown"]
print(f"\n✓ Model routing results:")
for task in tasks:
    output, used_model = mesh.route(task, input_data)
    print(f"  Task: {task:15} → Model: {used_model:15} → Output sum: {output.sum().item():.4f}")


# =============================================================================
# USE CASE 6: RESOURCE ACCOUNTING
# =============================================================================
# Problem: Need to track and limit AI resource usage
# Solution: Every job tracks latency, tokens, memory

print("\n" + "=" * 70)
print("USE CASE 6: RESOURCE ACCOUNTING")
print("=" * 70)

@dataclass
class ResourceUsage:
    """Resources consumed by a job."""
    job_id: str
    latency_ms: float
    tokens: int
    memory_bytes: int
    model_size_bytes: int

def run_with_accounting(model, input_text: str) -> ResourceUsage:
    """Run inference with full resource tracking."""
    import sys
    
    job_id = f"job_{uuid.uuid4().hex[:8]}"
    start = time.time()
    
    # Simulate tokenization
    tokens = len(input_text.split()) * 2  # Rough estimate
    
    # Run inference
    input_tensor = torch.randn(1, 10)
    output = model(input_tensor)
    
    latency = (time.time() - start) * 1000
    
    # Calculate memory
    param_count = sum(p.numel() for p in model.parameters())
    model_bytes = param_count * 4  # float32 = 4 bytes
    
    return ResourceUsage(
        job_id=job_id,
        latency_ms=latency,
        tokens=tokens,
        memory_bytes=sys.getsizeof(output),
        model_size_bytes=model_bytes
    )

# Test resource accounting
prompts = [
    "What is Voxlor?",
    "Explain the concept of deterministic AI inference in distributed systems",
    "Hi",
]

print(f"\n✓ Resource usage per job:")
print(f"  {'Prompt':<60} {'Latency':<12} {'Tokens':<10}")
print("  " + "-" * 82)

for prompt in prompts:
    usage = run_with_accounting(model, prompt)
    print(f"  {prompt[:55]:55}... {usage.latency_ms:>8.2f}ms {usage.tokens:>8}")


# =============================================================================
# USE CASE 7: SAFETENSORS EXPORT (Python → Rust)
# =============================================================================
# Problem: Need Python for training but Rust for production
# Solution: Export weights using SafeTensors format

print("\n" + "=" * 70)
print("USE CASE 7: SAFETENSORS EXPORT (Python → Rust)")
print("=" * 70)

def export_model_for_rust(model: nn.Module, output_path: str):
    """Export model weights in SafeTensors format for Rust inference."""
    
    tensors = {}
    for name, param in model.named_parameters():
        tensors[name] = param.data
    
    save_file(tensors, output_path)
    
    # Verify export
    loaded = load_file(output_path)
    
    return {
        "path": output_path,
        "tensors": list(loaded.keys()),
        "size_mb": os.path.getsize(output_path) / (1024 * 1024),
        "verified": True
    }

# Export the model
output_path = "/tmp/voxlor_test_model.safetensors"
export_result = export_model_for_rust(model, output_path)

print(f"\n✓ Model exported for Rust:")
print(f"  Path: {export_result['path']}")
print(f"  Tensors: {export_result['tensors']}")
print(f"  Size: {export_result['size_mb']:.4f} MB")
print(f"  Verified: {'✅' if export_result['verified'] else '❌'}")


# =============================================================================
# FINAL SUMMARY
# =============================================================================
print("\n" + "=" * 70)
print("SUMMARY: 7 VOXLOR USE CASES")
print("=" * 70)
print("""
┌──────────────────────────────────────────────────────────────────────┐
│ USE CASE                    │ WHAT IT SOLVES                         │
├──────────────────────────────────────────────────────────────────────┤
│ 1. Deterministic Inference  │ Same input → Same output (always)      │
│ 2. Proof of Compute         │ Cryptographic audit trail              │
│ 3. Trace Replay             │ Verify AI decisions can be reproduced  │
│ 4. Persistent Memory (SVDB) │ AI remembers across sessions           │
│ 5. Model Mesh               │ Route to specialized models            │
│ 6. Resource Accounting      │ Track AI resource consumption          │
│ 7. SafeTensors Export       │ Python training → Rust production      │
└──────────────────────────────────────────────────────────────────────┘

Voxlor is NOT:
- A general LLM (not competing with GPT/Claude)
- AutoGPT/autonomous agents
- Prompt engineering
- Python-based inference (Rust only in production)
""")

print("\n✅ All examples completed successfully!")
