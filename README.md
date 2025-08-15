# 🌐 DNS Server in Rust

A simple, fast, and lightweight DNS server implementation written in Rust using the `trust-dns-server` library.

## 📋 Table of Contents

- [✨ Features](#-features)
- [🚀 Quick Start](#-quick-start)
- [📦 Installation](#-installation)
- [⚙️ Configuration](#️-configuration)
- [🔧 Usage](#-usage)
- [🏗️ Architecture](#️-architecture)
- [🧪 Testing](#-testing)
- [📚 API Documentation](#-api-documentation)
- [🤝 Contributing](#-contributing)
- [📄 License](#-license)

## ✨ Features

- 🎯 **Simple DNS Resolution**: Handles basic A record queries
- ⚡ **Asynchronous**: Built with Tokio for high-performance async operations
- 🛡️ **Memory-Safe**: Written in Rust for memory safety and performance
- 🏠 **In-Memory Storage**: Fast in-memory authority for DNS records
- 🌍 **IPv4 Support**: Currently supports IPv4 A record resolution
- 🔧 **Configurable**: Easy to modify and extend for custom needs

## 🚀 Quick Start

Get the DNS server up and running in minutes:

```bash
# Clone the repository
git clone https://github.com/mishraji874/DNS-Server-in-Rust.git
cd DNS-Server-in-Rust

# Build and run
cargo run
```

The server will start on `127.0.0.1:3000` by default.

## 📦 Installation

### Prerequisites

- 🦀 **Rust** (version 1.70 or higher)
- 📦 **Cargo** (comes with Rust)

### Building from Source

```bash
# Clone the repository
git clone https://github.com/mishraji874/DNS-Server-in-Rust.git
cd DNS-Server-in-Rust

# Build the project
cargo build --release

# Run the executable
./target/release/dns-server
```

## ⚙️ Configuration

The DNS server is currently configured with the following defaults:

- **Address**: `127.0.0.1:3000`
- **Zone**: `example.com`
- **Record Type**: A record
- **IP Address**: `127.0.0.1`
- **TTL**: 3600 seconds

### 🔧 Customizing Configuration

To modify the configuration, edit the `src/main.rs` file:

```rust
// Change the server address
let addr = "0.0.0.0:3000".parse::<SocketAddr>().unwrap();

// Modify the zone name
let origin = Name::from_str("yourdomain.com").unwrap();

// Update the A record IP
let record = Record::from_rdata(
    Name::from_str("yourdomain.com").unwrap(),
    3600,  // TTL
    RData::A([192, 168, 1, 1].into())  // IP address
);
```

## 🔧 Usage

### Starting the Server

```bash
cargo run
```

### Testing DNS Resolution

You can test the DNS server using various tools:

#### Using `dig`:
```bash
dig @127.0.0.1 -p 3000 example.com A
```

#### Using `nslookup`:
```bash
nslookup example.com 127.0.0.1
```

#### Using `host`:
```bash
host example.com 127.0.0.1
```

## 🏗️ Architecture

The DNS server is built with a modular architecture:

```
┌─────────────────┐
│   UDP Socket    │  ← Listens on port 5353
└─────────┬───────┘
          │
┌─────────▼───────┐
│  ServerFuture   │  ← Handles incoming requests
└─────────┬───────┘
          │
┌─────────▼───────┐
│    Catalog      │  ← Routes queries to authorities
└─────────┬───────┘
          │
┌─────────▼───────┐
│ InMemoryAuthority│ ← Stores DNS records in memory
└─────────────────┘
```

### 📁 Project Structure

```
dns-server/
├── 📄 Cargo.toml          # Dependencies and project metadata
├── 📄 README.md           # Project documentation
└── src/
    └── 📄 main.rs         # Main server implementation
    └── 📄 lib.rs          # Default server implementation
└── src/
    └── 📄 integration_tests.rs     # Integration tests for the DNS server
```

### 🔍 Key Components

- **ServerFuture**: Manages the DNS server lifecycle and request handling
- **Catalog**: Routes DNS queries to appropriate authorities
- **InMemoryAuthority**: Stores and serves DNS records from memory
- **UDP Socket**: Handles network communication

## 🧪 Testing

This DNS server includes a comprehensive test suite with **26 test cases** covering unit tests, integration tests, performance tests, and edge cases.

### 📊 Test Coverage

- ✅ **Unit Tests**: 14 tests
- ✅ **Integration Tests**: 12 tests
- ✅ **Total**: 26 tests with 100% pass rate
- 🎯 **Areas Covered**: DNS operations, concurrency, error handling, performance, networking

### 🚀 Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run only unit tests
cargo test --bin dns-server

# Run only integration tests
cargo test --test integration_tests

# Run tests with timing information
cargo test -- --nocapture --test-threads=1
```

### 📋 Test Categories

#### 🏗️ Unit Tests (`src/main.rs`)

**DNS Zone Management:**
- `test_create_dns_zone` - Validates DNS zone creation with proper origin and zone type
- `test_create_dns_zone_contains_a_record` - Ensures A records are properly added to zones
- `test_zone_type_variants` - Tests Primary and Secondary zone type handling

**Server Components:**
- `test_catalog_creation` - Validates DNS catalog initialization and zone insertion
- `test_server_future_creation` - Tests ServerFuture component setup

**Network Operations:**
- `test_socket_address_parsing` - Valid IPv4/IPv6 socket address parsing
- `test_invalid_socket_address` - Error handling for malformed addresses

**DNS Record Operations:**
- `test_record_creation` - DNS record creation with proper name, TTL, and IP data
- `test_record_ttl_values` - TTL validation across different time ranges (1s to 1 week)
- `test_different_ip_addresses` - A record creation with various IP addresses
- `test_multiple_records_in_authority` - Multi-record zone management

**Name Resolution:**
- `test_name_parsing` - Domain name parsing and FQDN handling
- `test_invalid_name_parsing` - Error handling for invalid domain names

**Concurrency:**
- `test_concurrent_authority_access` - Thread-safe DNS authority access patterns

#### 🔗 Integration Tests (`tests/integration_tests.rs`)

**Full Server Integration:**
- `test_server_startup_and_shutdown` - Complete server component integration and socket binding
- `test_create_custom_dns_zone` - Custom DNS zone creation with specified domains and IPs
- `test_create_custom_dns_zone_invalid_name` - Error handling for invalid zone names

**Advanced DNS Operations:**
- `test_dns_record_types` - A record functionality across multiple IP ranges
- `test_authority_with_multiple_domains` - Multi-subdomain zone management (www, mail, ftp, api)
- `test_catalog_multiple_zones` - Multiple DNS zone catalog management

**Performance & Load Testing:**
- `test_memory_efficiency` - Large-scale testing with 1,000 DNS records
- `test_high_concurrency_access` - High-load testing with 100 concurrent threads
- `test_concurrent_zone_creation` - Concurrent DNS zone creation safety

**Network & Address Validation:**
- `test_socket_address_variants` - IPv4/IPv6 address parsing validation
- `test_record_ttl_boundaries` - TTL edge cases (0 to max i32 values)
- `test_error_handling_invalid_names` - Comprehensive domain name validation

### 🎯 Test Scenarios

**Basic Functionality:**
```bash
# Tests basic DNS zone creation and record management
cargo test test_create_dns_zone
cargo test test_record_creation
```

**Performance Testing:**
```bash
# Tests memory efficiency with 1,000 records
cargo test test_memory_efficiency

# Tests 100 concurrent thread access
cargo test test_high_concurrency_access
```

**Error Handling:**
```bash
# Tests invalid inputs and error scenarios
cargo test test_invalid_socket_address
cargo test test_error_handling_invalid_names
```

**Network Operations:**
```bash
# Tests socket binding and address parsing
cargo test test_socket_address_variants
cargo test test_server_startup_and_shutdown
```

### 📈 Performance Benchmarks

Our test suite validates performance under various conditions:

- **Memory Efficiency**: Handles 1,000+ DNS records without degradation
- **Concurrency**: Supports 100+ simultaneous thread operations
- **Zone Creation**: Creates 10 zones concurrently within 5-second timeout
- **Address Parsing**: Validates IPv4, IPv6, and edge case addresses

### 🔍 Test Details

#### High-Performance Tests

**`test_memory_efficiency`**
- Creates 1,000 unique DNS records
- Tests memory usage patterns
- Validates authority integrity with large datasets

**`test_high_concurrency_access`**
- Spawns 100 concurrent tasks
- Tests thread-safe authority access
- Includes timeout protection (10-second limit)

#### Edge Case Coverage

**Address Validation:**
- Valid: `127.0.0.1:53`, `[::1]:53`, `0.0.0.0:53`
- Invalid: `256.256.256.256:53`, `127.0.0.1:99999`

**Domain Name Testing:**
- Valid: `example.com`, `sub.domain.com`, root domain `.`
- Invalid: Names with null bytes, malformed formats

**TTL Boundary Testing:**
- Range: 0 seconds to 2,147,483,647 seconds (max i32)
- Common values: 1s, 1m, 1h, 1d, 1w

### 🐛 Debugging Tests

```bash
# Run tests with detailed output
RUST_BACKTRACE=1 cargo test

# Run specific test with output
cargo test test_high_concurrency_access -- --nocapture

# Run tests in single thread for debugging
cargo test -- --test-threads=1
```

### 📊 Test Results

All tests consistently pass with the following metrics:
- **Unit Tests**: ✅ 14/14 passing
- **Integration Tests**: ✅ 12/12 passing
- **Build Time**: ~1-2 seconds
- **Test Execution**: <100ms total
- **Memory Usage**: Efficient with large datasets

### Manual Testing

1. **Start the server**:
   ```bash
   cargo run
   ```

2. **Test with dig**:
   ```bash
   dig @127.0.0.1 -p 3000 example.com A
   ```

3. **Expected output**:
   ```
   ;; ANSWER SECTION:
   example.com.		3600	IN	A	127.0.0.1
   ```

4. **Performance testing**:
   ```bash
   # Test concurrent requests
   for i in {1..10}; do dig @127.0.0.1 -p 3000 example.com A & done
   wait
   ```

## 📚 API Documentation

Generate and view the API documentation:

```bash
cargo doc --open
```

## 🛠️ Development

### Adding New Record Types

To add support for additional DNS record types:

1. Import the required record type:
   ```rust
   use trust_dns_server::proto::rr::{RData, RecordType};
   ```

2. Create the record:
   ```rust
   // For AAAA record (IPv6)
   let record = Record::from_rdata(
       name,
       ttl,
       RData::AAAA([0x2001, 0x0db8, 0x85a3, 0x0000, 0x0000, 0x8a2e, 0x0370, 0x7334].into())
   );

   // For MX record
   let record = Record::from_rdata(
       name,
       ttl,
       RData::MX(MX::new(10, Name::from_str("mail.example.com").unwrap()))
   );
   ```

### Debug Mode

Run with debug logging:

```bash
RUST_LOG=debug cargo run
```

## 🤝 Contributing

We welcome contributions! Here's how you can help:

1. 🍴 **Fork** the repository
2. 🌟 **Create** a feature branch (`git checkout -b feature/amazing-feature`)
3. 📝 **Commit** your changes (`git commit -m 'Add some amazing feature'`)
4. 📤 **Push** to the branch (`git push origin feature/amazing-feature`)
5. 🔄 **Open** a Pull Request

### 📋 Development Guidelines

- Follow Rust naming conventions
- Add tests for new features
- Update documentation as needed
- Ensure code passes `cargo clippy`

## 🐛 Troubleshooting

### Common Issues

#### Permission Denied (Port 53)
If you want to run on port 53, you may need sudo privileges:
```bash
sudo cargo run
```

#### Port Already in Use
Change the port in `main.rs`:
```rust
let addr = "127.0.0.1:8853".parse::<SocketAddr>().unwrap();
```

#### Dependencies Not Found
Update dependencies:
```bash
cargo update
```

## 📊 Performance

The server is designed for high performance:

- **Async I/O**: Non-blocking request handling
- **Memory Storage**: Fast in-memory record lookup
- **Rust Performance**: Zero-cost abstractions and memory safety

## 🔮 Future Enhancements

- [ ] 📋 Configuration file support
- [ ] 🌐 Support for more record types (AAAA, MX, CNAME, TXT)
- [ ] 💾 Persistent storage options
- [ ] 🔒 DNSSEC support
- [ ] 📊 Metrics and monitoring
- [ ] 🌍 IPv6 support
- [ ] ⚖️ Load balancing for multiple backends

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- 🦀 [Trust-DNS](https://github.com/hickory-dns/hickory-dns) - The excellent DNS library for Rust
- 🔄 [Tokio](https://tokio.rs/) - Asynchronous runtime for Rust
- 🌟 The Rust community for amazing tools and libraries

---

<div align="center">
Made with ❤️ and 🦀 Rust

⭐ Star this repository if you found it helpful!
</div>
