use crate::traits::{CognitiveCore, MemoryProvider, InferenceModel, Vector};
use anyhow::{Result, Context};
use async_trait::async_trait;
use std::sync::Arc;
use serde_json::json;
use voxlor_contracts::{AIJob, JobStatus, generate_proof};

pub struct Core {
    memory: Arc<dyn MemoryProvider>,
    reasoning_model: Arc<dyn InferenceModel>,
    embedding_model: Arc<dyn InferenceModel>,
}

impl Core {
    pub fn new(
        memory: Arc<dyn MemoryProvider>,
        reasoning_model: Arc<dyn InferenceModel>,
        embedding_model: Arc<dyn InferenceModel>,
    ) -> Self {
        Self {
            memory,
            reasoning_model,
            embedding_model,
        }
    }
}

#[async_trait]
impl CognitiveCore for Core {
    async fn think(&self, user_input: String) -> Result<String> {
        log::info!("Cognitive Core: Thinking about input: {}", user_input);
        
        // Create AI Job for tracking
        let job_id = format!("job_{}", uuid::Uuid::new_v4());
        let mut job = AIJob {
            job_id: job_id.clone(),
            model_cid: "model_v1".to_string(),
            input_cid: format!("input_{}", uuid::Uuid::new_v4()),
            output_cid: None,
            status: JobStatus::Running,
            proof: None,
        };
        
        log::info!("AIJobManager: Started job {}", job.job_id);
        
        // 1. Vectorize input using embedding model
        let embedding_json = self.embedding_model.infer(json!({ "text": &user_input }))?;
        let vector_data: Vec<f32> = embedding_json["output"]
            .as_array()
            .context("Invalid embedding output")?
            .iter()
            .map(|v| v.as_f64().unwrap_or(0.0) as f32)
            .collect();
        
        let query_vector = Vector { data: vector_data.clone() };

        // 2. Retrieve relevant memory from SVDB
        let persistent_memories = self.memory.search_vectors(query_vector.clone(), 5).await?;
        log::info!("Retrieved {} memory items from SVDB", persistent_memories.len());

        // 3. Build context from memories
        let memory_context: Vec<String> = persistent_memories
            .iter()
            .filter_map(|m| m.metadata["content"].as_str().map(String::from))
            .collect();

        // 4. Plan & Reason using reasoning model
        let reasoning_input = json!({
            "prompt": &user_input,
            "context": memory_context,
            "text": &user_input
        });
        
        let reasoning_output = self.reasoning_model.infer(reasoning_input)?;
        
        // 5. Extract response
        let answer = if let Some(response) = reasoning_output["response"].as_str() {
            response.to_string()
        } else {
            let output_vec: Vec<f32> = reasoning_output["output"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|v| v.as_f64().unwrap_or(0.0) as f32)
                        .collect()
                })
                .unwrap_or_default();
            
            format!(
                "Analyzed: '{}' → Vector rep. ({} dims, sum: {:.2})",
                user_input.chars().take(30).collect::<String>(),
                output_vec.len(),
                output_vec.iter().sum::<f32>()
            )
        };
        
        // 6. Generate Proof of Compute
        let proof = generate_proof(user_input.as_bytes(), answer.as_bytes());
        log::info!("ProofOfCompute: Generated {} byte proof", proof.len());
        
        // 7. Complete the job
        job.output_cid = Some(format!("output_{}", uuid::Uuid::new_v4()));
        job.status = JobStatus::Completed;
        job.proof = Some(proof);
        
        log::info!("AIJobManager: Completed job {} with output {}", 
            job.job_id, 
            job.output_cid.as_ref().unwrap()
        );
        
        // 8. Store reasoning trace in SVDB for auditability
        let trace_cid = self.memory.store(
            answer.as_bytes(), 
            json!({
                "type": "reasoning_trace",
                "job_id": &job.job_id,
                "original_input": &user_input,
                "content": &answer
            })
        ).await?;
        
        log::info!("Stored reasoning trace with CID: {}", trace_cid);

        // 9. Store the embedding for future retrieval
        self.memory.store_vector(
            Vector { data: vector_data },
            json!({
                "type": "embedding",
                "content": &user_input,
                "owner": "system"
            })
        ).await?;

        Ok(answer)
    }
}
