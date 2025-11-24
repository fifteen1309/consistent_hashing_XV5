//! Benchmarks for consistent hashing operations
//!
//! Run with: cargo bench

use consistent_hashing::ConsistentHashRing;
use std::time::Instant;

fn benchmark_add_nodes(num_nodes: usize, replicas: usize) -> std::time::Duration {
    let mut ring = ConsistentHashRing::new(replicas);
    let start = Instant::now();

    for i in 0..num_nodes {
        ring.add_node(&format!("node-{}", i));
    }

    start.elapsed()
}

fn benchmark_lookups(ring: &ConsistentHashRing, num_lookups: usize) -> std::time::Duration {
    let start = Instant::now();

    for i in 0..num_lookups {
        let _ = ring.get_node(&format!("key-{}", i));
    }

    start.elapsed()
}

fn benchmark_remove_nodes(ring: &mut ConsistentHashRing, num_nodes: usize) -> std::time::Duration {
    let start = Instant::now();

    for i in 0..num_nodes {
        ring.remove_node(&format!("node-{}", i));
    }

    start.elapsed()
}

fn format_duration(duration: std::time::Duration) -> String {
    let micros = duration.as_micros();
    if micros < 1000 {
        format!("{}μs", micros)
    } else if micros < 1_000_000 {
        format!("{:.2}ms", micros as f64 / 1000.0)
    } else {
        format!("{:.2}s", micros as f64 / 1_000_000.0)
    }
}

fn main() {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║       Consistent Hashing - Benchmarks               ║");
    println!("╚══════════════════════════════════════════════════════╝\n");

    // Benchmark 1: Adding nodes
    println!("📊 Benchmark 1: Adding Nodes");
    println!("─────────────────────────────────────────────────────");

    for nodes in [10, 50, 100, 500] {
        let duration = benchmark_add_nodes(nodes, 150);
        let per_node = duration.as_micros() / nodes as u128;
        println!(
            "  {} nodes (150 replicas): {} ({} μs/node)",
            nodes,
            format_duration(duration),
            per_node
        );
    }

    // Benchmark 2: Key lookups
    println!("\n📊 Benchmark 2: Key Lookups (O(log N) complexity)");
    println!("─────────────────────────────────────────────────────");

    for nodes in [10, 50, 100, 500] {
        let mut ring = ConsistentHashRing::new(150);
        for i in 0..nodes {
            ring.add_node(&format!("node-{}", i));
        }

        let num_lookups = 100_000;
        let duration = benchmark_lookups(&ring, num_lookups);
        let per_lookup = duration.as_nanos() / num_lookups as u128;

        println!(
            "  {} nodes, {} lookups: {} ({} ns/lookup)",
            nodes,
            num_lookups,
            format_duration(duration),
            per_lookup
        );
    }

    // Benchmark 3: Removing nodes
    println!("\n📊 Benchmark 3: Removing Nodes");
    println!("─────────────────────────────────────────────────────");

    for nodes in [10, 50, 100, 500] {
        let mut ring = ConsistentHashRing::new(150);
        for i in 0..nodes {
            ring.add_node(&format!("node-{}", i));
        }

        let duration = benchmark_remove_nodes(&mut ring, nodes);
        let per_node = duration.as_micros() / nodes as u128;
        println!(
            "  {} nodes (150 replicas): {} ({} μs/node)",
            nodes,
            format_duration(duration),
            per_node
        );
    }

    // Benchmark 4: Replica count impact
    println!("\n📊 Benchmark 4: Impact of Replica Count");
    println!("─────────────────────────────────────────────────────");

    let nodes = 100;
    for replicas in [50, 100, 150, 200, 500] {
        let duration = benchmark_add_nodes(nodes, replicas);
        let mut ring = ConsistentHashRing::new(replicas);
        for i in 0..nodes {
            ring.add_node(&format!("node-{}", i));
        }

        let lookup_duration = benchmark_lookups(&ring, 10_000);
        let per_lookup = lookup_duration.as_nanos() / 10_000;

        println!(
            "  {} replicas: add={}, lookup={} ns",
            replicas,
            format_duration(duration),
            per_lookup
        );
    }

    // Benchmark 5: Distribution quality vs performance
    println!("\n📊 Benchmark 5: Distribution Quality");
    println!("─────────────────────────────────────────────────────");

    for replicas in [10, 50, 150, 500] {
        let mut ring = ConsistentHashRing::new(replicas);
        ring.add_node("node-1");
        ring.add_node("node-2");
        ring.add_node("node-3");

        let mut counts = std::collections::HashMap::new();
        for i in 0..10000 {
            if let Some(node) = ring.get_node(&format!("key-{}", i)) {
                *counts.entry(node).or_insert(0) += 1;
            }
        }

        let values: Vec<_> = counts.values().collect();
        let avg = 10000.0 / 3.0;
        let variance: f64 = values
            .iter()
            .map(|&&v| {
                let diff = v as f64 - avg;
                diff * diff
            })
            .sum::<f64>()
            / values.len() as f64;
        let std_dev = variance.sqrt();
        let cv = std_dev / avg;

        println!(
            "  {} replicas: CV={:.3} (distribution quality)",
            replicas, cv
        );
        for (node, count) in counts {
            let deviation = ((count as f64 - avg) / avg * 100.0).abs();
            println!("    {}: {} keys ({:+.1}% from average)", node, count,
                    if count as f64 > avg { deviation } else { -deviation });
        }
    }

    println!("\n✅ Benchmarks completed!");
    println!("\n📝 Key Observations:");
    println!("   • Lookups are O(log N), very fast even with many nodes");
    println!("   • More replicas = better distribution but slower operations");
    println!("   • 150-200 replicas is a good balance for most use cases");
    println!("   • CV (Coefficient of Variation) < 0.1 indicates good distribution");
}
