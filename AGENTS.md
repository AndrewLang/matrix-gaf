# AGENTS.md

## Purpose

This repository implements Matrix-GAF according to
`docs/Matrix-GAF-Implementation-Specification.md`. Read that specification before
making architectural or public API changes. It is normative for scope and for
implementation sequencing.

## Implementation priorities

- Follow the milestone gates M0 through M10 in order.
- Build a vertical slice before adding downstream features.
- Make public contracts explicit and provider-independent.
- Keep native and WASM behavior compatible unless the specification explicitly
  allows a platform restriction.
- Do not fabricate success, performance numbers, fallbacks, or unsupported
  behavior.
- Document every unsafe boundary and deny undocumented unsafe blocks.

## Object-oriented Rust style

Use an OOP-inspired model consistently, while respecting Rust idioms:

- Model domain concepts as named `struct` types with a focused responsibility.
- Prefer one primary struct or trait per file; keep tightly related private
  supporting types together when separating them would reduce clarity.
- Use `impl` blocks to define the public behavior and lifecycle of a type.
- Put behavior on types instead of scattering it across large utility modules.
- Use traits for stable interfaces, dependency injection, providers, and
  polymorphism.
- Compose objects through explicit fields, constructors, and service
  registration; prefer composition over inheritance, since Rust has no classes
  or inheritance hierarchy.
- Use constructors named `new`, and expose behavior through small public methods
  instead of public mutable fields.
- Separate interfaces from implementation: public traits describe contracts,
  private or provider crates contain implementations.
- Encapsulate mutable state. Keep internal fields private and expose only
  intentional operations.
- Use enums and tagged state machines for lifecycle and state transitions.
- Keep one object responsible for one lifecycle:
  - controls own mounting, rendering, and event behavior;
  - ViewModels own observable state and commands;
  - providers own platform-specific implementations;
  - application hosts own startup, scopes, and shutdown.
- Prefer dependency injection over global state and direct provider access.
- Keep UI objects and ViewModels dispatcher-affine unless a contract explicitly
  requires thread-safe `Arc`-based services.
- Do not hold `RefCell` borrows across `await`.
- Do not expose provider types, native handles, wgpu types, or Taffy types in
  ordinary public APIs.

### Rust construction conventions

Prefer this shape:

```rust
pub trait PhotoLibrary {
    fn photo_count(&self) -> usize;
}

pub struct PhotoBrowser {
    library: std::sync::Arc<dyn PhotoLibrary>,
}

impl PhotoBrowser {
    pub fn new(library: std::sync::Arc<dyn PhotoLibrary>) -> Self {
        Self { library }
    }

    pub fn photo_count(&self) -> usize {
        self.library.photo_count()
    }
}
```

For a public implementation contract, define a trait plus a concrete struct.
Use private helper structs or methods for implementation details instead of
free-standing collections of unrelated functions.

## Workspace structure

- Use a Cargo virtual workspace with a single lockfile.
- Use workspace inheritance for package metadata, lints, and shared dependency
  versions.
- Keep each crate limited to direct dependencies.
- The public `gaf` crate is the normal application entry point.
- Provider crates contain provider-specific dependencies.
- Integration tests belong in dedicated test packages or examples.
- Do not create empty crates merely to match the crate diagram.

Create or split crate boundaries only when:

1. A vertical slice has a stable public contract.
2. The split represents an independent responsibility.
3. No dependency cycle is introduced.

## Threading and async

- Native and browser futures must not require `Send`.
- Use `Pin<Box<dyn Future<Output = T> + 'a>>`-style local futures where the
  contract requires asynchronous UI-affine work.
- UI mutations must be posted to the owning dispatcher.
- Commands should snapshot inputs, await service work, and post results back to
  the owner.
- Reject stale results using operation generations.
- Cancel and dispose work with its application, window, or document scope.
- Browser workers receive named jobs and serializable inputs, never arbitrary
  captured Rust closures.
- Explicitly document cooperative cancellation, retry behavior, and shutdown
  behavior.

## Public APIs and code quality

- Do not add code comments, including crate-level or private-item documentation.
  Keep required public API rustdoc and safety comments concise.
- Keep public API changes minimal and reviewed.
- Add rustdoc to public types, traits, methods, and error conditions.
- Use stable identifiers and typed descriptors rather than per-frame string
  lookup.
- Preserve invalid user input and report conversion or validation errors.
- Guard binding feedback with transaction or origin IDs.
- Dispose subscriptions, tasks, resources, handles, and scopes deterministically.
- Surface unsupported capabilities and provider failures explicitly.
- Do not silently substitute native behavior for a strict browser or native
  request.
- Use checked geometry and checked conversions where overflow or invalid state is
  possible.

## Rendering and UI

- Controls implement their lifecycle through `Control` behavior: measure,
  arrange, paint, event handling, and disposal.
- Keep logical, visual, and semantic trees separate with stable IDs.
- Queue tree mutations during event dispatch.
- Rebuild and submit rendering work only for dirty state.
- Sleep when no frame, input, reactive transaction, animation, or work is
  pending.
- Use scoped clips and transforms to prevent unbalanced rendering state.
- Explicitly handle surface resize, zero-size surfaces, minimized surfaces,
  device loss, and stale GPU handles.
- Use GPU acceleration where available and capability-gated fallback otherwise.
- Never claim unsupported GPU capabilities such as WebGL compute.

## Binding and ViewModels

- Compile typed property and ViewModel descriptors during code generation.
- Treat explicit local values and explicit bindings as higher precedence sources.
- Bindings own subscriptions and dispose them on unmount or rebind.
- Nested bindings must resubscribe when intermediate objects change.
- Commands and validation belong on ViewModels, not controls.
- Expose automation metadata explicitly and keep private state inaccessible.
- Use weak ViewModel registries where instance lifetime must not retain objects.

## Testing requirements

Keep test implementations in separate files, not inline in production source
files. Use integration tests or separate test modules as appropriate.

Each behavior-changing crate task should include the smallest relevant tests:

- Native unit and integration tests.
- WASM `cargo check` for portable crates.
- Native and browser provider checks where provider behavior differs.
- Property tests for geometry and reactive behavior.
- Lifecycle, disposal, cancellation, and scope teardown tests.
- Contract conformance tests for providers.
- Golden visual tests for rendering behavior when applicable.

Before finishing, run the relevant commands from the repository root.
At minimum, use package-specific tests during crate work:

```powershell
cargo fmt --all -- --check
cargo test -p <crate>
cargo check -p <crate> --target wasm32-unknown-unknown
cargo clippy -p <crate> --all-targets -- -D warnings
```

For final workspace validation:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

GPU tests must report skipped capabilities accurately. Browser tests must run in
a real browser, not a simulated pass. Cargo should not be expected to build
native-only providers for WASM.

## Documentation and review

Update directly related documentation for any API or behavior change:

- Public API rustdoc.
- Compatibility matrix.
- ADRs for architectural decisions.
- Examples as APIs stabilize.
- Crate dependency and feature documentation.

Contract changes require review before dependent crates implement against the
new contract. Do not merge generated stubs or placeholders that only compile.

## Definition of done

A crate task is complete only when:

- The public API is documented.
- Dependencies and forbidden edges are checked.
- Tests cover success and error paths.
- Native and WASM compatibility is verified or explicitly documented.
- Disposal and cancellation behavior are tested.
- Diagnostics are integrated where applicable.
- No critical correctness or security issue remains.
- The compatibility matrix and relevant ADRs are updated.
