use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

// ⚠️ STABLE API — DO NOT MODIFY WITHOUT VERSION BUMP
/// Agent state machine: Think → Act → Observe → Reflect → Stop
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AgentState {
    Thinking,
    Acting,
    Observing,
    Reflecting,
    Stopped,
}

/// A single step in the agent's execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStep {
    pub step_number: usize,
    pub state: AgentState,
    pub thought: Option<String>,
    pub action: Option<String>,
    pub observation: Option<String>,
    pub reflection: Option<Reflection>,
    pub timestamp: u64,
}

/// Reflection data (writes to memory, updates confidence)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reflection {
    pub insight: String,
    pub confidence_delta: f32,
    pub memory_update: Option<String>,
}

/// Minimal agent loop (no tools, no internet, no recursion)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub current_state: AgentState,
    pub steps: Vec<AgentStep>,
    pub max_steps: usize,
    pub goal: String,
    pub confidence: f32,
}

impl Agent {
    pub fn new(goal: &str) -> Self {
        Self {
            id: format!("agent_{}", uuid::Uuid::new_v4()),
            current_state: AgentState::Thinking,
            steps: Vec::new(),
            max_steps: 10,
            goal: goal.to_string(),
            confidence: 0.5, // Start at neutral confidence
        }
    }
    
    fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }
    
    /// Think: Analyze the goal and decide what to do
    pub fn think(&mut self, thought: &str) -> Result<()> {
        if self.current_state != AgentState::Thinking {
            anyhow::bail!("Cannot think in state {:?}", self.current_state);
        }
        
        self.steps.push(AgentStep {
            step_number: self.steps.len() + 1,
            state: AgentState::Thinking,
            thought: Some(thought.to_string()),
            action: None,
            observation: None,
            reflection: None,
            timestamp: Self::now(),
        });
        
        self.current_state = AgentState::Acting;
        Ok(())
    }
    
    /// Act: Perform an action based on thought
    pub fn act(&mut self, action: &str) -> Result<()> {
        if self.current_state != AgentState::Acting {
            anyhow::bail!("Cannot act in state {:?}", self.current_state);
        }
        
        self.steps.push(AgentStep {
            step_number: self.steps.len() + 1,
            state: AgentState::Acting,
            thought: None,
            action: Some(action.to_string()),
            observation: None,
            reflection: None,
            timestamp: Self::now(),
        });
        
        self.current_state = AgentState::Observing;
        Ok(())
    }
    
    /// Observe: Record the result of the action
    pub fn observe(&mut self, observation: &str) -> Result<()> {
        if self.current_state != AgentState::Observing {
            anyhow::bail!("Cannot observe in state {:?}", self.current_state);
        }
        
        self.steps.push(AgentStep {
            step_number: self.steps.len() + 1,
            state: AgentState::Observing,
            thought: None,
            action: None,
            observation: Some(observation.to_string()),
            reflection: None,
            timestamp: Self::now(),
        });
        
        self.current_state = AgentState::Reflecting;
        Ok(())
    }
    
    /// Reflect: Analyze what was learned, update confidence, write to memory
    /// This is how the agent "learns" via memory, NOT by changing weights
    pub fn reflect(&mut self, insight: &str, confidence_delta: f32, memory_update: Option<String>) -> Result<()> {
        if self.current_state != AgentState::Reflecting {
            anyhow::bail!("Cannot reflect in state {:?}", self.current_state);
        }
        
        // Update confidence (clamped to 0.0 - 1.0)
        self.confidence = (self.confidence + confidence_delta).max(0.0).min(1.0);
        
        let reflection = Reflection {
            insight: insight.to_string(),
            confidence_delta,
            memory_update: memory_update.clone(),
        };
        
        self.steps.push(AgentStep {
            step_number: self.steps.len() + 1,
            state: AgentState::Reflecting,
            thought: None,
            action: None,
            observation: None,
            reflection: Some(reflection),
            timestamp: Self::now(),
        });
        
        // Check if we should stop or continue
        if self.steps.len() >= self.max_steps * 4 {
            self.current_state = AgentState::Stopped;
        } else {
            self.current_state = AgentState::Thinking;
        }
        
        Ok(())
    }
    
    /// Stop: Explicitly end the agent loop
    pub fn stop(&mut self, final_thought: &str) -> Result<()> {
        self.steps.push(AgentStep {
            step_number: self.steps.len() + 1,
            state: AgentState::Stopped,
            thought: Some(final_thought.to_string()),
            action: None,
            observation: None,
            reflection: None,
            timestamp: Self::now(),
        });
        
        self.current_state = AgentState::Stopped;
        Ok(())
    }
    
    /// Check if agent is done
    pub fn is_done(&self) -> bool {
        self.current_state == AgentState::Stopped
    }
    
    /// Get execution summary
    pub fn summary(&self) -> String {
        format!(
            "Agent {} completed {} steps for goal: '{}' (confidence: {:.2})",
            self.id,
            self.steps.len(),
            self.goal,
            self.confidence
        )
    }
    
    /// Get all memory updates from reflections
    pub fn memory_updates(&self) -> Vec<String> {
        self.steps.iter()
            .filter_map(|s| s.reflection.as_ref())
            .filter_map(|r| r.memory_update.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_agent_lifecycle_with_reflection() {
        let mut agent = Agent::new("Test goal");
        assert_eq!(agent.current_state, AgentState::Thinking);
        
        agent.think("I need to analyze this").unwrap();
        assert_eq!(agent.current_state, AgentState::Acting);
        
        agent.act("Process the data").unwrap();
        assert_eq!(agent.current_state, AgentState::Observing);
        
        agent.observe("Data processed successfully").unwrap();
        assert_eq!(agent.current_state, AgentState::Reflecting);
        
        agent.reflect("This approach works well", 0.1, Some("learned: data processing is effective".to_string())).unwrap();
        assert_eq!(agent.current_state, AgentState::Thinking);
        assert!(agent.confidence > 0.5); // Confidence increased
        
        agent.stop("Goal achieved").unwrap();
        assert!(agent.is_done());
    }
    
    #[test]
    fn test_confidence_update() {
        let mut agent = Agent::new("Test");
        agent.think("Step 1").unwrap();
        agent.act("Step 2").unwrap();
        agent.observe("Step 3").unwrap();
        
        let initial_conf = agent.confidence;
        agent.reflect("positive learning", 0.2, None).unwrap();
        assert!(agent.confidence > initial_conf);
    }
    
    #[test]
    fn test_memory_updates() {
        let mut agent = Agent::new("Test");
        agent.think("t").unwrap();
        agent.act("a").unwrap();
        agent.observe("o").unwrap();
        agent.reflect("r", 0.0, Some("memory1".to_string())).unwrap();
        
        agent.think("t").unwrap();
        agent.act("a").unwrap();
        agent.observe("o").unwrap();
        agent.reflect("r", 0.0, Some("memory2".to_string())).unwrap();
        
        let updates = agent.memory_updates();
        assert_eq!(updates.len(), 2);
    }
    
    #[test]
    fn test_invalid_state_transition() {
        let mut agent = Agent::new("Test");
        assert!(agent.act("invalid").is_err());
        assert!(agent.reflect("invalid", 0.0, None).is_err());
    }
}
