use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Deterministic BPE Tokenizer
/// Guarantees: same input → same tokens, always
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BpeTokenizer {
    pub version: String,
    pub vocab: HashMap<String, u32>,
    pub merges: Vec<(String, String)>,
    pub unk_token: u32,
    pub pad_token: u32,
}

impl BpeTokenizer {
    /// Create a basic tokenizer with character-level vocab
    pub fn new_basic() -> Self {
        let mut vocab = HashMap::new();
        
        // Special tokens
        vocab.insert("<PAD>".to_string(), 0);
        vocab.insert("<UNK>".to_string(), 1);
        vocab.insert("<BOS>".to_string(), 2);
        vocab.insert("<EOS>".to_string(), 3);
        
        // ASCII printable characters (32-126)
        for (i, c) in (32u8..=126).enumerate() {
            vocab.insert((c as char).to_string(), (i + 4) as u32);
        }
        
        // Common subwords
        let common_pairs = vec![
            ("t", "h"), ("th", "e"), ("the", " "),
            ("i", "n"), ("a", "n"), ("e", "r"),
            ("o", "n"), ("r", "e"), ("e", "d"),
            ("i", "s"), ("i", "t"), ("a", "t"),
        ];
        
        let mut merges = Vec::new();
        let mut next_id = vocab.len() as u32;
        
        for (a, b) in common_pairs {
            let merged = format!("{}{}", a, b);
            if !vocab.contains_key(&merged) {
                vocab.insert(merged.clone(), next_id);
                merges.push((a.to_string(), b.to_string()));
                next_id += 1;
            }
        }
        
        Self {
            version: "1.0.0".to_string(),
            vocab,
            merges,
            unk_token: 1,
            pad_token: 0,
        }
    }
    
    /// Encode text to token IDs (deterministic)
    pub fn encode(&self, text: &str) -> Vec<u32> {
        let mut tokens: Vec<String> = text.chars().map(|c| c.to_string()).collect();
        
        // Apply BPE merges in order
        for (a, b) in &self.merges {
            let mut i = 0;
            while i < tokens.len().saturating_sub(1) {
                if &tokens[i] == a && &tokens[i + 1] == b {
                    tokens[i] = format!("{}{}", a, b);
                    tokens.remove(i + 1);
                } else {
                    i += 1;
                }
            }
        }
        
        // Convert to IDs
        tokens.iter()
            .map(|t| *self.vocab.get(t).unwrap_or(&self.unk_token))
            .collect()
    }
    
    /// Decode token IDs back to text
    pub fn decode(&self, ids: &[u32]) -> String {
        let reverse_vocab: HashMap<u32, &String> = self.vocab.iter()
            .map(|(k, v)| (*v, k))
            .collect();
        
        ids.iter()
            .filter_map(|id| reverse_vocab.get(id))
            .filter(|s| !s.starts_with('<'))  // Skip special tokens
            .map(|s| s.as_str())
            .collect()
    }
    
    /// Convert tokens to fixed-size embedding vector
    pub fn to_embedding(&self, text: &str, size: usize) -> Vec<f32> {
        let ids = self.encode(text);
        let vocab_size = self.vocab.len() as f32;
        
        let mut embedding = vec![0.0f32; size];
        for (i, id) in ids.iter().take(size).enumerate() {
            embedding[i] = (*id as f32) / vocab_size;
        }
        embedding
    }
    
    /// Serialize to JSON for SVDB storage
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string(self).context("Failed to serialize tokenizer")
    }
    
    /// Deserialize from JSON
    pub fn from_json(json: &str) -> Result<Self> {
        serde_json::from_str(json).context("Failed to deserialize tokenizer")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_tokenizer_determinism() {
        let tokenizer = BpeTokenizer::new_basic();
        let text = "Hello world";
        
        let tokens1 = tokenizer.encode(text);
        let tokens2 = tokenizer.encode(text);
        
        assert_eq!(tokens1, tokens2, "Tokenization must be deterministic");
    }
    
    #[test]
    fn test_tokenizer_roundtrip() {
        let tokenizer = BpeTokenizer::new_basic();
        let text = "test";
        
        let tokens = tokenizer.encode(text);
        let decoded = tokenizer.decode(&tokens);
        
        assert_eq!(decoded, text);
    }
    
    #[test]
    fn test_embedding_size() {
        let tokenizer = BpeTokenizer::new_basic();
        let embedding = tokenizer.to_embedding("Hello", 128);
        
        assert_eq!(embedding.len(), 128);
    }
    
    #[test]
    fn test_serialization() {
        let tokenizer = BpeTokenizer::new_basic();
        let json = tokenizer.to_json().unwrap();
        let restored = BpeTokenizer::from_json(&json).unwrap();
        
        assert_eq!(tokenizer.version, restored.version);
        assert_eq!(tokenizer.encode("test"), restored.encode("test"));
    }
}
