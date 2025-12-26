use crate::traits::InferenceModel;
use anyhow::{Result, Context};
use serde_json::{Value, json};
use safetensors::SafeTensors;
use ndarray::{Array1, Array2};
use std::path::Path;
use std::fs;
use tokenizers::Tokenizer;

pub struct NdarrayModel {
    weights: std::collections::HashMap<String, Array2<f32>>,
    tokenizer: Option<Tokenizer>,
}

impl NdarrayModel {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self> {
        let data = fs::read(&path).context("Failed to read safetensors file")?;
        let safetensors = SafeTensors::deserialize(&data)?;
        
        let mut weights = std::collections::HashMap::new();
        for (name, tensor) in safetensors.tensors() {
            let shape = tensor.shape();
            if shape.len() == 2 {
                let rows = shape[0];
                let cols = shape[1];
                let raw_data: Vec<f32> = tensor.data()
                    .chunks_exact(4)
                    .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
                    .collect();
                let arr = Array2::from_shape_vec((rows, cols), raw_data)?;
                weights.insert(name.to_string(), arr);
            }
        }

        // Try to load tokenizer from same directory
        let tokenizer_path = path.as_ref().parent()
            .map(|p| p.join("tokenizer.json"));
        
        let tokenizer = tokenizer_path.and_then(|p| {
            if p.exists() {
                Tokenizer::from_file(&p).ok()
            } else {
                None
            }
        });

        Ok(Self { weights, tokenizer })
    }

    fn text_to_embedding(&self, text: &str) -> Vec<f32> {
        if let Some(ref tokenizer) = self.tokenizer {
            // Use actual tokenizer
            if let Ok(encoding) = tokenizer.encode(text, false) {
                let ids = encoding.get_ids();
                // Convert token IDs to float and normalize
                let max_len = 128;
                let mut embedding: Vec<f32> = ids.iter()
                    .take(max_len)
                    .map(|&id| (id as f32) / 50000.0)  // Normalize
                    .collect();
                embedding.resize(max_len, 0.0);
                return embedding;
            }
        }
        
        // Fallback: Simple character-based embedding
        let mut embedding = vec![0.0f32; 128];
        for (i, byte) in text.bytes().take(128).enumerate() {
            embedding[i] = (byte as f32) / 255.0;
        }
        embedding
    }
}

impl InferenceModel for NdarrayModel {
    fn infer(&self, input: Value) -> Result<Value> {
        // Check if input has text or data
        let tensor_data: Vec<f32> = if let Some(text) = input["text"].as_str() {
            // Convert text to embedding
            self.text_to_embedding(text)
        } else if let Some(arr) = input["data"].as_array() {
            arr.iter()
               .map(|v| v.as_f64().unwrap_or(0.0) as f32)
               .collect()
        } else if let Some(prompt) = input["prompt"].as_str() {
            // Handle prompt as text
            self.text_to_embedding(prompt)
        } else {
            vec![0.0; 128]
        };

        let input_vec = Array1::from_vec(tensor_data);

        // Forward pass
        let output = if let Some(w) = self.weights.get("weight") {
            // Ensure dimensions match
            let input_len = input_vec.len();
            let weight_rows = w.shape()[0];
            
            if input_len == weight_rows {
                input_vec.dot(w)
            } else {
                // Resize input to match weight dimensions
                let mut resized = vec![0.0f32; weight_rows];
                for (i, v) in input_vec.iter().take(weight_rows).enumerate() {
                    resized[i] = *v;
                }
                Array1::from_vec(resized).dot(w)
            }
        } else {
            // No weights: apply simple transformation
            &input_vec * 2.0 + 0.5
        };

        let output_vec: Vec<f32> = output.to_vec();
        
        // Format as readable response
        let response = format!(
            "Processed input with {} dimensions. Output vector has {} elements. Sum: {:.4}",
            input_vec.len(),
            output_vec.len(),
            output_vec.iter().sum::<f32>()
        );
        
        Ok(json!({ 
            "output": output_vec,
            "response": response
        }))
    }
}
