//! Core traits for Voxlor AI OS
//! 
//! ⚠️ STABLE API — DO NOT MODIFY WITHOUT VERSION BUMP
//! These traits define the foundational contracts of the system.
//! Any breaking changes require updating VERSION file.

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vector {
    pub data: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryArtifact {
    pub cid: String,
    pub owner: String,
    pub timestamp: u64,
    pub metadata: serde_json::Value,
}

// ⚠️ STABLE API — DO NOT MODIFY WITHOUT VERSION BUMP
/// SVDB is the mandatory on-chain memory layer.
/// All memory operations MUST go through this interface.
#[async_trait]
pub trait MemoryProvider: Send + Sync {
    async fn store(&self, data: &[u8], metadata: serde_json::Value) -> Result<String>;
    async fn retrieve(&self, cid: &str) -> Result<Vec<u8>>;
    async fn store_vector(&self, vector: Vector, metadata: serde_json::Value) -> Result<String>;
    async fn search_vectors(&self, query: Vector, limit: usize) -> Result<Vec<MemoryArtifact>>;
}

// ⚠️ STABLE API — DO NOT MODIFY WITHOUT VERSION BUMP
/// Models are stateless tools. No business logic inside.
/// Rust owns orchestration, models are pure mathematical functions.
pub trait InferenceModel: Send + Sync {
    fn infer(&self, input: serde_json::Value) -> Result<serde_json::Value>;
}

// ⚠️ STABLE API — DO NOT MODIFY WITHOUT VERSION BUMP
/// The Reasoning Core (Cognitive Core) uses models to think.
/// All planning, routing, and memory logic lives here.
#[async_trait]
pub trait CognitiveCore: Send + Sync {
    async fn think(&self, user_input: String) -> Result<String>;
}
