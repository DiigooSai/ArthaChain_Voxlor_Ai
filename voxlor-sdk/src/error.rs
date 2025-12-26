use serde::{Deserialize, Serialize};
use std::fmt;

/// SDK error types with explicit error contracts
/// 
/// # Error Contracts
/// - `ClientNotInitialized`: Call `VoxlorClient::new()` before any operations
/// - `ModelLoadFailed`: Check model path and format (SafeTensors required)
/// - `SvdbUnavailable`: Check storage path permissions
/// - `JobNotFound`: Verify job_id exists via `get_trace()`
/// - `ReplayMismatch`: Non-deterministic execution detected - audit required
/// - `InferenceFailed`: Model execution error - check input format
/// - `InvalidConfig`: Configuration validation failed
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SdkError {
    ClientNotInitialized,
    ModelLoadFailed(String),
    SvdbUnavailable(String),
    JobNotFound(String),
    ReplayMismatch { expected: u64, actual: u64 },
    InferenceFailed(String),
    InvalidConfig(String),
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SdkError::ClientNotInitialized => write!(f, "Client not initialized"),
            SdkError::ModelLoadFailed(s) => write!(f, "Model load failed: {}", s),
            SdkError::SvdbUnavailable(s) => write!(f, "SVDB unavailable: {}", s),
            SdkError::JobNotFound(s) => write!(f, "Job not found: {}", s),
            SdkError::ReplayMismatch { expected, actual } => {
                write!(f, "Replay mismatch: expected {} got {}", expected, actual)
            }
            SdkError::InferenceFailed(s) => write!(f, "Inference failed: {}", s),
            SdkError::InvalidConfig(s) => write!(f, "Invalid config: {}", s),
        }
    }
}

impl std::error::Error for SdkError {}

pub type SdkResult<T> = Result<T, SdkError>;
