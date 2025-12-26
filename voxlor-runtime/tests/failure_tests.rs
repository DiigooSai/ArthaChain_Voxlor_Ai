#[cfg(test)]
mod failure_tests {
    use voxlor_runtime::inference::NdarrayModel;
    use voxlor_runtime::svdb::SvdbManager;
    use voxlor_runtime::traits::MemoryProvider;
    use voxlor_runtime::errors::{VoxlorError, ErrorTrace, RetryPolicy, ResultHandler};
    use tempfile::tempdir;
    use anyhow::Result;

    // Step 7: Failure mode tests
    
    #[test]
    fn test_corrupted_cid() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test_db");
        let svdb = SvdbManager::new(db_path.to_str().unwrap()).unwrap();
        
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            // Try to retrieve a non-existent CID
            let result = svdb.retrieve("invalid_cid_12345").await;
            
            if let Err(e) = result {
                let trace = ResultHandler::handle_corrupted_cid("invalid_cid_12345", &e);
                assert!(!trace.recoverable, "Corrupted CID should not be recoverable");
                assert!(!trace.to_json().is_empty(), "Trace should be serializable");
            }
        });
    }
    
    #[test]
    fn test_missing_model() {
        let result = NdarrayModel::load("nonexistent_model.safetensors");
        
        assert!(result.is_err(), "Missing model should fail");
        
        if let Err(e) = result {
            let trace = ResultHandler::handle_model_load_failure(
                "nonexistent_model.safetensors", 
                &e
            );
            assert!(trace.recoverable, "Model load failure should be recoverable");
        }
    }
    
    #[test]
    fn test_svdb_unavailable() {
        // Try to open SVDB at an invalid path
        let result = SvdbManager::new("/nonexistent/path/that/should/fail/db");
        
        if let Err(e) = result {
            let trace = ResultHandler::handle_svdb_unavailable(&e);
            assert!(trace.recoverable);
            
            match trace.error {
                VoxlorError::SvdbUnavailable { reason } => {
                    assert!(!reason.is_empty());
                }
                _ => panic!("Expected SvdbUnavailable error"),
            }
        }
    }
    
    #[tokio::test]
    async fn test_retry_exhaustion() {
        let policy = RetryPolicy {
            max_retries: 2,
            backoff_ms: 1,
            exponential: false,
        };
        
        let mut attempts = 0;
        let result: Result<()> = policy.execute(|| {
            attempts += 1;
            async move {
                Err(anyhow::anyhow!("Always fail"))
            }
        }).await;
        
        assert!(result.is_err(), "Should fail after retries exhausted");
        assert_eq!(attempts, 3, "Should have attempted 3 times (1 initial + 2 retries)");
    }
    
    #[test]
    fn test_error_trace_auditable() {
        let trace = ErrorTrace::new(
            VoxlorError::InferenceFailed {
                model: "test_model".to_string(),
                reason: "test failure".to_string(),
            },
            "test context",
            true,
        );
        
        // Verify trace is auditable
        let json = trace.to_json();
        assert!(json.contains("InferenceFailed"));
        assert!(json.contains("test_model"));
        assert!(json.contains("test context"));
    }
    
    #[test]
    fn test_all_error_types_serializable() {
        let errors = vec![
            VoxlorError::ModelLoadFailed { path: "p".into(), reason: "r".into() },
            VoxlorError::SvdbUnavailable { reason: "r".into() },
            VoxlorError::CorruptedCid { cid: "c".into(), reason: "r".into() },
            VoxlorError::InferenceFailed { model: "m".into(), reason: "r".into() },
            VoxlorError::JobFailed { job_id: "j".into(), reason: "r".into() },
            VoxlorError::TokenizationFailed { reason: "r".into() },
            VoxlorError::AgentStepFailed { step: 1, reason: "r".into() },
        ];
        
        for error in errors {
            let trace = ErrorTrace::new(error, "test", false);
            let json = trace.to_json();
            assert!(!json.is_empty(), "All error types must be serializable");
        }
    }
    
    #[test]
    fn test_permission_denial_security() {
        use voxlor_runtime::mesh::{ModelMesh, ModelCapability};
        use voxlor_runtime::config::PermissionsConfig;
        use std::sync::Arc;
        
        // Create mesh with restricted permissions
        let permissions = PermissionsConfig {
            allow_reasoning: false,  // Denied!
            allow_summarization: true,
            allow_classification: true,
            allow_intent: false,
            allow_embedding: true,
        };
        
        let mesh = ModelMesh::new().with_permissions(permissions);
        
        // Verify permission is denied
        assert!(!mesh.is_permitted(&ModelCapability::Reasoning));
        assert!(mesh.is_permitted(&ModelCapability::Summarization));
    }
    
    #[test]
    fn test_trace_integrity_verification() {
        use voxlor_runtime::trace::{JobTrace, ResourceUsage};
        
        let trace = JobTrace {
            job_id: "test_job".to_string(),
            input_cid: "input".to_string(),
            output_cid: "output".to_string(),
            model_cid: "model_v1".to_string(),
            tokenizer_version: "1.0.0".to_string(),
            input_hash: 12345,
            output_hash: 67890,
            resources: ResourceUsage::new(),
        };
        
        // Compute integrity hash
        let integrity_hash = trace.compute_integrity_hash();
        
        // Verify integrity passes
        assert!(trace.verify_integrity(integrity_hash));
        
        // Verify wrong hash fails
        assert!(!trace.verify_integrity(integrity_hash + 1));
    }
    
    #[test]
    fn test_security_audit_logging() {
        use voxlor_runtime::observability::LogEntry;
        
        // Test permission denied log
        let log = LogEntry::permission_denied("Reasoning", "not allowed by config");
        let json = log.to_json();
        assert!(json.contains("PERMISSION_DENIED"));
        assert!(json.contains("Reasoning"));
        
        // Test tampering detected log
        let log = LogEntry::tampering_detected("job_123", 12345, 67890);
        let json = log.to_json();
        assert!(json.contains("TRACE_TAMPERING"));
        assert!(json.contains("job_123"));
    }
}

