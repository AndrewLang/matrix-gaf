# ADR-0001: UI-local ownership and asynchronous work

- Status: Accepted
- Date: 2026-12-19
- Decision owners: Matrix-GAF maintainers

## Context

Matrix-GAF targets both native desktop and browser/WASM environments. Browser
objects and UI state are commonly confined to one event loop, while some
platform services may be safe to share across threads. Requiring every UI object
to be `Send + Sync` would constrain browser support and encourage unsafe sharing.

## Decision

Controls and ViewModels are UI-dispatcher-affine by default and may use
`Rc`-backed ownership. Thread-safe services state their `Send + Sync`
requirements explicitly and may use `Arc`. Portable async contracts do not
require `Send`. UI changes are posted to the owning dispatcher; long-running
operations are cancelled with their owning scope and stale results must be
rejected by generation or equivalent identity.

## Consequences

This supports browser-local objects and makes ownership/lifecycle explicit.
Cross-thread work must transfer owned, serializable inputs and return results
through a dispatcher. The runtime and task system must define cancellation and
shutdown behavior before they are considered complete.

## Validation

The portable contracts compile for native Windows and
`wasm32-unknown-unknown`. A fake dispatcher accepts a closure capturing
`Rc<Cell<_>>`, and browser initialization uses `spawn_local` with
`Rc<RefCell<_>>` renderer ownership. Cancellation and DI scope-disposal
prototypes have unit tests. Stale-operation generation handling remains a
runtime responsibility for a later milestone.
