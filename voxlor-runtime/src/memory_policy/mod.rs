use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Memory retrieval policy (pure logic, no ML)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryPolicy {
    /// Weight for vector similarity (0.0 - 1.0)
    pub similarity_weight: f32,
    /// Weight for confidence score (0.0 - 1.0)
    pub confidence_weight: f32,
    /// Weight for freshness/recency (0.0 - 1.0)
    pub freshness_weight: f32,
    /// Decay half-life in seconds (memory importance halves after this time)
    pub decay_half_life_secs: u64,
    /// Minimum score threshold for retrieval
    pub min_score: f32,
    /// Maximum items to retrieve
    pub max_items: usize,
}

impl Default for MemoryPolicy {
    fn default() -> Self {
        Self {
            similarity_weight: 0.5,
            confidence_weight: 0.3,
            freshness_weight: 0.2,
            decay_half_life_secs: 86400, // 24 hours
            min_score: 0.1,
            max_items: 10,
        }
    }
}

impl MemoryPolicy {
    /// Create policy favoring recent memories
    pub fn recent_first() -> Self {
        Self {
            similarity_weight: 0.2,
            confidence_weight: 0.2,
            freshness_weight: 0.6,
            decay_half_life_secs: 3600, // 1 hour
            min_score: 0.05,
            max_items: 5,
        }
    }
    
    /// Create policy favoring relevant memories
    pub fn relevant_first() -> Self {
        Self {
            similarity_weight: 0.7,
            confidence_weight: 0.2,
            freshness_weight: 0.1,
            decay_half_life_secs: 604800, // 1 week
            min_score: 0.2,
            max_items: 10,
        }
    }
    
    /// Calculate memory score using formula:
    /// score = (similarity * sw) + (confidence * cw) + (freshness * fw)
    /// where freshness = exp(-age / half_life)
    pub fn calculate_score(
        &self,
        similarity: f32,
        confidence: f32,
        timestamp: u64,
    ) -> f32 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let age_secs = now.saturating_sub(timestamp) as f64;
        let decay = (-age_secs / self.decay_half_life_secs as f64 * 0.693).exp() as f32;
        
        let score = (similarity * self.similarity_weight)
            + (confidence * self.confidence_weight)
            + (decay * self.freshness_weight);
        
        score.max(0.0).min(1.0)
    }
    
    /// Filter and rank memories by score
    pub fn rank_memories<T>(
        &self,
        memories: Vec<(T, f32, f32, u64)>, // (item, similarity, confidence, timestamp)
    ) -> Vec<(T, f32)> {
        let mut scored: Vec<(T, f32)> = memories
            .into_iter()
            .map(|(item, sim, conf, ts)| {
                let score = self.calculate_score(sim, conf, ts);
                (item, score)
            })
            .filter(|(_, score)| *score >= self.min_score)
            .collect();
        
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        scored.truncate(self.max_items);
        scored
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_default_policy() {
        let policy = MemoryPolicy::default();
        assert_eq!(policy.similarity_weight + policy.confidence_weight + policy.freshness_weight, 1.0);
    }
    
    #[test]
    fn test_score_calculation() {
        let policy = MemoryPolicy::default();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // Recent memory should have high freshness
        let score = policy.calculate_score(0.8, 0.9, now);
        assert!(score > 0.5);
    }
    
    #[test]
    fn test_decay() {
        let policy = MemoryPolicy {
            decay_half_life_secs: 1, // 1 second half-life for testing
            ..Default::default()
        };
        
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let recent = policy.calculate_score(0.5, 0.5, now);
        let old = policy.calculate_score(0.5, 0.5, now - 10);
        
        assert!(recent > old, "Recent should score higher than old");
    }
    
    #[test]
    fn test_ranking() {
        let policy = MemoryPolicy::default();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let memories = vec![
            ("low", 0.2, 0.2, now - 1000),
            ("high", 0.9, 0.9, now),
            ("mid", 0.5, 0.5, now - 100),
        ];
        
        let ranked = policy.rank_memories(memories);
        assert_eq!(ranked[0].0, "high");
    }
}
