# gRPC Rust Playground

A Rust project for gRPC with timeseries server and client implementations using Tonic.

## Project Structure

```
grpc-rust-playground/
├── Cargo.toml            # Workspace configuration
├── proto/
│   └── timeseries.proto  # Protocol buffer definitions
├── server/
│   ├── Cargo.toml
│   ├── build.rs          # Proto compilation for server
│   └── src/
│       └── main.rs       # Server implementation
└── client/
    ├── Cargo.toml
    ├── build.rs          # Proto compilation for client
    └── src/
        └── main.rs       # Client implementation
```

## Features

- **Timeseries Service**: Store and retrieve timeseries data with data points
- **PersistTimeseries RPC**: Persist timeseries data with name and data points
- **ReadTimeseries RPC**: Read stored timeseries data by name
- **Protocol Buffers**: Type-safe message definitions with Timestamp support
- **Async/Await**: Built on Tokio for async runtime
- **In-Memory Storage**: Server uses in-memory HashMap for data persistence

## Data Model

- **Timeseries**: Identified by a string name, contains multiple data points
- **DataPoint**: Contains a Value, Timestamp (google.protobuf.Timestamp), and Quality (int32)
- **Value**: Numeric value (double)

## Prerequisites

- Rust 1.75 or later
- Cargo
- Protocol Buffer Compiler (`protoc`)

## Building the Project

Build both server and client:

```bash
cargo build
```

## Running the Server

In one terminal:

```bash
cargo run --bin server
```

The server listenins on `[::1]:50051`.

## Running the Client

In another terminal:

```bash
cargo run --bin client
```

The client can:
1. Persist a timeseries named "temperature_sensor_1" with 3 data points
2. Read the timeseries back and display the data points
3. Attempt to read a non-existent timeseries (demonstrating error handling)

## Modifying the Protocol

1. Edit `proto/timeseries.proto` to add or modify service definitions
2. Rebuild the project - the `build.rs` scripts will automatically regenerate the Rust code

## Dependencies

- **tonic**: gRPC implementation for Rust
- **prost**: Protocol Buffers implementation
- **prost-types**: Protocol Buffers well-known types (Timestamp, etc.)
- **tokio**: Async runtime
- **tonic-build**: Compiles .proto files to Rust code at build time