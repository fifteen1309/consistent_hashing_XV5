//! Simple demo binary for consistent hashing
//!
//! For more detailed examples, see the examples/ directory:
//! - cargo run --example cli_demo
//! - cargo run --example load_balancer
//! - cargo run --example cache_distribution

use consistent_hashing::ConsistentHashRing;

fn main() {
    println!("╔══════════════════════════════════════════╗");
    println!("║   Consistent Hashing - Quick Demo       ║");
    println!("╚══════════════════════════════════════════╝\n");

    // Create a hash ring with 150 virtual nodes per physical node
    let mut ring = ConsistentHashRing::new(150);

    println!("📝 Adding servers to the ring...");
    ring.add_node("server-1.example.com");
    ring.add_node("server-2.example.com");
    ring.add_node("server-3.example.com");
    println!("   ✓ Added 3 servers\n");

    println!("🔍 Mapping keys to servers:");
    let test_keys = vec![
        "user:12345",
        "session:abc123",
        "product:789",
        "order:xyz",
        "cache:item-1",
    ];

    for key in &test_keys {
        if let Some(server) = ring.get_node(key) {
            println!("   {} → {}", key, server);
        }
    }

    println!("\n📊 Ring statistics:");
    println!("   Physical nodes: {}", ring.node_count());
    println!("   Virtual nodes: {}", ring.len());
    println!("   Replicas per node: {}", ring.replicas());

    println!("\n🔄 Simulating server failure...");
    ring.remove_node("server-2.example.com");
    println!("   ✗ Removed server-2.example.com");

    println!("\n🔍 Keys remapping after failure:");
    for key in &test_keys {
        if let Some(server) = ring.get_node(key) {
            println!("   {} → {}", key, server);
        }
    }

    println!("\n✅ Notice: Most keys stayed on their original server!");
    println!("   Only keys from server-2 were redistributed.\n");

    println!("💡 For interactive demos, run:");
    println!("   cargo run --example cli_demo");
    println!("   cargo run --example load_balancer");
    println!("   cargo run --example cache_distribution");
}
