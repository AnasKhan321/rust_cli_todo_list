# ClappyTool

A command-line TODO application built with Rust that uses Redis for data persistence.

## Features

- **Create** - Add new todos
- **Read** - List all todos
- **Update** - Modify existing todos
- **Delete** - Remove todos by ID

## Requirements

- Rust (edition 2024)
- Redis server running locally

## Installation

```bash
cargo build --release
```

## Usage

### Create a todo
```bash
cargo run -- --write true --id 1 --work "Complete project"
```

### Read all todos
```bash
cargo run -- --read true
```

### Update a todo
```bash
cargo run -- --update true --id 1 --work "Updated task" --isdone true
```

### Delete a todo
```bash
cargo run -- --delete true --id 1
```

## Dependencies

- `clap` - CLI argument parsing
- `redis` - Redis client with TLS support
- `serde` / `serde_json` - JSON serialization

