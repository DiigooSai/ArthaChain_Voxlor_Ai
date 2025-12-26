use serde::{Deserialize, Serialize};
use voxlor_runtime::trace::ResourceUsage;

/// Status of a job in the Voxlor system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

/// A job represents a single inference request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Job {
    pub id: String,
    pub prompt: String,
    pub status: JobStatus,
    pub model_cid: String,
    pub tokenizer_version: String,
    pub input_hash: u64,
    pub output_hash: Option<u64>,
    pub output: Option<String>,
    pub resources: Option<ResourceUsage>,
}

impl Job {
    pub fn new(prompt: &str, model_cid: &str, tokenizer_version: &str, input_hash: u64) -> Self {
        Self {
            id: format!("job_{}", uuid::Uuid::new_v4()),
            prompt: prompt.to_string(),
            status: JobStatus::Pending,
            model_cid: model_cid.to_string(),
            tokenizer_version: tokenizer_version.to_string(),
            input_hash,
            output_hash: None,
            output: None,
            resources: None,
        }
    }
    
    pub fn is_complete(&self) -> bool {
        self.status == JobStatus::Completed
    }
}

/// Result of running a job
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JobResult {
    pub job: Job,
    pub success: bool,
    pub error: Option<String>,
}

/// Result of replaying a job for verification
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReplayResult {
    pub job_id: String,
    pub input_hash: u64,
    pub output_hash: u64,
    pub replay_hash: u64,
    pub matched: bool,
    pub resources: ResourceUsage,
}

impl ReplayResult {
    pub fn is_match(&self) -> bool {
        self.matched
    }
}
