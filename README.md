# Helix-MCP-RS

A high-performance Rust toolkit for building Model Context Protocol (MCP) servers. Designed for developers who need speed, safety, and reliability.

## Features

- **Type-Safe MCP**: Full Rust implementation of MCP specification
- **Built-in Servers**: Pre-built servers for GitHub, filesystem, PostgreSQL
- **Async/Await**: Built on tokio for maximum concurrency
- **TypeScript Bindings**: Generate TS types and client code
- **Zero-Copy**: Efficient serialization with minimal allocations

## Crates

- `helix-core`: Core MCP protocol implementation
- `helix-servers/github`: GitHub API MCP server
- `helix-servers/filesystem`: Filesystem operations MCP server
- `helix-servers/postgres`: PostgreSQL query MCP server

## Quick Start

```bash
# Build all crates
cargo build --release

# Run example server
cargo run --example github_server

# Generate TypeScript bindings
cargo run --bin helix-bindgen
```

## Examples

See the `examples/` directory for usage examples.

## License

MIT

