# ADR-0005: M0 window and GPU spike dependencies

- Status: Accepted for the M0 spike; provider promotion deferred to M1
- Date: 2026-12-19
- Decision owners: Matrix-GAF maintainers

## Context

M0 requires validating native and browser window/surface ownership before
freezing the renderer or pinning a toolchain. Candidate dependencies must stay
out of ordinary public APIs, and platform-specific capabilities must remain
visible.

## Decision

Use the following dependencies for a bounded M0 spike:

| Dependency | Manifest range | Locked version | License | Purpose |
|---|---:|---:|---|---|
| wgpu | 29.0.0 | 29.0.4 | MIT OR Apache-2.0 | Native and browser GPU surface/rendering |
| winit | 0.30.12 | 0.30.13 | Apache-2.0 | Native event loop and window |
| pollster | 0.4 | 0.4.0 | Apache-2.0 OR MIT | Native-only async initialization |
| wasm-bindgen | 0.2 | 0.2.130 | MIT OR Apache-2.0 | Browser module entry and JS interop |
| wasm-bindgen-futures | 0.4 | 0.4.80 | MIT OR Apache-2.0 | Browser-local async initialization |
| web-sys | 0.3 | 0.3.107 | MIT OR Apache-2.0 | Browser canvas and resize event |

The browser target enables wgpu's `webgl` feature in addition to the default
WebGPU path. The sample requests only default device features, reports the
actual adapter/backend, and does not promise compute on WebGL. All direct dependencies are permissively licensed under MIT and/or Apache-2.0.
The full locked package metadata inventory is in
[`m0-dependency-licenses.md`](../compatibility/m0-dependency-licenses.md); it
includes alternative BSD, Zlib, Unlicense, and LGPL-2.1-or-later expressions
that require release-specific review.

Keep the sample isolated in `examples/m0-render`; do not expose wgpu, winit, or
web-sys types through the framework contracts. Commit `Cargo.lock`. Dependency
upgrades require native and WASM builds, the browser canvas smoke test, and a
license review. Do not pin `rust-toolchain.toml` until the M0 target matrix has
been validated.

## Evidence

- Native Windows surface/device creation succeeded on the Vulkan backend and
  remained active through a rendered frame.
- The same renderer compiled for `wasm32-unknown-unknown`; the browser created
  the canvas surface, rendered the sample, and reconfigured the backing surface
  after viewport resize.
- The source and dependencies use safe surface creation; no raw native handles
  are exposed by the framework contracts.

## Consequences

wgpu is a suitable M0 graphics spike dependency, not yet a final provider API
commitment. The sample proves an initial native and browser path but does not
validate macOS/Linux runtime behavior, WebGL2 fallback, device-loss recovery,
resource budgets, or framework text shaping. Reassess those items before
promoting the spike into `gaf-provider-wgpu`.

## Validation

Run native workspace tests and clippy, native `cargo check -p gaf-m0-render`,
WASM `cargo check -p gaf-m0-render --target wasm32-unknown-unknown`, execute the
native sample, and run the browser render/resize smoke test.
