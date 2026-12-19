# ADR-0002: Provider composition at the application boundary

- Status: Accepted
- Date: 2026-12-19
- Decision owners: Matrix-GAF maintainers

## Context

The framework needs native and web implementations of graphics, windowing,
storage, and other platform services without exposing provider-library types in
ordinary application APIs.

## Decision

Framework contracts live in provider-independent crates. Provider crates
implement those contracts, and the facade or application composition root
selects and registers providers. Provider dependencies and native handles remain
private to their adapter crates; unsupported capabilities are explicit.

## Consequences

Applications can depend on stable contracts and provider composition remains
replaceable. The facade must validate feature/target combinations, and providers
must pass shared conformance tests. There is no implicit fallback when a
requested capability is unavailable.

## Validation

Portable contract crates compile for native Windows and WASM. A fake graphics
provider exercises capability reporting and stale-handle rejection. The M0
sample confines wgpu and winit to the example and reports the selected native
backend. Full provider conformance remains required before the provider crates
are promoted.
