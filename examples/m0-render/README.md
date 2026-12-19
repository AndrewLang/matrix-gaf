# M0 surface and rendering spike

This example is a feasibility spike, not the public WGPU provider. It uses
`winit` for a native window and a browser-owned `<canvas>` for WebAssembly, with
one shared `GpuRenderer` implementation. The renderer draws a triangle, a
rectangle, and a small bitmap "M0" label. The bitmap label only validates the
GPU pipeline; it is not the framework text engine.

## Native

```powershell
cargo run -p gaf-m0-render --bin m0-render
```

The window renders once at startup and again after resize. It reports the
selected adapter and backend. Unsupported adapter, surface, or shader errors
are surfaced rather than silently replaced.

## Browser

Install the `wasm-bindgen` CLI version matching the `wasm-bindgen` crate in
`Cargo.lock`, then build and bind the WebAssembly module:

```powershell
cargo build -p gaf-m0-render --target wasm32-unknown-unknown --release --lib
wasm-bindgen --target web --out-dir examples\m0-render\pkg target\wasm32-unknown-unknown\release\gaf_m0_render.wasm
python -m http.server 8000 --directory examples\m0-render
```

Open `http://localhost:8000/`. The page uses WebGPU when available and enables
wgpu's WebGL backend as a capability-gated fallback. The page reports startup or
resize errors, and updates the canvas backing resolution on browser resize.

## Spike scope

The spike uses wgpu 29, winit 0.30, and local browser futures. It proves the
initial Windows native and browser canvas paths only. It does not implement
production device-loss recovery, full WebGL2 conformance, text shaping, or
provider-independent rendering commands. The dependency and licensing decision
is recorded in [ADR-0005](../../docs/adr/0005-m0-provider-spike.md).
