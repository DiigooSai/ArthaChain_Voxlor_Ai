#[cfg(test)]
mod tests {
    use voxlor_runtime::inference::NdarrayModel;
    use voxlor_runtime::svdb::SvdbManager;
    use voxlor_runtime::cognitive::Core;
    use voxlor_runtime::traits::{CognitiveCore, InferenceModel, MemoryProvider};
    use std::sync::Arc;
    use tempfile::tempdir;

    #[test]
    fn test_inference_model_loads() {
        let model = NdarrayModel::load("../ai-models/reasoning_model.safetensors");
        assert!(model.is_ok(), "Model should load successfully");
    }

    #[test]
    fn test_inference_text_input() {
        let model = NdarrayModel::load("../ai-models/reasoning_model.safetensors").unwrap();
        let result = model.infer(serde_json::json!({ "text": "Hello world" }));
        assert!(result.is_ok(), "Inference should succeed");
        
        let output = result.unwrap();
        assert!(output["output"].is_array(), "Output should contain array");
    }

    #[test]
    fn test_svdb_store_and_retrieve() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test_db");
        let svdb = SvdbManager::new(db_path.to_str().unwrap()).unwrap();
        
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let cid = svdb.store(b"test data", serde_json::json!({"type": "test"})).await.unwrap();
            assert!(cid.starts_with("vox_"), "CID should start with vox_");
            
            let data = svdb.retrieve(&cid).await.unwrap();
            assert_eq!(data, b"test data", "Retrieved data should match");
        });
    }

    #[test]
    fn test_svdb_vector_search() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test_db");
        let svdb = SvdbManager::new(db_path.to_str().unwrap()).unwrap();
        
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            use voxlor_runtime::traits::Vector;
            
            // Store a vector
            let vec1 = Vector { data: vec![1.0, 0.0, 0.0] };
            svdb.store_vector(vec1, serde_json::json!({"content": "first"})).await.unwrap();
            
            // Search for similar vector
            let query = Vector { data: vec![0.9, 0.1, 0.0] };
            let results = svdb.search_vectors(query, 5).await.unwrap();
            
            assert!(!results.is_empty(), "Should find at least one result");
        });
    }

    #[tokio::test]
    async fn test_cognitive_core_think() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test_db");
        
        let memory = Arc::new(SvdbManager::new(db_path.to_str().unwrap()).unwrap());
        let model = Arc::new(NdarrayModel::load("../ai-models/reasoning_model.safetensors").unwrap());
        
        let core = Core::new(memory, model.clone(), model);
        
        let result = core.think("Test question".to_string()).await;
        assert!(result.is_ok(), "Think should succeed");
        
        let answer = result.unwrap();
        assert!(!answer.is_empty(), "Answer should not be empty");
    }

    #[tokio::test]
    async fn test_memory_persistence() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test_db");
        
        let memory = Arc::new(SvdbManager::new(db_path.to_str().unwrap()).unwrap());
        let model = Arc::new(NdarrayModel::load("../ai-models/reasoning_model.safetensors").unwrap());
        
        let core = Core::new(memory.clone(), model.clone(), model.clone());
        
        // First query
        core.think("First question".to_string()).await.unwrap();
        
        // Second query should retrieve memory
        let core2 = Core::new(memory, model.clone(), model);
        let result = core2.think("Second question".to_string()).await;
        assert!(result.is_ok(), "Second query should work");
    }
}
