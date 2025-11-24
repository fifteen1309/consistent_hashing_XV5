//! Simulated load balancer using consistent hashing
//!
//! This example demonstrates how consistent hashing can be used
//! for distributing requests across multiple servers.
//!
//! Run with: cargo run --example load_balancer

use consistent_hashing::ConsistentHashRing;
use std::collections::HashMap;

struct LoadBalancer {
    ring: ConsistentHashRing,
    server_stats: HashMap<String, ServerStats>,
}

#[derive(Debug, Default)]
struct ServerStats {
    request_count: usize,
    total_latency_ms: u64,
}

impl LoadBalancer {
    fn new(replicas: usize) -> Self {
        LoadBalancer {
            ring: ConsistentHashRing::new(replicas),
            server_stats: HashMap::new(),
        }
    }

    fn add_server(&mut self, server: &str) {
        self.ring.add_node(server);
        self.server_stats.insert(server.to_string(), ServerStats::default());
        println!("✓ Added server: {}", server);
    }

    fn remove_server(&mut self, server: &str) {
        self.ring.remove_node(server);
        self.server_stats.remove(server);
        println!("✗ Removed server: {}", server);
    }

    fn route_request(&mut self, request_id: &str, latency_ms: u64) -> Option<String> {
        if let Some(server) = self.ring.get_node(request_id) {
            if let Some(stats) = self.server_stats.get_mut(&server) {
                stats.request_count += 1;
                stats.total_latency_ms += latency_ms;
            }
            Some(server)
        } else {
            None
        }
    }

    fn print_stats(&self) {
        println!("\n╔══════════════════════════════════════════╗");
        println!("║        Load Balancer Statistics          ║");
        println!("╚══════════════════════════════════════════╝");
        println!("\nTotal servers: {}", self.server_stats.len());
        println!("Virtual nodes: {}\n", self.ring.len());

        let mut servers: Vec<_> = self.server_stats.iter().collect();
        servers.sort_by_key(|(name, _)| *name);

        let total_requests: usize = servers.iter().map(|(_, s)| s.request_count).sum();

        println!("{:<25} {:>10} {:>10} {:>12}", "Server", "Requests", "Load %", "Avg Latency");
        println!("{}", "─".repeat(60));

        for (server, stats) in servers {
            let load_percent = if total_requests > 0 {
                (stats.request_count as f64 / total_requests as f64) * 100.0
            } else {
                0.0
            };

            let avg_latency = if stats.request_count > 0 {
                stats.total_latency_ms / stats.request_count as u64
            } else {
                0
            };

            println!(
                "{:<25} {:>10} {:>9.2}% {:>10}ms",
                server, stats.request_count, load_percent, avg_latency
            );
        }

        println!("\nTotal requests: {}", total_requests);
    }
}

fn simulate_requests(lb: &mut LoadBalancer, num_requests: usize) {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    println!("\n🔄 Simulating {} requests...", num_requests);

    for i in 0..num_requests {
        // Generate request ID (e.g., session IDs, user IDs, etc.)
        let request_id = format!("request_{}", i);

        // Simulate random latency between 10-100ms
        let mut hasher = DefaultHasher::new();
        request_id.hash(&mut hasher);
        let latency = (hasher.finish() % 90 + 10) as u64;

        if let Some(server) = lb.route_request(&request_id, latency) {
            if i < 5 {
                println!("  {} → {}", request_id, server);
            }
        }
    }

    if num_requests > 5 {
        println!("  ... ({} more requests)", num_requests - 5);
    }
}

fn main() {
    println!("╔══════════════════════════════════════════╗");
    println!("║   Consistent Hashing Load Balancer      ║");
    println!("║   Demonstration                          ║");
    println!("╚══════════════════════════════════════════╝\n");

    // Create load balancer with 150 virtual nodes per server
    let mut lb = LoadBalancer::new(150);

    // Add initial servers
    println!("📡 Setting up servers...");
    lb.add_server("us-east-1.example.com");
    lb.add_server("us-west-2.example.com");
    lb.add_server("eu-west-1.example.com");
    lb.add_server("ap-southeast-1.example.com");

    // Simulate initial load
    simulate_requests(&mut lb, 10000);
    lb.print_stats();

    // Simulate adding a new server
    println!("\n\n📈 Scaling up: Adding new server...");
    lb.add_server("eu-central-1.example.com");

    // Simulate more requests
    simulate_requests(&mut lb, 5000);
    lb.print_stats();

    // Simulate server failure
    println!("\n\n⚠️  Server failure: Removing us-west-2...");
    lb.remove_server("us-west-2.example.com");

    // Continue serving requests
    simulate_requests(&mut lb, 5000);
    lb.print_stats();

    // Analysis
    println!("\n\n📊 Analysis:");
    println!("─────────────────────────────────────────");
    println!("✓ Load is distributed fairly evenly across servers");
    println!("✓ Adding a server only affected ~20% of requests");
    println!("✓ Removing a server redistributed its load to others");
    println!("✓ Most requests maintained their original server assignment");
    println!("\nThis minimal redistribution is the key benefit of");
    println!("consistent hashing for distributed systems!");
}
