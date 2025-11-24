# Consistent Hashing

A high-performance, production-ready Rust implementation of the **Consistent Hashing** algorithm, designed for building distributed systems that scale.

## 🎯 What is Consistent Hashing?

Consistent hashing is a distributed hashing technique that minimizes key redistribution when nodes are added or removed from a distributed system. Unlike traditional hashing (where adding/removing a node requires rehashing almost all keys), consistent hashing ensures that only **K/n** keys need to be remapped on average (where K is total keys and n is number of nodes).

### Visual Representation

```
        Hash Ring (0 to 2^32-1)

           node-2#0
              ↓
    node-1#2 ←  → node-3#1
         ↑           ↓
    node-3#0    node-1#0
         ↑           ↓
    node-2#1 →   ← node-2#2
              ↑
           node-1#1

Keys are mapped to the first node
encountered clockwise on the ring
```

## ✨ Features

- 🚀 **Fast O(log N) lookups** using binary search
- 🎯 **Balanced distribution** with virtual nodes (replicas)
- 📦 **Zero dependencies** - pure Rust implementation
- 🧪 **Thoroughly tested** with comprehensive test suite
- 📊 **Production-ready** with benchmarks and examples
- 🔧 **Easy to use** - simple, intuitive API
- 📚 **Well documented** with examples for common use cases

## 🚀 Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
consistent_hashing = "0.1.0"
```

### Basic Usage

```rust
use consistent_hashing::ConsistentHashRing;

// Create a hash ring with 150 virtual nodes per physical node
let mut ring = ConsistentHashRing::new(150);

// Add some nodes (servers, cache instances, etc.)
ring.add_node("server-1.example.com");
ring.add_node("server-2.example.com");
ring.add_node("server-3.example.com");

// Find which node should handle a key
match ring.get_node("user:12345") {
    Some(node) => println!("Route to: {}", node),
    None => println!("No nodes available"),
}

// Remove a node (e.g., server failure)
ring.remove_node("server-2.example.com");

// Keys are automatically redistributed to remaining nodes
// Only keys from server-2 are remapped - others stay unchanged!
```

## 📖 Use Cases

Consistent hashing is used in many real-world distributed systems:

### 1. **Distributed Caches**

- Memcached
- Redis Cluster
- Amazon ElastiCache

```rust
let mut cache_ring = ConsistentHashRing::new(150);
cache_ring.add_node("cache-1:11211");
cache_ring.add_node("cache-2:11211");

let cache_node = cache_ring.get_node("session:abc123").unwrap();
// Connect to cache_node and store the session
```

### 2. **Load Balancers**

- Distribute requests across servers
- Maintain session affinity

```rust
let mut lb = ConsistentHashRing::new(100);
lb.add_node("web-1.example.com");
lb.add_node("web-2.example.com");

let server = lb.get_node(&request_id).unwrap();
// Forward request to server
```

### 3. **Distributed Databases**

- Cassandra
- Amazon DynamoDB
- Riak

### 4. **Content Delivery Networks (CDNs)**

- Route users to nearest edge server
- Distribute content across regions

## 🎮 Examples

This crate includes several detailed examples:

### Run the Interactive CLI Demo

```bash
cargo run --example cli_demo
```

### Simulate a Load Balancer

```bash
cargo run --example load_balancer
```

### Distributed Cache Demo

```bash
cargo run --example cache_distribution
```

## 📊 Performance

Run benchmarks with:

```bash
cargo bench
```

Typical performance on modern hardware:

| Operation   | Nodes | Performance |
| ----------- | ----- | ----------- |
| Add Node    | 100   | ~2ms        |
| Lookup      | 100   | ~100ns      |
| Remove Node | 100   | ~2ms        |

Key observations:

- **O(log N) lookup time** - scales well with many nodes
- **150-200 replicas** provides good balance between distribution quality and performance
- **Minimal redistribution** - only ~25% of keys move when adding a node to 4-node cluster

## 🔧 Configuration

### Choosing the Number of Replicas

The number of replicas (virtual nodes) affects distribution quality:

- **Fewer replicas (50-100)**: Faster operations, less memory, potentially uneven distribution
- **More replicas (200-500)**: Better distribution, more memory, slightly slower operations
- **Recommended: 150-200** for most use cases

```rust
// For high-performance, less critical distribution
let ring = ConsistentHashRing::new(100);

// For balanced performance and distribution (recommended)
let ring = ConsistentHashRing::new(150);

// For maximum distribution quality
let ring = ConsistentHashRing::new(500);
```

### Custom Hash Function

```rust
fn my_hash_function(key: &str) -> u32 {
    // Your custom hash implementation
    // Must return consistent values for same input
    key.len() as u32 // Simple example
}

let ring = ConsistentHashRing::with_hash_fn(150, my_hash_function);
```

## 📚 API Documentation

### Main Methods

- `new(replicas: usize)` - Create a new hash ring
- `add_node(&mut self, node: &str)` - Add a physical node
- `remove_node(&mut self, node: &str)` - Remove a physical node
- `get_node(&self, key: &str)` - Find node for a key
- `node_count(&self)` - Get number of physical nodes
- `len(&self)` - Get total number of virtual nodes
- `is_empty(&self)` - Check if ring has any nodes

See [full API documentation](https://docs.rs/consistent_hashing) for more details.

## 🧪 Testing

Run tests:

```bash
cargo test
```

Run tests with output:

```bash
cargo test -- --nocapture
```

The test suite includes:

- Unit tests for core functionality
- Distribution quality tests
- Key redistribution tests
- Edge case handling

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

### Development

```bash
# Run tests
cargo test

# Run benchmarks
cargo bench

# Check code quality
cargo clippy

# Format code
cargo fmt

# Run all examples
cargo run --example cli_demo
cargo run --example load_balancer
cargo run --example cache_distribution
```

## 👨‍💻 Author

**Jasper**

- GitHub: [@fifteen1309](https://github.com/fifteen1309)
- Blog: [jasperisme.hashnode.dev](https://jasperisme.hashnode.dev/)

## 🙏 Acknowledgments

Consistent hashing was introduced in the paper ["Consistent Hashing and Random Trees: Distributed Caching Protocols for Relieving Hot Spots on the World Wide Web"](https://www.akamai.com/us/en/multimedia/documents/technical-publication/consistent-hashing-and-random-trees-distributed-caching-protocols-for-relieving-hot-spots-on-the-world-wide-web-technical-publication.pdf) by Karger et al. (1997).

## 📖 Further Reading

- [Consistent Hashing Wikipedia](https://en.wikipedia.org/wiki/Consistent_hashing)
- [Consistent Hashing Explained](https://www.toptal.com/big-data/consistent-hashing)
- [Amazon DynamoDB Paper](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf)

---

⭐ If you find this project useful, please consider giving it a star on GitHub!

