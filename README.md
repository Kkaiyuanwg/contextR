# Rustext

Rustext is an independent, Rust-based context-menu engine for Windows. This
repository currently contains the portable configuration and menu-matching
core, a compile-time plugin interface, and a configuration validation CLI.

## Current status

The Windows Explorer shell extension, installer, runtime command dispatch,
dynamic plugin loading, and Windows 10/11 integration are not implemented yet.
The current engine is the foundation for those components; it does not register
itself with Explorer.

## Build and test

Requires Rust 1.85 or newer.

```powershell
cargo test
cargo run -- validate examples/rustext.toml
```

## Configuration

Configuration is TOML with schema version `1`. Menu entries declare the
selection kinds they support, optional file extensions, selection-count limits,
and a typed action. Extensions are matched case-insensitively; every selected
item must satisfy the entry's context and extension filters.

`{{selected}}` is reserved for runtime dispatch and is represented in the
configuration as an argument template. When the dispatcher is implemented, it
must expand this token into separate process arguments (one per selected path),
not concatenate paths into a shell command.

See [`examples/rustext.toml`](examples/rustext.toml).
