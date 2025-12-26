use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Error types for the Voxlor system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VoxlorError {
    ModelLoadFailed { path: String, reason: String },
    SvdbUnavailable { reason: String },
    CorruptedCid { cid: String, reason: String },
    InferenceFailed { model: String, reason: String },
    JobFailed { job_id: String, reason: String },
    TokenizationFailed { reason: String },
    AgentStepFailed { step: usize, reason: String },
}

/// Error trace for auditing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorTrace {
    pub error: VoxlorError,
    pub timestamp: u64,
    pub context: String,
    pub recoverable: bool,
    pub retry_count: usize,
}

impl ErrorTrace {
    pub fn new(error: VoxlorError, context: &str, recoverable: bool) -> Self {
        Self {
            error,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            context: context.to_string(),
            recoverable,
            retry_count: 0,
        }
    }
    
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// Retry policy for recoverable errors
#[derive(Debug, Clone)]
pub struct RetryPolicy {
    pub max_retries: usize,
    pub backoff_ms: u64,
    pub exponential: bool,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            backoff_ms: 100,
            exponential: true,
        }
    }
}

impl RetryPolicy {
    /// Calculate delay for a given retry attempt
    pub fn delay_ms(&self, attempt: usize) -> u64 {
        if self.exponential {
            self.backoff_ms * 2u64.pow(attempt as u32)
        } else {
            self.backoff_ms
        }
    }
    
    /// Execute with retry
    pub async fn execute<T, F, Fut>(&self, mut operation: F) -> Result<T>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let mut last_error = None;
        
        for attempt in 0..=self.max_retries {
            match operation().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    log::warn!("Attempt {} failed: {}", attempt + 1, e);
                    last_error = Some(e);
                    
                    if attempt < self.max_retries {
                        let delay = self.delay_ms(attempt);
                        tokio::time::sleep(tokio::time::Duration::from_millis(delay)).await;
                    }
                }
            }
        }
        
        Err(last_error.unwrap())
    }
}

/// Result handler with automatic logging
pub struct ResultHandler;

impl ResultHandler {
    /// Handle a model load failure
    pub fn handle_model_load_failure(path: &str, error: &anyhow::Error) -> ErrorTrace {
        let trace = ErrorTrace::new(
            VoxlorError::ModelLoadFailed {
                path: path.to_string(),
                reason: error.to_string(),
            },
            "Model loading during initialization",
            true,
        );
        
        log::error!("MODEL_LOAD_FAILED: {} - {}", path, error);
        trace
    }
    
    /// Handle SVDB unavailable
    pub fn handle_svdb_unavailable(error: &anyhow::Error) -> ErrorTrace {
        let trace = ErrorTrace::new(
            VoxlorError::SvdbUnavailable {
                reason: error.to_string(),
            },
            "SVDB connection or operation",
            true,
        );
        
        log::error!("SVDB_UNAVAILABLE: {}", error);
        trace
    }
    
    /// Handle corrupted CID
    pub fn handle_corrupted_cid(cid: &str, error: &anyhow::Error) -> ErrorTrace {
        let trace = ErrorTrace::new(
            VoxlorError::CorruptedCid {
                cid: cid.to_string(),
                reason: error.to_string(),
            },
            "CID retrieval or validation",
            false, // Not recoverable
        );
        
        log::error!("CORRUPTED_CID: {} - {}", cid, error);
        trace
    }
    
    /// Handle inference failure
    pub fn handle_inference_failure(model: &str, error: &anyhow::Error) -> ErrorTrace {
        let trace = ErrorTrace::new(
            VoxlorError::InferenceFailed {
                model: model.to_string(),
                reason: error.to_string(),
            },
            "Model inference execution",
            true,
        );
        
        log::error!("INFERENCE_FAILED: {} - {}", model, error);
        trace
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_error_trace_creation() {
        let trace = ErrorTrace::new(
            VoxlorError::ModelLoadFailed {
                path: "test.pt".to_string(),
                reason: "file not found".to_string(),
            },
            "test context",
            true,
        );
        
        assert!(trace.recoverable);
        assert!(!trace.to_json().is_empty());
    }
    
    #[test]
    fn test_retry_policy_delay() {
        let policy = RetryPolicy::default();
        
        assert_eq!(policy.delay_ms(0), 100);
        assert_eq!(policy.delay_ms(1), 200);
        assert_eq!(policy.delay_ms(2), 400);
    }
    
    #[tokio::test]
    async fn test_retry_succeeds() {
        let policy = RetryPolicy { max_retries: 2, backoff_ms: 1, exponential: false };
        let mut attempts = 0;
        
        let result: Result<i32> = policy.execute(|| {
            attempts += 1;
            async move {
                if attempts < 2 {
                    Err(anyhow::anyhow!("fail"))
                } else {
                    Ok(42)
                }
            }
        }).await;
        
        assert!(result.is_ok());
    }
}
