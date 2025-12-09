use yrs::{Doc, Transact, GetString, Map};
use yrs::updates::decoder::Decode;
use yrs::updates::encoder::Encode;
use std::sync::{Arc, Mutex};
use serde::{Serialize, Deserialize};

/// Represents a complex "Thought" in the Agent's brain.
/// Instead of just text, we sync full structured data + simulated embeddings.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Thought {
    pub id: String,
    pub agent_id: String,
    pub content: String,
    pub confidence: f32,
    pub vector_embedding: Vec<f32>, // Simulated 384-dim embedding
    pub timestamp: u64,
}

pub struct AgentMemory {
    doc: Mutex<Doc>,
}

impl AgentMemory {
    pub fn new() -> Self {
        Self { doc: Mutex::new(Doc::new()) }
    }

    /// Writes a complex "Thought" structure to the shared CRDT Map.
    /// This proves we can sync complex JSON/Structs, not just text.
    pub fn log_thought(&self, thought: Thought) -> Vec<u8> {
        // Lock the local memory pointer (fast mutex) to open a transaction
        let doc = self.doc.lock().unwrap();
        let thoughts = doc.get_or_insert_map("neural_stream");
        let mut txn = doc.transact_mut();
        
        let json_str = serde_json::to_string(&thought).unwrap();
        
        // We insert the thought keyed by its ID into the distributed map
        thoughts.insert(&mut txn, thought.id.clone(), yrs::Any::from_json(&json_str).unwrap());
        
        txn.encode_update_v1()
    }

    pub fn read_stream_size(&self) -> u32 {
        let doc = self.doc.lock().unwrap();
        let thoughts = doc.get_or_insert_map("neural_stream");
        let txn = doc.transact();
        thoughts.len(&txn)
    }
}

pub struct Agent {
    id: String,
    memory: Arc<AgentMemory>,
}

impl Agent {
    pub fn new(id: &str, memory: Arc<AgentMemory>) -> Self {
        Self {
            id: id.to_string(),
            memory,
        }
    }

    /// Simulates a heavy cognitive load (Vector calculation) followed by a sync.
    pub async fn process_neural_task(&self, step: u32) {
        // Simulate "Thinking" (CPU bound work)
        let embedding = vec![0.001 * (step as f32); 384]; // Mock 384d vector
        
        let thought = Thought {
            id: format!("{}-{}", self.id, step),
            agent_id: self.id.clone(),
            content: format!("Analyzing architectural node #{}", step),
            confidence: 0.95,
            vector_embedding: embedding,
            timestamp: 1678900000 + step as u64,
        };

        self.memory.log_thought(thought);
    }
}
