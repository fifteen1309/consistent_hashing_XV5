//! Interactive CLI demonstration of consistent hashing
//!
//! Run with: cargo run --example cli_demo

use consistent_hashing::ConsistentHashRing;
use std::io::{self, Write};

fn menu() {
    println!("\n=================MENU==================");
    println!("1. Add node");
    println!("2. Remove node");
    println!("3. Find node by key");
    println!("4. Show ring statistics");
    println!("5. List all nodes");
    println!("6. Exit");
    println!("======================================");
    print!("Enter your choice: ");
    io::stdout().flush().unwrap();
}

fn show_statistics(ring: &ConsistentHashRing) {
    println!("\n--- Ring Statistics ---");
    println!("Physical nodes: {}", ring.node_count());
    println!("Virtual nodes: {}", ring.len());
    println!("Replicas per node: {}", ring.replicas());

    if ring.is_empty() {
        println!("Ring is empty!");
        return;
    }

    // Show distribution
    let mut node_positions = std::collections::HashMap::new();
    for (pos, node) in ring.get_ring() {
        node_positions.entry(node.clone())
            .or_insert_with(Vec::new)
            .push(*pos);
    }

    println!("\nNode Distribution:");
    for (node, positions) in node_positions {
        println!("  {} - {} virtual nodes", node, positions.len());
    }
}

fn list_nodes(ring: &ConsistentHashRing) {
    if ring.is_empty() {
        println!("\nNo nodes in the ring.");
        return;
    }

    let mut nodes: Vec<_> = ring.get_ring().values().cloned().collect();
    nodes.sort();
    nodes.dedup();

    println!("\n--- Physical Nodes ---");
    for (i, node) in nodes.iter().enumerate() {
        println!("{}. {}", i + 1, node);
    }
}

fn handle_choice(choice: u32, ring: &mut ConsistentHashRing) -> bool {
    match choice {
        1 => {
            print!("\nEnter node name: ");
            io::stdout().flush().unwrap();
            let mut node_name = String::new();
            io::stdin().read_line(&mut node_name).unwrap();
            let node_name = node_name.trim();

            if node_name.is_empty() {
                println!("Node name cannot be empty!");
                return true;
            }

            ring.add_node(node_name);
            println!("✓ Node '{}' added successfully!", node_name);
        }
        2 => {
            print!("\nEnter node name to remove: ");
            io::stdout().flush().unwrap();
            let mut node_name = String::new();
            io::stdin().read_line(&mut node_name).unwrap();
            let node_name = node_name.trim();

            if node_name.is_empty() {
                println!("Node name cannot be empty!");
                return true;
            }

            ring.remove_node(node_name);
            println!("✓ Node '{}' removed successfully!", node_name);
        }
        3 => {
            print!("\nEnter key to lookup: ");
            io::stdout().flush().unwrap();
            let mut key = String::new();
            io::stdin().read_line(&mut key).unwrap();
            let key = key.trim();

            if key.is_empty() {
                println!("Key cannot be empty!");
                return true;
            }

            match ring.get_node(key) {
                Some(node) => {
                    println!("✓ Key '{}' maps to node: {}", key, node);
                }
                None => {
                    println!("✗ No node found for key '{}' (ring is empty)", key);
                }
            }
        }
        4 => {
            show_statistics(ring);
        }
        5 => {
            list_nodes(ring);
        }
        6 => {
            println!("\nGoodbye!");
            return false;
        }
        _ => {
            println!("\n✗ Invalid choice! Please enter 1-6.");
        }
    }
    true
}

fn main() {
    println!("╔══════════════════════════════════════════╗");
    println!("║   Consistent Hashing - CLI Demo         ║");
    println!("║   Interactive demonstration              ║");
    println!("╚══════════════════════════════════════════╝");

    // Create ring with 150 virtual nodes per physical node
    let mut ring = ConsistentHashRing::new(150);

    println!("\nInitializing with 3 demo nodes...");
    ring.add_node("server1.example.com");
    ring.add_node("server2.example.com");
    ring.add_node("server3.example.com");
    println!("✓ Demo nodes added!");

    loop {
        menu();

        let mut choice = String::new();
        if io::stdin().read_line(&mut choice).is_err() {
            println!("Error reading input!");
            continue;
        }

        let choice: u32 = match choice.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("\n✗ Please enter a valid number!");
                continue;
            }
        };

        if !handle_choice(choice, &mut ring) {
            break;
        }
    }
}
