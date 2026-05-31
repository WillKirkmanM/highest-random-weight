use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// A Highest Random Weight has ring.
pub struct HighestRandomWeight<N> {
    nodes: Vec<N>,
}

impl<N: Hash + Eq> HighestRandomWeight<N> {
    /// Creates a new, empty Rendezvous hash collection.
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    /// Adds a new node to the collection if it doesn't already exist.
    pub fn add_node(&mut self, node: N) {
        if !self.nodes.contains(&node) {
            self.nodes.push(node);
        }
    }

    /// Removes a node from the collection.
    pub fn remove_node(&mut self, node: &N) {
        self.nodes.retain(|n| n != node);
    }

    /// Returns the node responsible for the given key.
    /// Returns `None` if there are no nodes available.
    pub fn get_node<K: Hash>(&self, key: &K) -> Option<&N> {
        if self.nodes.is_empty() {
            return None;
        }

        // Find the node that yields the highest weight when hashed with the key.
        self.nodes
            .iter()
            .max_by_key(|node| self.compute_weight(key, node))
    }

    /// Computes the weight for a given key and node pair.
    fn compute_weight<K: Hash>(&self, key: &K, node: &N) -> u64 {
        let mut hasher = DefaultHasher::new();
        // Hash the key and the node together to create a deterministic weight
        key.hash(&mut hasher);
        node.hash(&mut hasher);
        hasher.finish()
    }
}

fn main() {
    let mut hrw = HighestRandomWeight::new();

    // 1. Add some initial servers
    hrw.add_node("Server-A");
    hrw.add_node("Server-B");
    hrw.add_node("Server-C");

    // 2. Define some data keys we need to store/route
    let keys = vec!["User_123", "User_456", "User_789", "User_999", "User_000"];

    println!("--- Initial Distribution ---");
    for key in &keys {
        if let Some(node) = hrw.get_node(key) {
            println!("Key {} is mapped to {}", key, node);
        }
    }

    // 3. Simulate a server crashing or being removed for maintenance
    println!("\n--- Server-B goes offline ---");
    hrw.remove_node(&"Server-B");

    for key in &keys {
        if let Some(node) = hrw.get_node(key) {
            println!("Key {} is now mapped to {}", key, node);
        }
    }
}
