//! Voxlor Runtime Configuration
//! 
//! All behavior is explicit and auditable via voxlor.toml

use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Root configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VoxlorConfig {
    pub runtime: RuntimeConfig,
    pub memory: MemoryConfig,
    pub observability: ObservabilityConfig,
    pub permissions: PermissionsConfig,
    pub models: ModelsConfig,
    pub tokenizer: TokenizerConfig,
}

/// Runtime settings
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RuntimeConfig {
    pub max_concurrent_jobs: usize,
    pub job_timeout_ms: u64,
    pub worker_threads: usize,
}

/// Memory settings
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MemoryConfig {
    pub max_items: usize,
    pub prune_policy: String,
    pub decay_factor: f32,
    pub min_confidence: f32,
}

/// Observability settings
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ObservabilityConfig {
    pub log_level: String,
    pub metrics_enabled: bool,
    pub trace_enabled: bool,
}

/// Capability permissions
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PermissionsConfig {
    pub allow_reasoning: bool,
    pub allow_summarization: bool,
    pub allow_classification: bool,
    pub allow_intent: bool,
    pub allow_embedding: bool,
}

/// Model configuration settings
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ModelsConfig {
    pub config_path: String,
    pub validate_on_startup: bool,
}

/// Tokenizer settings
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TokenizerConfig {
    pub version: String,
    pub validate_on_startup: bool,
}

impl VoxlorConfig {
    /// Load configuration from file
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = std::fs::read_to_string(&path)
            .context("Failed to read voxlor.toml")?;
        
        toml::from_str(&content)
            .context("Failed to parse voxlor.toml")
    }
    
    /// Load from default path
    pub fn load_default() -> Result<Self> {
        Self::load("voxlor.toml")
    }
    
    /// Validate configuration - strict security checks
    pub fn validate(&self) -> Result<ValidationReport> {
        let mut report = ValidationReport::new();
        
        // Runtime validation (strict)
        if self.runtime.max_concurrent_jobs == 0 {
            report.add_error("runtime.max_concurrent_jobs must be > 0");
        }
        if self.runtime.max_concurrent_jobs > 128 {
            report.add_warning("runtime.max_concurrent_jobs > 128 may cause resource exhaustion");
        }
        if self.runtime.job_timeout_ms == 0 {
            report.add_error("runtime.job_timeout_ms must be > 0");
        }
        if self.runtime.job_timeout_ms > 60000 {
            report.add_warning("runtime.job_timeout_ms > 60s may indicate misconfiguration");
        }
        if self.runtime.worker_threads == 0 {
            report.add_error("runtime.worker_threads must be > 0");
        }
        
        // Memory validation (strict bounds)
        if self.memory.decay_factor <= 0.0 || self.memory.decay_factor > 1.0 {
            report.add_error("memory.decay_factor must be in (0, 1]");
        }
        if self.memory.min_confidence < 0.0 || self.memory.min_confidence > 1.0 {
            report.add_error("memory.min_confidence must be in [0, 1]");
        }
        if self.memory.max_items == 0 {
            report.add_error("memory.max_items must be > 0");
        }
        
        // Log level validation
        let valid_levels = ["trace", "debug", "info", "warn", "error"];
        if !valid_levels.contains(&self.observability.log_level.to_lowercase().as_str()) {
            report.add_error(&format!(
                "observability.log_level must be one of: {:?}", valid_levels
            ));
        }
        
        // Permissions info
        report.add_info(&format!(
            "Permissions: reasoning={}, summarization={}, classification={}, intent={}, embedding={}",
            self.permissions.allow_reasoning,
            self.permissions.allow_summarization,
            self.permissions.allow_classification,
            self.permissions.allow_intent,
            self.permissions.allow_embedding,
        ));
        
        Ok(report)
    }

}

impl Default for VoxlorConfig {
    fn default() -> Self {
        Self {
            runtime: RuntimeConfig {
                max_concurrent_jobs: 8,
                job_timeout_ms: 5000,
                worker_threads: 4,
            },
            memory: MemoryConfig {
                max_items: 1_000_000,
                prune_policy: "confidence_decay".to_string(),
                decay_factor: 0.95,
                min_confidence: 0.1,
            },
            observability: ObservabilityConfig {
                log_level: "info".to_string(),
                metrics_enabled: true,
                trace_enabled: true,
            },
            permissions: PermissionsConfig {
                allow_reasoning: true,
                allow_summarization: true,
                allow_classification: true,
                allow_intent: false,
                allow_embedding: true,
            },
            models: ModelsConfig {
                config_path: "models.toml".to_string(),
                validate_on_startup: true,
            },
            tokenizer: TokenizerConfig {
                version: "bpe_v1".to_string(),
                validate_on_startup: true,
            },
        }
    }
}

/// Validation report
#[derive(Debug, Clone)]
pub struct ValidationReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub info: Vec<String>,
}

impl ValidationReport {
    pub fn new() -> Self {
        Self {
            errors: vec![],
            warnings: vec![],
            info: vec![],
        }
    }
    
    pub fn add_error(&mut self, msg: &str) {
        self.errors.push(msg.to_string());
    }
    
    pub fn add_warning(&mut self, msg: &str) {
        self.warnings.push(msg.to_string());
    }
    
    pub fn add_info(&mut self, msg: &str) {
        self.info.push(msg.to_string());
    }
    
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
    
    pub fn display(&self) -> String {
        let mut output = String::new();
        
        output.push_str("╔══════════════════════════════════════════╗\n");
        output.push_str("║         Voxlor Validation Report         ║\n");
        output.push_str("╚══════════════════════════════════════════╝\n\n");
        
        if self.is_valid() {
            output.push_str("✅ Configuration is valid\n\n");
        } else {
            output.push_str("❌ Configuration has errors\n\n");
        }
        
        if !self.errors.is_empty() {
            output.push_str("─── Errors ───\n");
            for e in &self.errors {
                output.push_str(&format!("  ❌ {}\n", e));
            }
            output.push('\n');
        }
        
        if !self.warnings.is_empty() {
            output.push_str("─── Warnings ───\n");
            for w in &self.warnings {
                output.push_str(&format!("  ⚠️  {}\n", w));
            }
            output.push('\n');
        }
        
        if !self.info.is_empty() {
            output.push_str("─── Info ───\n");
            for i in &self.info {
                output.push_str(&format!("  ℹ️  {}\n", i));
            }
        }
        
        output
    }
}

impl Default for ValidationReport {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_default_config() {
        let config = VoxlorConfig::default();
        assert_eq!(config.runtime.max_concurrent_jobs, 8);
        assert!(config.permissions.allow_reasoning);
        assert!(!config.permissions.allow_intent);
    }
    
    #[test]
    fn test_validation() {
        let config = VoxlorConfig::default();
        let report = config.validate().unwrap();
        assert!(report.is_valid());
    }
    
    #[test]
    fn test_invalid_config() {
        let mut config = VoxlorConfig::default();
        config.runtime.max_concurrent_jobs = 0;
        let report = config.validate().unwrap();
        assert!(!report.is_valid());
    }
}
