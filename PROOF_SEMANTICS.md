# Proof of Compute Semantics

## What the Proof GUARANTEES

1. **Integrity**: The proof is a cryptographic hash of (input, output)
2. **Determinism**: Same input + output = same proof
3. **Non-repudiation**: Once generated, the proof cannot be altered
4. **Auditability**: The proof is stored in SVDB and can be verified later

## What the Proof does NOT GUARANTEE

1. **Correctness**: The proof does not verify that the output is logically correct
2. **Model fidelity**: The proof does not verify which model was used
3. **Input validity**: The proof does not validate the input format
4. **Computation path**: The proof does not capture intermediate steps
5. **Resource usage**: The proof does not measure GPU/CPU time spent

## Current Implementation

```rust
pub fn generate_proof(input: &[u8], output: &[u8]) -> Vec<u8> {
    // Hash(input || output)
    hash(input, output).to_le_bytes()
}
```

## Future Enhancements (Not Implemented)

- Zero-knowledge proofs for model inference
- Merkle tree of computation steps
- Hardware attestation (SGX/TEE)
- On-chain verification via smart contract
