use serde::{Deserialize, Serialize};

/// A memory item retrieved from SVDB
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MemoryItem {
    pub cid: String,
    pub content: String,
    pub similarity: f32,
    pub confidence: f32,
    pub freshness: f32,
    pub score: f32,
    pub timestamp: u64,
}

/// Query parameters for memory search
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct MemoryQuery {
    pub job_id: Option<String>,
    pub limit: usize,
    pub min_score: f32,
}

impl MemoryQuery {
    pub fn new() -> Self {
        Self {
            job_id: None,
            limit: 10,
            min_score: 0.0,
        }
    }
    
    pub fn for_job(job_id: &str) -> Self {
        Self {
            job_id: Some(job_id.to_string()),
            limit: 10,
            min_score: 0.0,
        }
    }
    
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }
    
    pub fn with_min_score(mut self, min_score: f32) -> Self {
        self.min_score = min_score;
        self
    }
}

/// Result of a memory list operation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MemoryListResult {
    pub items: Vec<MemoryItem>,
    pub total: usize,
    pub query: String,
}
