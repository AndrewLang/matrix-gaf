# ADR-0006: Initial host and diagnostic lifecycle

- Status: Proposed
- Date: 2026-12-19
- Decision owners: Matrix-GAF maintainers

## Context

M1 needs a minimal application host and structured diagnostics before platform
providers and a renderer can be composed. UI services and clocks may be local
to a browser event loop.

## Decision

The initial headless host manages synchronous hosted-service startup in
registration order and shutdown in reverse order. A failed service undoes its
own partial startup; the host cancels and rolls back already-started services,
reporting rollback failures. The host owns the root DI provider and disposes it
at shutdown.

Diagnostics use caller-assigned operation/span IDs, a caller-supplied clock and
local `Rc` sinks. A bounded sink evicts oldest events and counts evictions.
Sensitive field values are not accepted by the redacted field constructor.
Names and public field values remain the caller's responsibility.

## Consequences

The slice can be tested without windowing or provider dependencies, and
shutdown behavior is explicit. Async startup, child scopes, host configuration,
sampling, and platform-specific diagnostics remain future work; callers must
not assume they exist. This contract remains subject to review before
provider integrations rely on it.

## Validation

Run package tests and Clippy for `gaf-runtime` and `gaf-diagnostics`, plus
`wasm32-unknown-unknown` checks. Tests cover ordering, rollback, cleanup
failures, event correlation, redaction, and buffer overflow.
