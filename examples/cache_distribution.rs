//! Distributed cache simulation using consistent hashing
//!
//! This example demonstrates how consistent hashing is used in distributed
//! caching systems like Memcached or Redis clusters.
//!
//! Run with: cargo run --example cache_distribution

use consistent_hashing::ConsistentHashRing;
use std::collections::HashMap;

#[derive(Debug)]
struct CacheNode {
    name: String,
    data: HashMap<String, String>,
    hits: usize,
    misses: usize,
}

impl CacheNode {
    fn new(name: String) -> Self {
        CacheNode {
            name,
            data: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    fn get(&mut self, key: &str) -> Option<String> {
        if let Some(value) = self.data.get(key) {
            self.hits += 1;
            Some(value.clone())
        } else {
            self.misses += 1;
            None
        }
    }

    fn set(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }

    fn size(&self) -> usize {
        self.data.len()
    }
}

struct DistributedCache {
    ring: ConsistentHashRing,
    nodes: HashMap<String, CacheNode>,
}

impl DistributedCache {
    fn new(replicas: usize) -> Self {
        DistributedCache {
            ring: ConsistentHashRing::new(replicas),
            nodes: HashMap::new(),
        }
    }

    fn add_node(&mut self, node_name: &str) {
        self.ring.add_node(node_name);
        self.nodes.insert(node_name.to_string(), CacheNode::new(node_name.to_string()));
        println!("✓ Added cache node: {}", node_name);
    }

    fn remove_node(&mut self, node_name: &str) {
        self.ring.remove_node(node_name);
        if let Some(node) = self.nodes.remove(node_name) {
            println!("✗ Removed cache node: {} ({} keys lost)", node_name, node.size());
        }
    }

    fn set(&mut self, key: &str, value: &str) {
        if let Some(node_name) = self.ring.get_node(key) {
            if let Some(node) = self.nodes.get_mut(&node_name) {
                node.set(key.to_string(), value.to_string());
            }
        }
    }

    fn get(&mut self, key: &str) -> Option<String> {
        if let Some(node_name) = self.ring.get_node(key) {
            if let Some(node) = self.nodes.get_mut(&node_name) {
                return node.get(key);
            }
        }
        None
    }

    fn print_stats(&self) {
        println!("\n╔══════════════════════════════════════════════════════╗");
        println!("║       Distributed Cache Statistics                  ║");
        println!("╚══════════════════════════════════════════════════════╝");

        let mut nodes: Vec<_> = self.nodes.values().collect();
        nodes.sort_by_key(|n| &n.name);

        let total_keys: usize = nodes.iter().map(|n| n.size()).sum();
        let total_hits: usize = nodes.iter().map(|n| n.hits).sum();
        let total_misses: usize = nodes.iter().map(|n| n.misses).sum();

        println!("\n{:<20} {:>10} {:>10} {:>10} {:>10}",
                 "Node", "Keys", "Hits", "Misses", "Hit Rate");
        println!("{}", "─".repeat(65));

        for node in nodes {
            let hit_rate = if node.hits + node.misses > 0 {
                (node.hits as f64 / (node.hits + node.misses) as f64) * 100.0
            } else {
                0.0
            };

            println!(
                "{:<20} {:>10} {:>10} {:>10} {:>9.1}%",
                node.name, node.size(), node.hits, node.misses, hit_rate
            );
        }

        println!("{}", "─".repeat(65));

        let overall_hit_rate = if total_hits + total_misses > 0 {
            (total_hits as f64 / (total_hits + total_misses) as f64) * 100.0
        } else {
            0.0
        };

        println!(
            "{:<20} {:>10} {:>10} {:>10} {:>9.1}%",
            "TOTAL", total_keys, total_hits, total_misses, overall_hit_rate
        );

        if !self.nodes.is_empty() {
            let avg_keys = total_keys as f64 / self.nodes.len() as f64;
            println!("\nAverage keys per node: {:.1}", avg_keys);
        }
    }

    fn check_distribution(&self) -> f64 {
        if self.nodes.is_empty() {
            return 0.0;
        }

        let sizes: Vec<usize> = self.nodes.values().map(|n| n.size()).collect();
        let total: usize = sizes.iter().sum();
        let avg = total as f64 / sizes.len() as f64;

        let variance: f64 = sizes.iter()
            .map(|&s| {
                let diff = s as f64 - avg;
                diff * diff
            })
            .sum::<f64>() / sizes.len() as f64;

        let std_dev = variance.sqrt();
        let coefficient_of_variation = if avg > 0.0 { std_dev / avg } else { 0.0 };

        coefficient_of_variation
    }
}

fn main() {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   Distributed Cache with Consistent Hashing         ║");
    println!("║   Demonstration                                      ║");
    println!("╚══════════════════════════════════════════════════════╝\n");

    let mut cache = DistributedCache::new(150);

    // Set up initial cache nodes
    println!("🚀 Setting up cache cluster...");
    cache.add_node("cache-node-1");
    cache.add_node("cache-node-2");
    cache.add_node("cache-node-3");

    // Populate cache with data
    println!("\n📝 Populating cache with data...");
    for i in 0..1000 {
        let key = format!("user:{}", i);
        let value = format!("data_{}", i);
        cache.set(&key, &value);
    }

    println!("✓ Cached 1000 items");
    cache.print_stats();

    // Simulate cache reads
    println!("\n\n🔍 Simulating 500 cache reads...");
    for i in 0..500 {
        let key = format!("user:{}", i);
        let _ = cache.get(&key);
    }

    cache.print_stats();

    let cv_before = cache.check_distribution();
    println!("\n📊 Distribution quality (CV): {:.3}", cv_before);
    println!("   (Lower is better, <0.1 is excellent)");

    // Scale up: Add a new cache node
    println!("\n\n📈 Scaling up: Adding new cache node...");
    cache.add_node("cache-node-4");

    println!("\n⚠️  Note: After adding a node, some keys are now on different nodes.");
    println!("   In a real system, you'd need to handle cache misses and repopulation.");

    // Simulate the rehashing effect
    println!("\n🔄 Checking key redistribution...");
    let mut moved = 0;
    let mut stayed = 0;

    for i in 0..1000 {
        let key = format!("user:{}", i);
        if cache.get(&key).is_some() {
            stayed += 1;
        } else {
            moved += 1;
        }
    }

    println!("   Keys still accessible: {}", stayed);
    println!("   Keys need repopulation: {}", moved);
    println!("   Redistribution ratio: {:.1}%", (moved as f64 / 1000.0) * 100.0);

    // Repopulate moved keys
    println!("\n♻️  Repopulating redistributed keys...");
    for i in 0..1000 {
        let key = format!("user:{}", i);
        let value = format!("data_{}", i);
        cache.set(&key, &value);
    }

    cache.print_stats();

    let cv_after = cache.check_distribution();
    println!("\n📊 Distribution quality after scaling (CV): {:.3}", cv_after);

    // Simulate node failure
    println!("\n\n⚠️  Simulating cache node failure...");
    cache.remove_node("cache-node-2");

    println!("\n🔄 Checking impact of node removal...");
    let mut accessible = 0;
    let mut lost = 0;

    for i in 0..1000 {
        let key = format!("user:{}", i);
        if cache.get(&key).is_some() {
            accessible += 1;
        } else {
            lost += 1;
        }
    }

    println!("   Keys still accessible: {}", accessible);
    println!("   Keys lost (need refresh): {}", lost);
    println!("   Loss ratio: {:.1}%", (lost as f64 / 1000.0) * 100.0);

    cache.print_stats();

    // Summary
    println!("\n\n📋 Key Takeaways:");
    println!("─────────────────────────────────────────────────────");
    println!("✓ Keys are distributed evenly across cache nodes");
    println!("✓ Adding a node redistributes only ~25% of keys (1/4 nodes)");
    println!("✓ Removing a node loses only its keys (~33% with 3 nodes)");
    println!("✓ Most keys stay on the same node during changes");
    println!("✓ This minimizes cache invalidation in distributed systems");
    println!("\nConsistent hashing makes distributed caches scalable and resilient!");
}
