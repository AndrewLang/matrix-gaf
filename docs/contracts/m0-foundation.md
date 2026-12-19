# M0 foundation contracts

This document records the current, deliberately small compiling slice. It does
not claim that the M0 milestone exit criteria are complete.

## Crates in the initial slice

- `gaf-core`: checked logical geometry, portable errors, stable IDs,
  cancellation, and a deterministic clock.
- `gaf-macros`: a `GafType` derive prototype that emits type-name metadata
  and static field-name/type metadata without depending on runtime crates.
- `gaf-reactive`: UI-local signals, read-only signal handles, RAII
  subscriptions, coalescing transactions, a two-way binding prototype, and a
  basic observable vector.
- `gaf-di`: concrete type-keyed singleton/scoped/transient registrations,
  explicit trait-object registration, cycle and captive-dependency diagnostics,
  scopes, and reverse-order disposal hooks.
- `gaf-platform`: local-future, dispatcher, file-reference, and platform
  capability contracts.
- `gaf-graphics`: opaque generation-checked resource handles, device and surface
  contracts, and explicit capability reporting.

## Deliberate limitations

- The macro is only a compile-time metadata prototype. ViewModel, Control,
  command, injection, and typed view generation are not implemented.
- Reactive dependency tracking, computed values, keyed collection deltas, and
  full reentrancy policy remain future work.
- DI asynchronous startup/disposal and automatic child-scope shutdown remain
  future work.
- Platform and graphics contracts remain provider-independent; the WGPU code is
  isolated in an M0 example, not a production provider crate.
- The sample bitmap "M0" text is not the framework text engine. Device-loss
  recovery, complete WebGL2 behavior, and macOS/Linux runtime execution remain
  unverified.

## M0 validation completed

1. Native workspace tests, clippy, and WASM `cargo check` pass.
2. Ownership, provider composition, CSS subset, crate-boundary, and M0 provider
   spike ADRs are recorded.
3. The native Windows sample creates a window and Vulkan WGPU surface; the
   browser sample creates a canvas WGPU surface, renders, and reconfigures on
   viewport resize.
4. The example draws a triangle, rectangle, and explicitly limited bitmap
   "M0" label. Shader/runtime errors are surfaced.
5. The native/browser dependency selection and locked dependency license
   inventory are recorded. Rust 1.98.1 is pinned after the native and WASM
   samples compiled and ran.

## Remaining before provider promotion

- Run the native CI matrix on Windows, Linux, and macOS; only Windows has been
  exercised locally.
- Test browser WebGL2 fallback, GPU resource loss/recovery, and platform
  capability reporting.
- Replace the example's bitmap label with the planned text provider before
  claiming text-engine support.
