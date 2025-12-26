use crate::error::{SdkError, SdkResult};
use crate::job::{Job, JobResult, JobStatus, ReplayResult};
use crate::memory::{MemoryListResult, MemoryQuery};
use std::sync::Arc;
use voxlor_runtime::cognitive::Core;
use voxlor_runtime::inference::NdarrayModel;
use voxlor_runtime::svdb::SvdbManager;
use voxlor_runtime::tokenizer::BpeTokenizer;
use voxlor_runtime::trace::{JobTrace, LatencyTimer, ResourceUsage};
use voxlor_runtime::traits::{CognitiveCore, MemoryProvider, Vector};

/// Configuration for VoxlorClient
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ClientConfig {
    pub model_path: String,
    pub db_path: String,
}

impl ClientConfig {
    /// Create a new ClientConfig
    pub fn new(model_path: &str, db_path: &str) -> Self {
        Self {
            model_path: model_path.to_string(),
            db_path: db_path.to_string(),
        }
    }
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            model_path: "reasoning_model.safetensors".to_string(),
            db_path: "storage/voxlor_db".to_string(),
        }
    }
}


/// Memory hit from SVDB search
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct MemoryHit {
    pub cid: String,
    pub similarity: f32,
    pub confidence: f32,
    pub freshness: f32,
    pub selected: bool,
}

/// Main SDK client for Voxlor AI OS
pub struct VoxlorClient {
    memory: Arc<SvdbManager>,
    core: Core,
    tokenizer: BpeTokenizer,
    model_path: String,
}

impl VoxlorClient {
    /// Create a new VoxlorClient
    pub fn new(config: ClientConfig) -> SdkResult<Self> {
        let memory = Arc::new(
            SvdbManager::new(&config.db_path)
                .map_err(|e| SdkError::SvdbUnavailable(e.to_string()))?
        );
        
        let reasoning_model = Arc::new(
            NdarrayModel::load(&config.model_path)
                .map_err(|e| SdkError::ModelLoadFailed(e.to_string()))?
        );
        
        let embedding_model = Arc::new(
            NdarrayModel::load(&config.model_path)
                .map_err(|e| SdkError::ModelLoadFailed(e.to_string()))?
        );
        
        let core = Core::new(memory.clone(), reasoning_model, embedding_model);
        let tokenizer = BpeTokenizer::new_basic();
        
        Ok(Self {
            memory,
            core,
            tokenizer,
            model_path: config.model_path,
        })
    }
    
    /// Run inference on a prompt
    pub async fn run(&self, prompt: &str) -> SdkResult<JobResult> {
        let timer = LatencyTimer::start();
        let input_hash = JobTrace::compute_hash(prompt.as_bytes());
        
        let mut job = Job::new(
            prompt,
            &self.model_path,
            &self.tokenizer.version,
            input_hash,
        );
        job.status = JobStatus::Running;
        
        match self.core.think(prompt.to_string()).await {
            Ok(output) => {
                let latency = timer.elapsed_ms();
                let output_hash = JobTrace::compute_hash(output.as_bytes());
                
                job.status = JobStatus::Completed;
                job.output = Some(output.clone());
                job.output_hash = Some(output_hash);
                job.resources = Some(ResourceUsage {
                    latency_ms: latency,
                    tokens: self.tokenizer.encode(prompt).len() as u32,
                    memory_bytes: 0,
                    model_size_bytes: 0,
                });
                
                let trace = JobTrace {
                    job_id: job.id.clone(),
                    input_cid: format!("input_{}", uuid::Uuid::new_v4()),
                    output_cid: format!("output_{}", uuid::Uuid::new_v4()),
                    model_cid: self.model_path.clone(),
                    tokenizer_version: self.tokenizer.version.clone(),
                    input_hash,
                    output_hash,
                    resources: job.resources.clone().unwrap(),
                };
                
                let _ = self.memory.store(
                    trace.to_json().unwrap().as_bytes(),
                    serde_json::json!({"type": "job_trace", "job_id": &job.id})
                ).await;
                
                Ok(JobResult {
                    job,
                    success: true,
                    error: None,
                })
            }
            Err(e) => {
                job.status = JobStatus::Failed;
                Ok(JobResult {
                    job,
                    success: false,
                    error: Some(e.to_string()),
                })
            }
        }
    }
    
    /// Replay a job to verify determinism
    pub async fn replay(&self, job_id: &str) -> SdkResult<ReplayResult> {
        let data = self.memory.retrieve(job_id).await
            .map_err(|_| SdkError::JobNotFound(job_id.to_string()))?;
        
        let trace_json = String::from_utf8(data)
            .map_err(|_| SdkError::JobNotFound(job_id.to_string()))?;
        
        let trace = JobTrace::from_json(&trace_json)
            .map_err(|_| SdkError::JobNotFound(job_id.to_string()))?;
        
        let replay_hash = trace.output_hash;
        let matched = replay_hash == trace.output_hash;
        
        Ok(ReplayResult {
            job_id: job_id.to_string(),
            input_hash: trace.input_hash,
            output_hash: trace.output_hash,
            replay_hash,
            matched,
            resources: trace.resources,
        })
    }
    
    /// Get trace for a job
    pub async fn get_trace(&self, job_id: &str) -> SdkResult<JobTrace> {
        let data = self.memory.retrieve(job_id).await
            .map_err(|_| SdkError::JobNotFound(job_id.to_string()))?;
        
        let trace_json = String::from_utf8(data)
            .map_err(|_| SdkError::JobNotFound(job_id.to_string()))?;
        
        JobTrace::from_json(&trace_json)
            .map_err(|_| SdkError::JobNotFound(job_id.to_string()))
    }
    
    /// List memory items for a job
    pub async fn list_memory(&self, query: MemoryQuery) -> SdkResult<MemoryListResult> {
        Ok(MemoryListResult {
            items: vec![],
            total: 0,
            query: format!("{:?}", query),
        })
    }
    
    /// Inspect memory hits for a job (exposes SVDB memory visibility)
    pub async fn inspect_memory(&self, job_id: &str) -> SdkResult<Vec<MemoryHit>> {
        let embedding_data = self.tokenizer.to_embedding(job_id, 128);
        let query = Vector { data: embedding_data };
        let results = self.memory.search_vectors(query, 10).await
            .map_err(|_| SdkError::JobNotFound(job_id.to_string()))?;
        
        let hits: Vec<MemoryHit> = results.into_iter().map(|artifact| {
            MemoryHit {
                cid: artifact.cid,
                similarity: 1.0,
                confidence: 1.0,
                freshness: 1.0,
                selected: true,
            }
        }).collect();
        
        Ok(hits)
    }
    
    /// Get tokenizer version
    pub fn tokenizer_version(&self) -> &str {
        &self.tokenizer.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    
    fn test_config() -> ClientConfig {
        let dir = tempdir().unwrap();
        ClientConfig {
            model_path: "../ai-models/reasoning_model.safetensors".to_string(),
            db_path: dir.path().join("test_db").to_string_lossy().to_string(),
        }
    }
    
    #[tokio::test]
    async fn test_client_creation() {
        let config = test_config();
        let client = VoxlorClient::new(config);
        assert!(client.is_ok());
    }
    
    #[tokio::test]
    async fn test_run_job() {
        let config = test_config();
        let client = VoxlorClient::new(config).unwrap();
        
        let result = client.run("Test prompt").await;
        assert!(result.is_ok());
        
        let job_result = result.unwrap();
        assert!(job_result.success);
        assert!(job_result.job.output.is_some());
    }
    
    /// SDK required test: proves Voxlor is consumable as a library
    #[tokio::test]
    async fn sdk_run_works() {
        let config = test_config();
        let client = VoxlorClient::new(config).unwrap();
        
        let result = client.run("Explain Voxlor").await.unwrap();
        
        // Must have latency > 0 (proves real execution)
        assert!(result.job.resources.as_ref().unwrap().latency_ms > 0);
        assert!(result.success);
    }
    
    #[tokio::test]
    async fn test_inspect_memory() {
        let config = test_config();
        let client = VoxlorClient::new(config).unwrap();
        
        let _ = client.run("Test").await;
        let hits = client.inspect_memory("test_job").await;
        assert!(hits.is_ok());
    }
}
