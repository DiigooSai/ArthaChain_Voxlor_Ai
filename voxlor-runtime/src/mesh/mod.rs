use crate::traits::InferenceModel;
use crate::inference::NdarrayModel;
use crate::config::PermissionsConfig;
use anyhow::{Result, Context, bail};
use std::sync::Arc;
use std::collections::HashMap;
use std::path::Path;
use serde::{Deserialize, Serialize};

/// Model capability type
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModelCapability {
    Reasoning,
    Embedding,
    Classification,
    Summarization,
    IntentDetection,
}

impl ModelCapability {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Reasoning" => Some(Self::Reasoning),
            "Embedding" => Some(Self::Embedding),
            "Classification" => Some(Self::Classification),
            "Summarization" => Some(Self::Summarization),
            "IntentDetection" => Some(Self::IntentDetection),
            _ => None,
        }
    }
    
    /// Check if capability is allowed by permissions
    pub fn is_allowed(&self, permissions: &PermissionsConfig) -> bool {
        match self {
            Self::Reasoning => permissions.allow_reasoning,
            Self::Embedding => permissions.allow_embedding,
            Self::Classification => permissions.allow_classification,
            Self::Summarization => permissions.allow_summarization,
            Self::IntentDetection => permissions.allow_intent,
        }
    }
}

/// Model configuration from TOML
#[derive(Debug, Clone, Deserialize)]
pub struct ModelConfig {
    pub name: String,
    pub capability: String,
    pub path: String,
    pub tokenizer: String,
}

/// Root configuration structure
#[derive(Debug, Clone, Deserialize)]
pub struct ModelsConfig {
    pub model: Vec<ModelConfig>,
}

/// Model mesh for routing to specialists with permission enforcement
pub struct ModelMesh {
    models: HashMap<ModelCapability, Arc<dyn InferenceModel>>,
    default_model: Option<Arc<dyn InferenceModel>>,
    permissions: Option<PermissionsConfig>,
    config_loaded: bool,
}

impl ModelMesh {
    pub fn new() -> Self {
        Self {
            models: HashMap::new(),
            default_model: None,
            permissions: None,
            config_loaded: false,
        }
    }
    
    /// Set permission configuration
    pub fn with_permissions(mut self, permissions: PermissionsConfig) -> Self {
        self.permissions = Some(permissions);
        self
    }
    
    /// Load models from TOML config file
    pub fn load_from_config<P: AsRef<Path>>(config_path: P) -> Result<Self> {
        let config_str = std::fs::read_to_string(&config_path)
            .context("Failed to read models.toml")?;
        
        let config: ModelsConfig = toml::from_str(&config_str)
            .context("Failed to parse models.toml")?;
        
        let mut mesh = Self::new();
        
        for model_cfg in config.model {
            if let Some(capability) = ModelCapability::from_str(&model_cfg.capability) {
                match NdarrayModel::load(&model_cfg.path) {
                    Ok(model) => {
                        log::info!("ModelMesh: Loaded {} from config", model_cfg.name);
                        mesh.models.insert(capability, Arc::new(model));
                    }
                    Err(e) => {
                        log::warn!("ModelMesh: Failed to load {}: {}", model_cfg.name, e);
                    }
                }
            } else {
                log::warn!("ModelMesh: Unknown capability: {}", model_cfg.capability);
            }
        }
        
        mesh.config_loaded = true;
        Ok(mesh)
    }
    
    /// Register a specialist model
    pub fn register(&mut self, capability: ModelCapability, model: Arc<dyn InferenceModel>) {
        log::info!("ModelMesh: Registered {:?} specialist", capability);
        self.models.insert(capability, model);
    }
    
    /// Set a default fallback model
    pub fn set_default(&mut self, model: Arc<dyn InferenceModel>) {
        self.default_model = Some(model);
    }
    
    /// Get model for a capability
    pub fn get(&self, capability: &ModelCapability) -> Option<&Arc<dyn InferenceModel>> {
        self.models.get(capability)
    }
    
    /// Route to appropriate specialist based on capability
    pub fn route(&self, capability: &ModelCapability) -> Result<&Arc<dyn InferenceModel>> {
        self.models.get(capability)
            .or(self.default_model.as_ref())
            .context(format!("No model registered for {:?}", capability))
    }
    
    /// Check if capability is available
    pub fn has_capability(&self, capability: &ModelCapability) -> bool {
        self.models.contains_key(capability)
    }
    
    /// List all available capabilities
    pub fn capabilities(&self) -> Vec<ModelCapability> {
        self.models.keys().cloned().collect()
    }
    
    /// Check if config was loaded
    pub fn is_config_loaded(&self) -> bool {
        self.config_loaded
    }
    
    /// Check if capability is permitted
    pub fn is_permitted(&self, capability: &ModelCapability) -> bool {
        match &self.permissions {
            Some(perms) => capability.is_allowed(perms),
            None => true, // No permissions = allow all
        }
    }
    
    /// Infer using the appropriate specialist with permission check
    pub fn infer(
        &self, 
        capability: &ModelCapability, 
        input: serde_json::Value
    ) -> Result<serde_json::Value> {
        // Check permissions first
        if !self.is_permitted(capability) {
            bail!("Capability {:?} is not permitted by configuration", capability);
        }
        
        let model = self.route(capability)?;
        model.infer(input)
    }
    
    /// Infer without permission check (internal use only)
    pub fn infer_unchecked(
        &self,
        capability: &ModelCapability,
        input: serde_json::Value
    ) -> Result<serde_json::Value> {
        let model = self.route(capability)?;
        model.infer(input)
    }
}

impl Default for ModelMesh {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    
    struct MockModel;
    
    impl InferenceModel for MockModel {
        fn infer(&self, _input: serde_json::Value) -> Result<serde_json::Value> {
            Ok(json!({"result": "mock"}))
        }
    }
    
    #[test]
    fn test_register_and_route() {
        let mut mesh = ModelMesh::new();
        mesh.register(ModelCapability::Reasoning, Arc::new(MockModel));
        
        assert!(mesh.has_capability(&ModelCapability::Reasoning));
        assert!(!mesh.has_capability(&ModelCapability::Classification));
    }
    
    #[test]
    fn test_infer_through_mesh() {
        let mut mesh = ModelMesh::new();
        mesh.register(ModelCapability::Reasoning, Arc::new(MockModel));
        
        let result = mesh.infer(&ModelCapability::Reasoning, json!({}));
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_default_fallback() {
        let mut mesh = ModelMesh::new();
        mesh.set_default(Arc::new(MockModel));
        
        let result = mesh.route(&ModelCapability::Summarization);
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_capability_from_str() {
        assert_eq!(ModelCapability::from_str("Reasoning"), Some(ModelCapability::Reasoning));
        assert_eq!(ModelCapability::from_str("IntentDetection"), Some(ModelCapability::IntentDetection));
        assert_eq!(ModelCapability::from_str("Unknown"), None);
    }
    
    #[test]
    fn test_permission_denied() {
        let permissions = PermissionsConfig {
            allow_reasoning: true,
            allow_summarization: false,
            allow_classification: true,
            allow_intent: false,
            allow_embedding: true,
        };
        
        let mut mesh = ModelMesh::new().with_permissions(permissions);
        mesh.register(ModelCapability::Summarization, Arc::new(MockModel));
        
        // Should fail due to permissions
        let result = mesh.infer(&ModelCapability::Summarization, json!({}));
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not permitted"));
    }
    
    #[test]
    fn test_permission_allowed() {
        let permissions = PermissionsConfig {
            allow_reasoning: true,
            allow_summarization: true,
            allow_classification: true,
            allow_intent: false,
            allow_embedding: true,
        };
        
        let mut mesh = ModelMesh::new().with_permissions(permissions);
        mesh.register(ModelCapability::Reasoning, Arc::new(MockModel));
        
        let result = mesh.infer(&ModelCapability::Reasoning, json!({}));
        assert!(result.is_ok());
    }
}
