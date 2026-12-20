# Matrix-GAF

Matrix-GAF is an independent Rust UI framework targeting desktop and WebAssembly.
Its planned architecture, crate boundaries, milestone gates, and acceptance
criteria are defined in
[`docs/Matrix-GAF-Implementation-Specification.md`](docs/Matrix-GAF-Implementation-Specification.md).

## Current implementation

The workspace is at the beginning of M1. It contains portable core,
dependency-injection, diagnostics, graphics, macro-prototype, platform,
reactive, and minimal headless runtime crates.
The [M0 surface spike](examples/m0-render/README.md) validates wgpu and winit
for an initial native Windows and browser canvas path; production provider
crates have not yet been implemented. M1's shared desktop/browser Hello app
is not yet available.

## Validate the workspace

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace --target wasm32-unknown-unknown
```

The repository pins Rust 1.98.1 and installs the WebAssembly target through
`rust-toolchain.toml`.
