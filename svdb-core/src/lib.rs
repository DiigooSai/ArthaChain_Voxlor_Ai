use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

/// Memory entry with provenance tracking
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MemoryEntry {
    pub cid: String,
    pub data: Vec<u8>,
    pub metadata: serde_json::Value,
    /// Provenance tracking (backward compatible)
    #[serde(default)]
    pub provenance: Provenance,
}


/// Memory provenance for audit and trust
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Provenance {
    /// Job that created this memory
    pub source_job: Option<String>,
    /// Confidence evolution (timestamp, confidence)
    pub confidence_history: Vec<(u64, f32)>,
    /// Last used timestamp
    pub last_used: u64,
    /// Creation timestamp
    pub created_at: u64,
}

impl Provenance {
    pub fn new() -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        Self {
            source_job: None,
            confidence_history: vec![],
            last_used: now,
            created_at: now,
        }
    }
    
    pub fn with_source_job(mut self, job_id: &str) -> Self {
        self.source_job = Some(job_id.to_string());
        self
    }
    
    pub fn add_confidence(&mut self, confidence: f32) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.confidence_history.push((now, confidence));
    }
    
    pub fn touch(&mut self) {
        self.last_used = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
    }
    
    /// Format for display
    pub fn explain(&self) -> String {
        let mut output = String::new();
        
        output.push_str("─── Provenance ───\n");
        output.push_str(&format!("  Source Job: {}\n", 
            self.source_job.as_deref().unwrap_or("unknown")));
        output.push_str(&format!("  Created At: {}\n", self.created_at));
        output.push_str(&format!("  Last Used: {}\n", self.last_used));
        
        if !self.confidence_history.is_empty() {
            output.push_str("  Confidence Evolution:\n");
            for (ts, conf) in &self.confidence_history {
                output.push_str(&format!("    {} → {:.2}\n", ts, conf));
            }
        }
        
        output
    }
}

pub struct Svdb {
    db: sled::Db,
}

impl Svdb {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let db = sled::open(path).context("Failed to open SVDB storage")?;
        Ok(Self { db })
    }

    pub fn store(&self, data: Vec<u8>, metadata: serde_json::Value) -> Result<String> {
        let cid = format!("vox_{}", Uuid::new_v4());
        let entry = MemoryEntry {
            cid: cid.clone(),
            data,
            metadata,
            provenance: Provenance::new(),
        };
        
        let encoded = serde_json::to_vec(&entry)?;
        self.db.insert(cid.as_bytes(), encoded)?;
        self.db.flush()?;
        
        Ok(cid)
    }
    
    /// Store with provenance tracking
    pub fn store_with_provenance(&self, data: Vec<u8>, metadata: serde_json::Value, source_job: &str) -> Result<String> {
        let cid = format!("vox_{}", Uuid::new_v4());
        let entry = MemoryEntry {
            cid: cid.clone(),
            data,
            metadata,
            provenance: Provenance::new().with_source_job(source_job),
        };
        
        let encoded = serde_json::to_vec(&entry)?;
        self.db.insert(cid.as_bytes(), encoded)?;
        self.db.flush()?;
        
        Ok(cid)
    }

    pub fn retrieve(&self, cid: &str) -> Result<Option<MemoryEntry>> {
        let data = self.db.get(cid.as_bytes())?;
        match data {
            Some(v) => {
                let entry: MemoryEntry = serde_json::from_slice(&v)?;
                Ok(Some(entry))
            }
            None => Ok(None),
        }
    }
    
    /// Retrieve and update last_used timestamp
    pub fn retrieve_and_touch(&self, cid: &str) -> Result<Option<MemoryEntry>> {
        let data = self.db.get(cid.as_bytes())?;
        match data {
            Some(v) => {
                let mut entry: MemoryEntry = serde_json::from_slice(&v)?;
                entry.provenance.touch();
                
                // Update in DB
                let encoded = serde_json::to_vec(&entry)?;
                self.db.insert(cid.as_bytes(), encoded)?;
                
                Ok(Some(entry))
            }
            None => Ok(None),
        }
    }
    
    /// Explain memory provenance
    pub fn explain(&self, cid: &str) -> Result<String> {
        match self.retrieve(cid)? {
            Some(entry) => {
                let mut output = String::new();
                output.push_str("╔══════════════════════════════════════════╗\n");
                output.push_str("║         Memory Provenance Report         ║\n");
                output.push_str("╚══════════════════════════════════════════╝\n\n");
                output.push_str(&format!("CID: {}\n\n", cid));
                output.push_str(&entry.provenance.explain());
                output.push_str(&format!("\n─── Metadata ───\n{}\n", 
                    serde_json::to_string_pretty(&entry.metadata)?));
                output.push_str(&format!("\n─── Data Size ───\n  {} bytes\n", entry.data.len()));
                Ok(output)
            }
            None => Ok(format!("Memory not found: {}", cid)),
        }
    }

    /// Simple cosine similarity search for V1 production build
    pub fn search_vectors(&self, query: &[f32], limit: usize) -> Result<Vec<MemoryEntry>> {
        let mut results = Vec::new();
        
        for item in self.db.iter() {
            let (_, v) = item?;
            let entry: MemoryEntry = serde_json::from_slice(&v)?;
            
            // Check if entry has a vector in metadata
            if let Some(vec_val) = entry.metadata.get("vector") {
                if let Some(vec) = vec_val.as_array() {
                    let entry_vec: Vec<f32> = vec.iter().map(|f| f.as_f64().unwrap_or(0.0) as f32).collect();
                    if entry_vec.len() == query.len() {
                        let score = self.cosine_similarity(query, &entry_vec);
                        results.push((score, entry));
                    }
                }
            }
        }
        
        results.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        Ok(results.into_iter().take(limit).map(|(_, e)| e).collect())
    }

    fn cosine_similarity(&self, a: &[f32], b: &[f32]) -> f32 {
        let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm_a == 0.0 || norm_b == 0.0 { 0.0 } else { dot_product / (norm_a * norm_b) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    
    #[test]
    fn test_provenance_tracking() {
        let dir = tempdir().unwrap();
        let db = Svdb::open(dir.path()).unwrap();
        
        let cid = db.store_with_provenance(
            b"test data".to_vec(),
            serde_json::json!({"type": "test"}),
            "job_123"
        ).unwrap();
        
        let entry = db.retrieve(&cid).unwrap().unwrap();
        assert_eq!(entry.provenance.source_job, Some("job_123".to_string()));
        assert!(entry.provenance.created_at > 0);
    }
    
    #[test]
    fn test_explain() {
        let dir = tempdir().unwrap();
        let db = Svdb::open(dir.path()).unwrap();
        
        let cid = db.store_with_provenance(
            b"test".to_vec(),
            serde_json::json!({"key": "value"}),
            "job_456"
        ).unwrap();
        
        let explanation = db.explain(&cid).unwrap();
        assert!(explanation.contains("job_456"));
        assert!(explanation.contains("Provenance"));
    }
}
