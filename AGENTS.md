# Repro — Agent Operating Guide

Reproducible container image builder and OCI tarball analyzer. A Rust CLI that
drives Docker Buildx or Podman+BuildKit to produce deterministic OCI tarballs
using `SOURCE_DATE_EPOCH` and `rewrite-timestamp=true`.

## Build, Lint, and Test Commands

### Quick Reference

```bash
cargo build              # Build binary
cargo clippy             # Lint
cargo test               # Test
cargo run -- build ...   # Run a reproducible build
cargo run -- analyze ... # Analyze an OCI tarball
```

### Running Individual Tests

#### Unit Tests

```bash
# Run all tests
cargo test

# Run a specific test function
cargo test test_function_name

# Run tests matching a pattern
cargo test pattern_to_match

# Run with nextest (faster, better output)
cargo nextest run
cargo nextest run test_function_name
```

#### Integration Tests

```bash
# Run tests in tests/ directory
cargo test --test '*'

# Run specific integration test
cargo test --test specific_test_file
```

## Code Style Guidelines

### Rust Version & Toolchain

- **Rust Version**: 1.96.0+ (or latest)
- **Edition**: 2024
- **Components**: rustfmt, clippy

### Formatting (rustfmt)

- **Line width**: 100 characters maximum (enforced by rustfmt.toml in workspace)
- **Use rustfmt defaults** for most decisions
- Consistency matters more than personal preferences

### Linting (clippy)

- **Strict linting**: `cargo clippy -- -D warnings`
- **Run after every change** to catch warnings early
- Fix warnings proactively before committing

### Naming Conventions

- **Structs/Enums**: PascalCase (`BuildParams`, `BuildStrategy`)
- **Functions/Methods/Variables**: snake_case (`new_temp_dir`, `resolve_cache_path`)
- **Constants**: SCREAMING_SNAKE_CASE (`DEFAULT_BUILDKIT_IMAGE`)
- **Modules**: snake_case (`builder`, `resolver`, `strategy`)
- **Files**: snake_case.rs (`lib.rs`, `builder.rs`)

### Imports & Dependencies

```rust
// Standard pattern - group by external crate, then std
use anyhow::Result;
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;
```

### Error Handling

- **Primary**: `anyhow::Result<T>` for errors
- **Avoid**: `unwrap()` and `expect()` in library code
- **Pattern**: Propagate errors up with `?` operator
- **Logging**: Use `tracing::*` for internal diagnostics

### Code Structure Patterns

#### CLI Applications (main.rs)

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "repro")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build a reproducible image
    Build(BuildArgs),
    /// Analyze an OCI tarball
    Analyze(AnalyzeArgs),
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Build(args) => { /* ... */ }
        Commands::Analyze(args) => { /* ... */ }
    }
}
```

#### Serialization

```rust
#[derive(Deserialize)]
struct BuildParams {
    image: String,
    context: String,
    dockerfile: Option<String>,
}

#[derive(Serialize)]
struct AnalysisResult {
    digest: String,
    layers: Vec<LayerInfo>,
}
```

### Testing Patterns

#### Test Organization

- **Unit tests**: In same file as implementation (`mod tests {}`)
- **Integration tests**: In `tests/` directory as separate files
- **Property-based tests**: Use `proptest` for OCI/tarball parsing

#### Common Test Patterns

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_name() {
        // Test implementation
    }
}
```

## Project Structure

### Single-Crate Layout

```text
repro/
├── src/
│   ├── main.rs           # CLI entry point (clap-derived)
│   ├── lib.rs            # Public library API
│   ├── builder/
│   │   ├── mod.rs        # Build orchestration
│   │   ├── config.rs     # BuildParams → Builder resolution
│   │   ├── resolver.rs   # Env var fallbacks
│   │   ├── strategy.rs   # Docker/Podman dispatch
│   │   └── runner.rs     # Command execution
│   ├── oci.rs            # OCI tarball parser
│   ├── display.rs        # User-facing output formatting
│   └── testutil.rs       # Test helpers (gated by testutil feature)
├── tests/                # Integration tests
├── fuzz/                 # Fuzzing targets
├── Cargo.toml
└── rustfmt.toml
```

### Module Organization

- **Builder**: Orchestration logic (`BuildParams` → validated `Builder`)
- **OCI**: Tarball parsing and digest verification
- **Display**: Output formatting (structured, JSON, human-readable)
- **Tests**: Roundtrip property tests; tarball malformation handling

## Key Design Details

### Build Parameters & Resolution

`BuildParams` (raw CLI input) is resolved into validated `Builder` config:

- `--dry` flag prints commands without executing (useful for debugging)
- Env vars (`REPRO_RUNTIME`, `REPRO_DATETIME`, `REPRO_SOURCE_DATE_EPOCH`,
  `REPRO_CACHE`, `REPRO_ROOTLESS`) serve as defaults; CLI args take precedence
- Platform-specific constraints enforced at resolution time:
  - `--rootless` is Podman-only
  - `--buildkit-args` is Podman-only
  - `--buildx-args` is Docker-only

### BuildKit Image Pinning

BuildKit image digest is pinned in `builder.rs` constants. For Podman, image
refs get `docker.io/` prepended automatically.

### OCI Parser

DFS traversal from `index.json` through manifest descriptors:

- Auto-detects gzip compression
- Handles `./` prefix variations in tar paths
- Verifies digests via SHA-256
- Collects layer and config metadata

## Commit Guidelines

### Pre-Commit Checks

```bash
cargo check              # Fast check
cargo clippy             # Lint
cargo test               # Run all tests
```

### Commit Message Style

Use conventional commits. Format: `<type>(<scope>): <description>`

Examples:

- `feat(builder): add dry-run support`
- `fix(oci): handle gzip auto-detection on layer tarballs`
- `docs: update builder configuration examples`

Types:

- `feat:` New features
- `fix:` Bug fixes
- `docs:` Documentation
- `refactor:` Code restructuring
- `test:` Testing changes
- `chore:` Maintenance

## Development Workflow

1. **Build**: `cargo build` — fast debug build
2. **Lint**: `cargo clippy` — catch warnings early
3. **Test**: `cargo test` — run all unit + integration tests
4. **Commit**: `git add -A && git commit -m "type: description"`

## Key Dependencies

- **CLI**: `clap` with derive
- **Serialization**: `serde`, `serde_json`
- **Compression**: `flate2` (gzip), `tar`
- **Crypto**: `sha2` (SHA-256 digests), `hex` (hex encoding)
- **Error handling**: `anyhow`
- **Tracing**: `tracing`, `tracing-subscriber` (logging + diagnostics)
- **Testing**: `proptest` (property-based), `tempfile` (test fixtures)

## Testing Best Practices

- **No `unwrap()` in library code** — use `?` for error propagation
- **Property-based tests** for tarball/OCI parsing edge cases
- **Roundtrip tests** for serialization (parse → write → parse again)
- **Temporary files** in tests use `tempfile` or the `testutil` feature
- **No hardcoded `/tmp` paths** — accept temp dir as function argument
