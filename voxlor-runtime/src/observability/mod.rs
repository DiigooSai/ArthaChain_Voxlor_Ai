use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Structured log entry (JSON format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: u64,
    pub level: String,
    pub job_id: Option<String>,
    pub model_cid: Option<String>,
    pub tokenizer_version: Option<String>,
    pub latency_ms: Option<u64>,
    pub memory_hits: Option<usize>,
    pub proof_hash: Option<u64>,
    pub message: String,
}

impl LogEntry {
    pub fn new(level: &str, message: &str) -> Self {
        Self {
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            level: level.to_string(),
            job_id: None,
            model_cid: None,
            tokenizer_version: None,
            latency_ms: None,
            memory_hits: None,
            proof_hash: None,
            message: message.to_string(),
        }
    }
    
    pub fn with_job(mut self, job_id: &str) -> Self {
        self.job_id = Some(job_id.to_string());
        self
    }
    
    pub fn with_model(mut self, model_cid: &str) -> Self {
        self.model_cid = Some(model_cid.to_string());
        self
    }
    
    pub fn with_latency(mut self, latency_ms: u64) -> Self {
        self.latency_ms = Some(latency_ms);
        self
    }
    
    pub fn with_memory_hits(mut self, hits: usize) -> Self {
        self.memory_hits = Some(hits);
        self
    }
    
    pub fn with_proof_hash(mut self, hash: u64) -> Self {
        self.proof_hash = Some(hash);
        self
    }
    
    /// Create a security audit log entry
    pub fn security(event: &str, details: &str) -> Self {
        Self::new("SECURITY", &format!("{}: {}", event, details))
    }
    
    /// Log permission denial (security event)
    pub fn permission_denied(capability: &str, reason: &str) -> Self {
        Self::security("PERMISSION_DENIED", &format!("{} - {}", capability, reason))
    }
    
    /// Log trace tampering attempt (security event)
    pub fn tampering_detected(job_id: &str, expected: u64, actual: u64) -> Self {
        Self::security(
            "TRACE_TAMPERING",
            &format!("job={} expected={} actual={}", job_id, expected, actual)
        )
    }
    
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    
    pub fn emit(&self) {
        println!("{}", self.to_json());
    }
}


/// Metrics counters (internal, no Prometheus yet)
pub struct Metrics {
    jobs_total: AtomicU64,
    jobs_success: AtomicU64,
    jobs_failed: AtomicU64,
    retries_total: AtomicU64,
    latency_sum_ms: AtomicU64,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            jobs_total: AtomicU64::new(0),
            jobs_success: AtomicU64::new(0),
            jobs_failed: AtomicU64::new(0),
            retries_total: AtomicU64::new(0),
            latency_sum_ms: AtomicU64::new(0),
        }
    }
    
    pub fn inc_jobs_total(&self) {
        self.jobs_total.fetch_add(1, Ordering::Relaxed);
    }
    
    pub fn inc_jobs_success(&self) {
        self.jobs_success.fetch_add(1, Ordering::Relaxed);
    }
    
    pub fn inc_jobs_failed(&self) {
        self.jobs_failed.fetch_add(1, Ordering::Relaxed);
    }
    
    pub fn inc_retries(&self) {
        self.retries_total.fetch_add(1, Ordering::Relaxed);
    }
    
    pub fn add_latency(&self, latency_ms: u64) {
        self.latency_sum_ms.fetch_add(latency_ms, Ordering::Relaxed);
    }
    
    pub fn snapshot(&self) -> MetricsSnapshot {
        let total = self.jobs_total.load(Ordering::Relaxed);
        let success = self.jobs_success.load(Ordering::Relaxed);
        let latency_sum = self.latency_sum_ms.load(Ordering::Relaxed);
        
        MetricsSnapshot {
            jobs_total: total,
            jobs_success: success,
            jobs_failed: self.jobs_failed.load(Ordering::Relaxed),
            retries_total: self.retries_total.load(Ordering::Relaxed),
            avg_latency_ms: if total > 0 { latency_sum / total } else { 0 },
            success_rate: if total > 0 { (success as f64 / total as f64) * 100.0 } else { 0.0 },
        }
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    pub jobs_total: u64,
    pub jobs_success: u64,
    pub jobs_failed: u64,
    pub retries_total: u64,
    pub avg_latency_ms: u64,
    pub success_rate: f64,
}

impl MetricsSnapshot {
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// Memory pruning policy
#[derive(Debug, Clone)]
pub struct PrunePolicy {
    pub max_age_secs: u64,
    pub min_confidence: f32,
    pub max_items: usize,
}

impl Default for PrunePolicy {
    fn default() -> Self {
        Self {
            max_age_secs: 30 * 24 * 60 * 60, // 30 days
            min_confidence: 0.1,
            max_items: 10000,
        }
    }
}

impl PrunePolicy {
    pub fn older_than_days(days: u64) -> Self {
        Self {
            max_age_secs: days * 24 * 60 * 60,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_log_entry() {
        let entry = LogEntry::new("INFO", "Test message")
            .with_job("job_123")
            .with_latency(50);
        
        let json = entry.to_json();
        assert!(json.contains("job_123"));
        assert!(json.contains("50"));
    }
    
    #[test]
    fn test_metrics() {
        let metrics = Metrics::new();
        metrics.inc_jobs_total();
        metrics.inc_jobs_success();
        metrics.add_latency(100);
        
        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.jobs_total, 1);
        assert_eq!(snapshot.avg_latency_ms, 100);
    }
}
