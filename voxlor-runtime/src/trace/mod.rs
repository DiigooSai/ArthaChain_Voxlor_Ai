pub mod diff;

use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use std::time::Instant;

pub use diff::TraceDiff;

/// Resource usage for a single job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsage {
    pub latency_ms: u64,
    pub tokens: u32,
    pub memory_bytes: u64,
    pub model_size_bytes: u64,
}

impl ResourceUsage {
    pub fn new() -> Self {
        Self {
            latency_ms: 0,
            tokens: 0,
            memory_bytes: 0,
            model_size_bytes: 0,
        }
    }
    
    pub fn to_metadata(&self) -> serde_json::Value {
        serde_json::json!({
            "resource_usage": {
                "latency_ms": self.latency_ms,
                "tokens": self.tokens,
                "memory_bytes": self.memory_bytes,
                "model_size_bytes": self.model_size_bytes
            }
        })
    }
}

impl Default for ResourceUsage {
    fn default() -> Self {
        Self::new()
    }
}

/// Timer for measuring latency
pub struct LatencyTimer {
    start: Instant,
}

impl LatencyTimer {
    pub fn start() -> Self {
        Self { start: Instant::now() }
    }
    
    pub fn elapsed_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
}

/// Job trace for replay verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobTrace {
    pub job_id: String,
    pub input_cid: String,
    pub output_cid: String,
    pub model_cid: String,
    pub tokenizer_version: String,
    pub input_hash: u64,
    pub output_hash: u64,
    pub resources: ResourceUsage,
}

impl JobTrace {
    pub fn compute_hash(data: &[u8]) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        let mut hasher = DefaultHasher::new();
        data.hash(&mut hasher);
        hasher.finish()
    }
    
    /// Compute integrity hash of the entire trace (for tampering detection)
    pub fn compute_integrity_hash(&self) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        let mut hasher = DefaultHasher::new();
        self.job_id.hash(&mut hasher);
        self.input_hash.hash(&mut hasher);
        self.output_hash.hash(&mut hasher);
        self.model_cid.hash(&mut hasher);
        self.tokenizer_version.hash(&mut hasher);
        hasher.finish()
    }
    
    /// Verify trace has not been tampered with
    pub fn verify_integrity(&self, expected_hash: u64) -> bool {
        self.compute_integrity_hash() == expected_hash
    }
    
    /// Verify replay matches original
    pub fn verify_replay(&self, replay_output: &[u8]) -> Result<bool> {
        let replay_hash = Self::compute_hash(replay_output);
        Ok(replay_hash == self.output_hash)
    }
    
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string(self).context("Failed to serialize job trace")
    }
    
    pub fn to_json_pretty(&self) -> Result<String> {
        serde_json::to_string_pretty(self).context("Failed to serialize job trace")

    }
    
    pub fn from_json(json: &str) -> Result<Self> {
        serde_json::from_str(json).context("Failed to deserialize job trace")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_resource_usage() {
        let mut usage = ResourceUsage::new();
        usage.latency_ms = 100;
        usage.tokens = 50;
        
        let meta = usage.to_metadata();
        assert!(meta["resource_usage"]["latency_ms"].as_u64().is_some());
    }
    
    #[test]
    fn test_job_trace_hash() {
        let hash1 = JobTrace::compute_hash(b"hello");
        let hash2 = JobTrace::compute_hash(b"hello");
        let hash3 = JobTrace::compute_hash(b"world");
        
        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }
    
    #[test]
    fn test_latency_timer() {
        let timer = LatencyTimer::start();
        std::thread::sleep(std::time::Duration::from_millis(10));
        assert!(timer.elapsed_ms() >= 10);
    }
}
