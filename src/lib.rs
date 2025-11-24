//! # Consistent Hashing Implementation
//!
//! This crate provides a practical implementation of the consistent hashing algorithm,
//! a distributed hashing technique that minimizes key redistribution when nodes are
//! added or removed from a distributed system.
//!
//! ## Overview
//!
//! Consistent hashing is widely used in distributed systems such as:
//! - Distributed caches (Memcached, Redis clusters)
//! - Load balancers
//! - Distributed databases (Cassandra, DynamoDB)
//! - Content Delivery Networks (CDNs)
//!
//! ## Key Features
//!
//! - **Minimal Redistribution**: Only K/n keys need to be remapped on average when
//!   adding or removing nodes (where K is total keys and n is number of nodes)
//! - **Virtual Nodes**: Uses virtual nodes to improve key distribution balance
//! - **Efficient Lookup**: O(log N) lookup time using binary search on the hash ring
//!
//! ## Algorithm Concept
//!
//! The consistent hashing algorithm works by:
//! 1. Mapping both nodes and keys onto a hash ring (0 to 2^32-1 or similar range)
//! 2. Assigning each key to the first node encountered when moving clockwise on the ring
//! 3. Using virtual nodes (replicas) to improve load distribution
//!
//! ## Quick Start
//!
//! ```rust
//! use consistent_hashing::ConsistentHashRing;
//!
//! // Create a new hash ring with 150 virtual nodes per physical node
//! let mut ring = ConsistentHashRing::new(150);
//!
//! // Add some nodes
//! ring.add_node("server1.example.com");
//! ring.add_node("server2.example.com");
//! ring.add_node("server3.example.com");
//!
//! // Find which node should handle a key
//! if let Some(node) = ring.get_node("user:12345") {
//!     println!("Key 'user:12345' maps to: {}", node);
//! }
//!
//! // Remove a node - only keys from this node will be redistributed
//! ring.remove_node("server2.example.com");
//! ```
//!
//! ## Examples
//!
//! See the `examples/` directory for more practical use cases:
//! - `cli_demo.rs` - Interactive CLI demonstration
//! - `load_balancer.rs` - Simulated load balancer
//! - `cache_distribution.rs` - Distributed cache simulation
//!
//! ## Author
//!
//! **Jasper**
//! - GitHub: [thovagaushop](https://github.com/thovagaushop)
//! - Blog: https://jasperisme.hashnode.dev/

use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
};

const MAX_RING_SLOT: u64 = u32::MAX as u64;

/// A consistent hash ring implementation that maps keys to nodes.
///
/// This structure maintains a sorted ring of hash values, where each hash value
/// corresponds to a virtual node (replica) of a physical node. Keys are mapped
/// to nodes by finding the first virtual node with a hash value greater than or
/// equal to the key's hash.
///
/// # Examples
///
/// ```
/// use consistent_hashing::ConsistentHashRing;
///
/// let mut ring = ConsistentHashRing::new(100);
/// ring.add_node("node1");
/// ring.add_node("node2");
///
/// // Keys will be distributed across the nodes
/// let node = ring.get_node("some_key");
/// assert!(node.is_some());
/// ```
#[derive(Debug, Clone)]
pub struct ConsistentHashRing {
    /// The hash ring storing virtual node positions
    ring: BTreeMap<u32, String>,
    /// Hash function used for mapping keys and nodes
    hash_fn: fn(&str) -> u32,
    /// Number of virtual nodes (replicas) per physical node
    replicas: usize,
}

impl ConsistentHashRing {
    /// Creates a new consistent hash ring with the specified number of virtual nodes.
    ///
    /// # Arguments
    ///
    /// * `replicas` - Number of virtual nodes to create for each physical node.
    ///   Higher values provide better distribution but use more memory.
    ///   Typical values range from 100-500.
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// // Create a ring with 150 virtual nodes per physical node
    /// let ring = ConsistentHashRing::new(150);
    /// ```
    pub fn new(replicas: usize) -> Self {
        ConsistentHashRing {
            ring: BTreeMap::new(),
            hash_fn: ConsistentHashRing::default_hash_fn,
            replicas,
        }
    }

    /// Creates a new consistent hash ring with a custom hash function.
    ///
    /// # Arguments
    ///
    /// * `replicas` - Number of virtual nodes per physical node
    /// * `hash_fn` - Custom hash function that takes a string and returns a u32
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// fn my_hash(key: &str) -> u32 {
    ///     // Custom hash implementation
    ///     key.len() as u32
    /// }
    ///
    /// let ring = ConsistentHashRing::with_hash_fn(150, my_hash);
    /// ```
    pub fn with_hash_fn(replicas: usize, hash_fn: fn(&str) -> u32) -> Self {
        ConsistentHashRing {
            ring: BTreeMap::new(),
            hash_fn,
            replicas,
        }
    }

    /// Default hash function using Rust's DefaultHasher.
    fn default_hash_fn(key: &str) -> u32 {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() % MAX_RING_SLOT) as u32
    }

    /// Returns a reference to the internal ring structure.
    ///
    /// This is useful for debugging and visualization purposes.
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// let mut ring = ConsistentHashRing::new(3);
    /// ring.add_node("node1");
    ///
    /// // Get the ring structure
    /// let ring_map = ring.get_ring();
    /// assert_eq!(ring_map.len(), 3); // 3 virtual nodes
    /// ```
    pub fn get_ring(&self) -> &BTreeMap<u32, String> {
        &self.ring
    }

    /// Returns the number of virtual nodes (replicas) configured for this ring.
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// let ring = ConsistentHashRing::new(150);
    /// assert_eq!(ring.replicas(), 150);
    /// ```
    pub fn replicas(&self) -> usize {
        self.replicas
    }

    /// Returns the number of physical nodes in the ring.
    ///
    /// Note: This counts unique physical nodes, not virtual nodes.
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// let mut ring = ConsistentHashRing::new(100);
    /// ring.add_node("node1");
    /// ring.add_node("node2");
    ///
    /// assert_eq!(ring.node_count(), 2);
    /// ```
    pub fn node_count(&self) -> usize {
        let mut nodes: Vec<_> = self.ring.values().collect();
        nodes.sort();
        nodes.dedup();
        nodes.len()
    }

    /// Adds a physical node to the hash ring.
    ///
    /// This creates `replicas` number of virtual nodes for the physical node,
    /// distributed around the ring using the hash function.
    ///
    /// # Arguments
    ///
    /// * `node` - The identifier for the physical node (e.g., "server1.example.com")
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// let mut ring = ConsistentHashRing::new(100);
    /// ring.add_node("server1.example.com");
    /// ring.add_node("server2.example.com");
    /// ```
    pub fn add_node(&mut self, node: &str) {
        for i in 0..self.replicas {
            let virtual_key = format!("{}#{}", node, i);
            let hash_key = (self.hash_fn)(&virtual_key);
            self.ring.insert(hash_key, node.to_string());
        }
    }

    /// Finds the node responsible for a given key.
    ///
    /// Returns the physical node that should handle the key, or `None` if the ring is empty.
    /// The lookup time is O(log N) where N is the total number of virtual nodes.
    ///
    /// # Arguments
    ///
    /// * `key` - The key to look up (e.g., "user:12345", "session:abc")
    ///
    /// # Returns
    ///
    /// * `Some(String)` - The physical node identifier
    /// * `None` - If the ring contains no nodes
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// let mut ring = ConsistentHashRing::new(100);
    /// ring.add_node("server1");
    /// ring.add_node("server2");
    ///
    /// match ring.get_node("user:12345") {
    ///     Some(node) => println!("Route to: {}", node),
    ///     None => println!("No nodes available"),
    /// }
    /// ```
    pub fn get_node(&self, key: &str) -> Option<String> {
        if self.ring.is_empty() {
            return None;
        }

        let hash_key = (self.hash_fn)(key);

        // Find the first node with hash >= key's hash (clockwise on ring)
        self.ring
            .range(hash_key..)
            .next()
            .map(|(_, node)| node.clone())
            .or_else(|| {
                // Wrap around to the first node if no node found
                self.ring.values().next().cloned()
            })
    }

    /// Removes a physical node from the hash ring.
    ///
    /// This removes all virtual nodes associated with the physical node.
    /// Keys previously mapped to this node will be redistributed to other nodes.
    ///
    /// # Arguments
    ///
    /// * `node` - The identifier of the physical node to remove
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// let mut ring = ConsistentHashRing::new(100);
    /// ring.add_node("server1");
    /// ring.add_node("server2");
    ///
    /// // Remove a node
    /// ring.remove_node("server1");
    ///
    /// // All keys are now handled by server2
    /// assert_eq!(ring.get_node("any_key"), Some("server2".to_string()));
    /// ```
    pub fn remove_node(&mut self, node: &str) {
        for i in 0..self.replicas {
            let virtual_key = format!("{}#{}", node, i);
            let hash_key = (self.hash_fn)(&virtual_key);
            self.ring.remove(&hash_key);
        }
    }

    /// Checks if the ring contains any nodes.
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// let mut ring = ConsistentHashRing::new(100);
    /// assert!(ring.is_empty());
    ///
    /// ring.add_node("server1");
    /// assert!(!ring.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    /// Returns the total number of virtual nodes in the ring.
    ///
    /// # Examples
    ///
    /// ```
    /// use consistent_hashing::ConsistentHashRing;
    ///
    /// let mut ring = ConsistentHashRing::new(100);
    /// ring.add_node("server1");
    /// ring.add_node("server2");
    ///
    /// assert_eq!(ring.len(), 200); // 2 nodes * 100 replicas
    /// ```
    pub fn len(&self) -> usize {
        self.ring.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_ring_is_empty() {
        let ring = ConsistentHashRing::new(100);
        assert!(ring.is_empty());
        assert_eq!(ring.len(), 0);
        assert_eq!(ring.node_count(), 0);
    }

    #[test]
    fn test_add_node() {
        let mut ring = ConsistentHashRing::new(100);
        ring.add_node("node1");

        assert!(!ring.is_empty());
        assert_eq!(ring.len(), 100); // 100 virtual nodes
        assert_eq!(ring.node_count(), 1);
    }

    #[test]
    fn test_add_multiple_nodes() {
        let mut ring = ConsistentHashRing::new(50);
        ring.add_node("node1");
        ring.add_node("node2");
        ring.add_node("node3");

        assert_eq!(ring.len(), 150); // 3 nodes * 50 replicas
        assert_eq!(ring.node_count(), 3);
    }

    #[test]
    fn test_get_node_empty_ring() {
        let ring = ConsistentHashRing::new(100);
        assert_eq!(ring.get_node("any_key"), None);
    }

    #[test]
    fn test_get_node_single_node() {
        let mut ring = ConsistentHashRing::new(100);
        ring.add_node("node1");

        let result = ring.get_node("test_key");
        assert_eq!(result, Some("node1".to_string()));
    }

    #[test]
    fn test_get_node_multiple_nodes() {
        let mut ring = ConsistentHashRing::new(100);
        ring.add_node("node1");
        ring.add_node("node2");
        ring.add_node("node3");

        // Same key should always return same node
        let node1 = ring.get_node("test_key");
        let node2 = ring.get_node("test_key");
        assert_eq!(node1, node2);
        assert!(node1.is_some());
    }

    #[test]
    fn test_remove_node() {
        let mut ring = ConsistentHashRing::new(50);
        ring.add_node("node1");
        ring.add_node("node2");

        assert_eq!(ring.len(), 100);
        assert_eq!(ring.node_count(), 2);

        ring.remove_node("node1");

        assert_eq!(ring.len(), 50);
        assert_eq!(ring.node_count(), 1);
    }

    #[test]
    fn test_key_redistribution_minimal() {
        let mut ring = ConsistentHashRing::new(100);
        ring.add_node("node1");
        ring.add_node("node2");
        ring.add_node("node3");

        // Track where keys are mapped before removal
        let keys: Vec<String> = (0..1000).map(|i| format!("key_{}", i)).collect();
        let mappings_before: Vec<_> = keys.iter()
            .map(|k| (k.clone(), ring.get_node(k)))
            .collect();

        // Remove one node
        ring.remove_node("node2");

        // Check how many keys were remapped
        let mut remapped = 0;
        for (key, old_node) in mappings_before {
            let new_node = ring.get_node(&key);
            if old_node != new_node {
                remapped += 1;
            }
        }

        // Only keys originally on node2 should be remapped
        // With 3 nodes, roughly 1/3 of keys should move
        let remap_ratio = remapped as f64 / keys.len() as f64;
        assert!(remap_ratio < 0.5, "Too many keys remapped: {}", remap_ratio);
    }

    #[test]
    fn test_distribution_balance() {
        let mut ring = ConsistentHashRing::new(150);
        ring.add_node("node1");
        ring.add_node("node2");
        ring.add_node("node3");

        let mut counts = std::collections::HashMap::new();

        // Map 10000 keys and count distribution
        for i in 0..10000 {
            let key = format!("key_{}", i);
            if let Some(node) = ring.get_node(&key) {
                *counts.entry(node).or_insert(0) += 1;
            }
        }

        // Each node should handle roughly 1/3 of keys (with some variance)
        let expected = 10000 / 3;
        for (node, count) in counts {
            let deviation = (count as f64 - expected as f64).abs() / expected as f64;
            assert!(deviation < 0.2, "Node {} has poor distribution: {} keys (expected ~{})",
                    node, count, expected);
        }
    }

    #[test]
    fn test_custom_hash_function() {
        fn simple_hash(key: &str) -> u32 {
            key.len() as u32
        }

        let mut ring = ConsistentHashRing::with_hash_fn(100, simple_hash);
        ring.add_node("node1");

        let node = ring.get_node("test");
        assert_eq!(node, Some("node1".to_string()));
    }
}
