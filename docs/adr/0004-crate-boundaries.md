# ADR-0004: Stabilize contracts before splitting crates

- Status: Accepted
- Date: 2026-12-19
- Decision owners: Matrix-GAF maintainers

## Context

The end-state architecture has many crates, but creating all of them before
their contracts exist would add build and dependency overhead without useful
behavior.

## Decision

Use the planned crate boundaries as a target architecture, not as a requirement
to create empty packages. Implement vertical slices in the milestone order and
split a module into a crate when its responsibility and public contract have
stabilized. Keep provider implementations behind contract crates and reject
dependency cycles.

## Consequences

The workspace begins with only M0 crates. Later crate creation is gated by a
demonstrable slice, dependency review, and acceptance tests.

## Validation

Review `cargo metadata` dependency edges at each milestone and verify
representative builds without relying on `--all-features` for mutually exclusive
targets.
