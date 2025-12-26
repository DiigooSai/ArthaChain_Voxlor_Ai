use serde::{Deserialize, Serialize};
use crate::trace::JobTrace;

/// Represents a diff between original and replay traces
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceDiff {
    pub job_id: String,
    pub token_diff: TokenDiff,
    pub memory_diff: MemoryDiff,
    pub model_diff: ModelDiff,
    pub matched: bool,
}

/// Token-level differences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenDiff {
    pub original_count: u32,
    pub replay_count: u32,
    pub difference: i32,
}

/// Memory-level differences  
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryDiff {
    pub original_bytes: u64,
    pub replay_bytes: u64,
    pub difference: i64,
}

/// Model version differences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelDiff {
    pub original_cid: String,
    pub replay_cid: String,
    pub version_match: bool,
    pub tokenizer_match: bool,
}

impl TraceDiff {
    /// Compute diff between two traces
    pub fn compute(original: &JobTrace, replay: &JobTrace) -> Self {
        let token_diff = TokenDiff {
            original_count: original.resources.tokens,
            replay_count: replay.resources.tokens,
            difference: replay.resources.tokens as i32 - original.resources.tokens as i32,
        };
        
        let memory_diff = MemoryDiff {
            original_bytes: original.resources.memory_bytes,
            replay_bytes: replay.resources.memory_bytes,
            difference: replay.resources.memory_bytes as i64 - original.resources.memory_bytes as i64,
        };
        
        let model_diff = ModelDiff {
            original_cid: original.model_cid.clone(),
            replay_cid: replay.model_cid.clone(),
            version_match: original.model_cid == replay.model_cid,
            tokenizer_match: original.tokenizer_version == replay.tokenizer_version,
        };
        
        let matched = original.output_hash == replay.output_hash;
        
        Self {
            job_id: original.job_id.clone(),
            token_diff,
            memory_diff,
            model_diff,
            matched,
        }
    }
    
    /// Format diff for display
    pub fn display(&self) -> String {
        let mut output = String::new();
        
        output.push_str("╔══════════════════════════════════════════╗\n");
        output.push_str("║           Trace Diff Report              ║\n");
        output.push_str("╚══════════════════════════════════════════╝\n\n");
        
        output.push_str(&format!("Job ID: {}\n\n", self.job_id));
        
        // Overall match status
        if self.matched {
            output.push_str("✅ DETERMINISTIC: Output hashes match\n\n");
        } else {
            output.push_str("❌ NON-DETERMINISTIC: Output hashes differ\n\n");
        }
        
        // Token diff
        output.push_str("─── Token Diff ───\n");
        output.push_str(&format!("  Original: {} tokens\n", self.token_diff.original_count));
        output.push_str(&format!("  Replay:   {} tokens\n", self.token_diff.replay_count));
        if self.token_diff.difference != 0 {
            output.push_str(&format!("  Δ: {:+} tokens\n", self.token_diff.difference));
        }
        output.push('\n');
        
        // Memory diff
        output.push_str("─── Memory Diff ───\n");
        output.push_str(&format!("  Original: {} bytes\n", self.memory_diff.original_bytes));
        output.push_str(&format!("  Replay:   {} bytes\n", self.memory_diff.replay_bytes));
        if self.memory_diff.difference != 0 {
            output.push_str(&format!("  Δ: {:+} bytes\n", self.memory_diff.difference));
        }
        output.push('\n');
        
        // Model diff
        output.push_str("─── Model Diff ───\n");
        output.push_str(&format!("  Original: {}\n", self.model_diff.original_cid));
        output.push_str(&format!("  Replay:   {}\n", self.model_diff.replay_cid));
        if self.model_diff.version_match {
            output.push_str("  ✅ Model versions match\n");
        } else {
            output.push_str("  ⚠️ Model versions differ\n");
        }
        if self.model_diff.tokenizer_match {
            output.push_str("  ✅ Tokenizer versions match\n");
        } else {
            output.push_str("  ⚠️ Tokenizer versions differ\n");
        }
        
        output
    }
    
    /// Export diff as JSON
    pub fn to_json(&self) -> anyhow::Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::ResourceUsage;
    
    #[test]
    fn test_diff_matching_traces() {
        let trace = JobTrace {
            job_id: "test".to_string(),
            input_cid: "in".to_string(),
            output_cid: "out".to_string(),
            model_cid: "model".to_string(),
            tokenizer_version: "1.0".to_string(),
            input_hash: 123,
            output_hash: 456,
            resources: ResourceUsage {
                latency_ms: 10,
                tokens: 50,
                memory_bytes: 1000,
                model_size_bytes: 500,
            },
        };
        
        let diff = TraceDiff::compute(&trace, &trace);
        assert!(diff.matched);
        assert_eq!(diff.token_diff.difference, 0);
    }
    
    #[test]
    fn test_diff_mismatching_traces() {
        let original = JobTrace {
            job_id: "test".to_string(),
            input_cid: "in".to_string(),
            output_cid: "out".to_string(),
            model_cid: "model_v1".to_string(),
            tokenizer_version: "1.0".to_string(),
            input_hash: 123,
            output_hash: 456,
            resources: ResourceUsage {
                latency_ms: 10,
                tokens: 50,
                memory_bytes: 1000,
                model_size_bytes: 500,
            },
        };
        
        let replay = JobTrace {
            job_id: "test".to_string(),
            input_cid: "in".to_string(),
            output_cid: "out".to_string(),
            model_cid: "model_v2".to_string(),
            tokenizer_version: "1.0".to_string(),
            input_hash: 123,
            output_hash: 789,
            resources: ResourceUsage {
                latency_ms: 15,
                tokens: 55,
                memory_bytes: 1200,
                model_size_bytes: 500,
            },
        };
        
        let diff = TraceDiff::compute(&original, &replay);
        assert!(!diff.matched);
        assert_eq!(diff.token_diff.difference, 5);
        assert!(!diff.model_diff.version_match);
    }
}
