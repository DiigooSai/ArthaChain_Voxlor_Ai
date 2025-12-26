use crate::traits::{MemoryProvider, Vector, MemoryArtifact};
use anyhow::{Result, Context};
use async_trait::async_trait;
use serde_json::Value;
use voxlor_svdb::Svdb;
use std::sync::Arc;

pub struct SvdbManager {
    core: Arc<Svdb>,
}

impl SvdbManager {
    pub fn new(storage_path: &str) -> Result<Self> {
        let core = Svdb::open(storage_path)?;
        Ok(Self { core: Arc::new(core) })
    }
}

#[async_trait]
impl MemoryProvider for SvdbManager {
    async fn store(&self, data: &[u8], metadata: Value) -> Result<String> {
        self.core.store(data.to_vec(), metadata)
    }

    async fn retrieve(&self, cid: &str) -> Result<Vec<u8>> {
        let entry = self.core.retrieve(cid)?
            .context("Data not found in SVDB")?;
        Ok(entry.data)
    }

    async fn store_vector(&self, vector: Vector, metadata: Value) -> Result<String> {
        let mut full_metadata = metadata;
        full_metadata.as_object_mut()
            .context("Metadata must be an object")?
            .insert("vector".to_string(), serde_json::to_value(&vector.data)?);
        
        self.core.store(vec![], full_metadata)
    }

    async fn search_vectors(&self, query: Vector, limit: usize) -> Result<Vec<MemoryArtifact>> {
        let entries = self.core.search_vectors(&query.data, limit)?;
        
        Ok(entries.into_iter().map(|e| MemoryArtifact {
            cid: e.cid,
            owner: e.metadata["owner"].as_str().unwrap_or("unknown").to_string(),
            timestamp: e.metadata["timestamp"].as_u64().unwrap_or(0),
            metadata: e.metadata,
        }).collect())
    }
}
