# Matrix GAF
## Implementation specification — crate architecture and execution plan
**Version 1.1 · Implementation draft · 2026-12-19**

Companion to the [v1.0 design specification](Matrix-GAF-Design-Specification.html). This document turns the agreed requirements into implementation work packages. It is a proposed engineering plan, not an existing Rust implementation. The original design remains normative for product scope; this document proposes concrete crate boundaries and sequencing.

## 1. Engineering rules

- Independent Rust framework; no GPUI or WebView as the primary renderer. Desktop and WASM are first-class.
- Own public contracts; provider libraries stay private to their adapter crates. No native handles or wgpu/Taffy types in ordinary APIs.
- UI objects and ViewModels are dispatcher-affine by default. Thread-safe services are explicitly marked; do not impose Send + Sync on browser objects.
- Implement vertical slices; never create empty crates merely to satisfy a directory diagram. The crate map below is the intended end state. Initially use modules or feature-gated adapters where indicated.
- All controls share RenderContext; use GPU acceleration when available and capability-gated fallback. No CPUControl/GPUControl split.
- ViewModel commands are the primary automation contract; control interaction tests supplement them.
- No placeholder success, fake performance numbers, silent unsupported behavior or unchecked unsafe code. Document every unsafe boundary and test it.

## 2. Workspace and crate dependency policy

Use a Cargo virtual workspace, resolver 2 initially (evaluate resolver 3 with the chosen Rust edition), one lockfile, shared lints and dependency versions. Pin the toolchain after M0 validates native and WASM. Use workspace inheritance. Provider features are additive and target-gated; do not assume `--all-features` is meaningful across mutually exclusive platforms. No cycles, including dev-dependency cycles that complicate builds. Integration tests live in separate workspace test packages or examples.

```text
matrix-gaf/
  Cargo.toml
  Cargo.lock
  rust-toolchain.toml
  crates/<crate-name>/src/lib.rs
  examples/{hello,control-gallery,photo-browser,process-monitor}/
  tests/{contracts,scenarios,visual,platform}/
  benchmarks/{binding,layout,render,virtualization}/
  themes/{light,dark,high-contrast}.css
  shaders/
  docs/{adr,contracts,compatibility}/
  tools/
  .github/workflows/
```

```toml
[workspace]
resolver = "2"
members = ["crates/*", "examples/*"]

[workspace.package]
edition = "2021"
version = "0.1.0"

[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "deny"

[workspace.lints.clippy]
undocumented_unsafe_blocks = "deny"
```

The edition and resolver above are conservative starting proposals, not a requirement to use an older toolchain. Each crate declares only direct dependencies. The public facade is the only crate applications normally import. Proc macros emit facade-qualified or configurable paths and must not depend on runtime crates. Provider composition occurs at the facade or application root. CI checks the dependency graph with `cargo metadata` and rejects forbidden edges.

## 3. Crate inventory

The milestone column means first useful slice, not completion. Dependencies are the intended direct internal dependencies (optional integration edges are described separately); external dependencies must be selected and pinned after spikes. A crate can start as a module and split when its contract stabilizes. In particular, early UI, binding, runtime and provider slices may use minimal contracts before later features are implemented.

| Crate | First slice | Responsibility | Direct internal dependencies |
|---|---|---|---|
| `gaf-core` | M0 | Portable identifiers, geometry, units, errors, cancellation and clocks. | - |
| `gaf-macros` | M0 | Compile-time generation of typed property, VM, control, command and injection metadata. | - |
| `gaf-reactive` | M0 | Observable state, dependency tracking and transactional notification. | gaf-core |
| `gaf-di` | M0 | Typed service registration, resolution, scopes and disposal. | gaf-core |
| `gaf-config` | M3 | Layered configuration and typed options. | gaf-core, gaf-reactive |
| `gaf-diagnostics` | M1 | Structured spans, metrics and correlation context. | gaf-core |
| `gaf-platform` | M0 | Platform-neutral service contracts and capability discovery. | gaf-core |
| `gaf-tasks` | M3 | Portable scheduling and background operation lifecycle. | gaf-core, gaf-platform, gaf-diagnostics |
| `gaf-runtime` | M1 | Application host and lifecycle without UI implementation dependencies. | gaf-core, gaf-di, gaf-config, gaf-platform, gaf-tasks, gaf-diagnostics |
| `gaf-mvvm` | M3 | ViewModel descriptors, commands, validation and instance registry. | gaf-core, gaf-reactive, gaf-di, gaf-tasks |
| `gaf-property` | M2 | Typed control properties and value precedence. | gaf-core, gaf-reactive |
| `gaf-binding` | M3 | Typed and dynamic binding plans independent of concrete controls. | gaf-core, gaf-reactive, gaf-mvvm, gaf-property, gaf-diagnostics |
| `gaf-graphics` | M0 | Portable GPU resource and submission contracts. | gaf-core |
| `gaf-text` | M1 | Text shaping, font resolution and layout contracts. | gaf-core |
| `gaf-render` | M1 | RenderContext, retained display lists, scene, batching and compositor. | gaf-core, gaf-graphics, gaf-text, gaf-diagnostics |
| `gaf-layout` | M2 | Layout contract and intrinsic measurement independent of Taffy. | gaf-core |
| `gaf-ui` | M2 | Control lifecycle, logical/visual trees, input, focus and event routing. | gaf-core, gaf-property, gaf-binding, gaf-layout, gaf-render, gaf-platform, gaf-mvvm, gaf-diagnostics |
| `gaf-style` | M4 | CSS parsing, cascade, selectors, theme tokens and style invalidation. | gaf-core, gaf-property, gaf-ui, gaf-layout |
| `gaf-accessibility` | M2 | Semantic tree and assistive technology bridge contract. | gaf-core, gaf-ui |
| `gaf-virtualization` | M6 | Data paging, realization, recycling and scroll anchoring. | gaf-core, gaf-reactive, gaf-tasks, gaf-layout, gaf-ui |
| `gaf-controls` | M5 | Standard control behavior, templates and default styling. | gaf-ui, gaf-style, gaf-accessibility, gaf-virtualization, gaf-mvvm |
| `gaf-interaction` | M5 | Navigation, dialogs, overlays, popup hosting and window composition. | gaf-ui, gaf-controls, gaf-runtime, gaf-platform, gaf-mvvm |
| `gaf-canvas` | M2 | High-performance custom drawing and large image editing surface. | gaf-ui, gaf-render, gaf-graphics, gaf-tasks |
| `gaf-media` | M7 | Video/audio control and provider contracts. | gaf-platform, gaf-ui, gaf-graphics, gaf-mvvm |
| `gaf-browser` | M7 | Embedded browser host and secure theme bridge. | gaf-platform, gaf-ui, gaf-style |
| `gaf-provider-wgpu` | M1 | Default GPU backend, native and web. | gaf-core, gaf-graphics |
| `gaf-provider-taffy` | M2 | Default flex/grid layout implementation. | gaf-core, gaf-layout |
| `gaf-provider-text` | M1 | Default shaping and font implementation. | gaf-core, gaf-text |
| `gaf-provider-desktop` | M1 | Desktop event loop and OS services, with target-specific modules. | gaf-platform, gaf-tasks, gaf-graphics |
| `gaf-provider-web` | M1 | Browser event loop and service replacements. | gaf-platform, gaf-tasks, gaf-graphics |
| `gaf-automation` | M8 | ViewModel-first semantic automation and observation. | gaf-core, gaf-mvvm, gaf-binding, gaf-ui, gaf-interaction, gaf-diagnostics |
| `gaf-testing` | M3 | Test host, scenario runner and isolated execution. | gaf-runtime, gaf-automation, gaf-diagnostics |
| `gaf-devtools` | M4 | Inspector, profiler and hot reload protocol. | gaf-automation, gaf-diagnostics, gaf-style, gaf-render |
| `gaf-ai` | M9 | AI-facing schemas and optional MCP adapter. | gaf-automation, gaf-testing |
| `gaf` | M1 | Public facade and composition root; optional provider and tooling features. | gaf-runtime, gaf-ui, gaf-controls, gaf-interaction, gaf-style, gaf-canvas, gaf-mvvm, gaf-binding, gaf-macros |
| `gaf-cli` | M4 | Developer CLI and project tooling. | gaf-testing, gaf-devtools |

## 4. Detailed crate implementation work packages

Each package owns its API, tests and documentation. The listed steps are ordered within that package; cross-package ordering is governed by the milestone gates.

### 4.1 `gaf-core`

**Purpose:** Portable identifiers, geometry, units, errors, cancellation and clocks.

**Dependencies:** No internal dependencies. **First slice:** M0.

**Public surface:** `Rect`, `Size`, `Point`, `Transform`, `Color`, `GafError`, `CancellationToken`, `Clock`.

**Implementation steps**

1. Define logical pixel and coordinate conventions.
2. implement checked geometry and transforms.
3. implement cancellation and deterministic clock.
4. define stable IDs and error categories.

**Acceptance:** Geometry property tests; cancellation race tests; native and wasm compile.

### 4.2 `gaf-macros`

**Purpose:** Compile-time generation of typed property, VM, control, command and injection metadata.

**Dependencies:** No internal dependencies. **First slice:** M0.

**Public surface:** `derive ViewModel`, `Control`, `Injectable; commands; view!`.

**Implementation steps**

1. Prototype syn/quote derives.
2. generate accessors and static descriptors with hygienic paths.
3. add command parameter schema.
4. add typed view syntax after builder works.

**Acceptance:** trybuild pass/fail cases for wrong types, duplicate mappings and unsupported signatures.

### 4.3 `gaf-reactive`

**Purpose:** Observable state, dependency tracking and transactional notification.

**Dependencies:** gaf-core. **First slice:** M0.

**Public surface:** `Signal<T>`, `ReadSignal<T>`, `Computed<T>`, `ObservableVec<T>`, `Subscription`, `Transaction`.

**Implementation steps**

1. Implement UI-affine signals and RAII subscriptions.
2. track computed dependencies and cycles.
3. coalesce changes in nested transactions.
4. add keyed collection deltas and reentrancy policy.

**Acceptance:** No notification for unchanged values under configured equality; unsubscribe on drop; cycle detection; 100k updates benchmark.

### 4.4 `gaf-di`

**Purpose:** Typed service registration, resolution, scopes and disposal.

**Dependencies:** gaf-core. **First slice:** M0.

**Public surface:** `ServiceCollection`, `ServiceProvider`, `Scope`, `Injectable`, `ServiceKey`.

**Implementation steps**

1. Implement typed keys including trait-object registration.
2. add singleton/scoped/transient factories.
3. detect cycles and captive dependencies.
4. implement async startup and reverse-order disposal.

**Acceptance:** Scope isolation, singleton identity, cycle diagnostics, disposal order and mock replacement tests.

### 4.5 `gaf-config`

**Purpose:** Layered configuration and typed options.

**Dependencies:** gaf-core, gaf-reactive. **First slice:** M3.

**Public surface:** `Configuration`, `ConfigSource`, `Options<T>`, `OptionsMonitor<T>`.

**Implementation steps**

1. Merge defaults and JSON recursively.
2. add environment and CLI providers at composition root.
3. deserialize typed sections.
4. atomically reload validated snapshots and notify subscribers.

**Acceptance:** Precedence, invalid reload retains old snapshot, redaction and browser source tests.

### 4.6 `gaf-diagnostics`

**Purpose:** Structured spans, metrics and correlation context.

**Dependencies:** gaf-core. **First slice:** M1.

**Public surface:** `TraceSink`, `Span`, `TraceContext`, `Metric`, `DiagnosticsOptions`.

**Implementation steps**

1. Define event schema and no-op sink.
2. propagate operation IDs across task and frame boundaries.
3. add bounded buffers and sampling.
4. export JSON and tracing adapter.

**Acceptance:** Disabled overhead benchmark; overflow counters; trace parent/child and sensitive field tests.

### 4.7 `gaf-platform`

**Purpose:** Platform-neutral service contracts and capability discovery.

**Dependencies:** gaf-core. **First slice:** M0.

**Public surface:** `FileSystem`, `FilePickerService`, `HttpClient`, `WebSocketClient`, `Dispatcher`, `WindowBackend`, `Clipboard`, `SecureStorage`, `Database`, `Clock`, `PlatformCapabilities`.

**Implementation steps**

1. Define owned file references and streams.
2. define request/response and permission errors.
3. split UI-affine and thread-safe services.
4. define window events and native interaction contracts.
5. provide fake implementations for contract tests.

**Acceptance:** No OS or web types in public signatures; wasm compilation; cancellation and unsupported capability contract tests.

### 4.8 `gaf-tasks`

**Purpose:** Portable scheduling and background operation lifecycle.

**Dependencies:** gaf-core, gaf-platform, gaf-diagnostics. **First slice:** M3.

**Public surface:** `TaskScheduler`, `Job`, `JobHandle`, `TaskGroup`, `Progress`, `Priority`.

**Implementation steps**

1. Define portable async and named serializable worker jobs.
2. implement bounded queues and cancellation.
3. publish progress on dispatcher.
4. add shutdown and backpressure.

**Acceptance:** Priority/fairness tests; cancellation; bounded queue; UI responsiveness under worker load.

### 4.9 `gaf-runtime`

**Purpose:** Application host and lifecycle without UI implementation dependencies.

**Dependencies:** gaf-core, gaf-di, gaf-config, gaf-platform, gaf-tasks, gaf-diagnostics. **First slice:** M1.

**Public surface:** `HostBuilder`, `Host`, `HostedService`, `ApplicationScope`.

**Implementation steps**

1. Build service graph and lifecycle state machine.
2. initialize providers.
3. create application/window/document scopes.
4. coordinate cancellation and shutdown.
5. expose test host.

**Acceptance:** Startup failure rollback; scope teardown; headless host; native/web host contract.

### 4.10 `gaf-mvvm`

**Purpose:** ViewModel descriptors, commands, validation and instance registry.

**Dependencies:** gaf-core, gaf-reactive, gaf-di, gaf-tasks. **First slice:** M3.

**Public surface:** `ViewModel`, `ViewModelHandle`, `Command`, `AsyncCommand`, `ValidationState`, `ViewModelRegistry`.

**Implementation steps**

1. Define stable instance IDs and weak registry.
2. generate typed observable descriptors.
3. implement CanExecute and async command policies.
4. add validation and computed state.
5. expose explicit automation metadata.

**Acceptance:** Command availability, cancellation, validation and registry cleanup tests.

### 4.11 `gaf-property`

**Purpose:** Typed control properties and value precedence.

**Dependencies:** gaf-core, gaf-reactive. **First slice:** M2.

**Public surface:** `Property<T>`, `PropertyId`, `PropertyStore`, `PropertyFlags`, `ValueSource`.

**Implementation steps**

1. Define static descriptors and sparse per-control storage.
2. implement default/inherited/style/local/animation layers.
3. publish changes and invalidation flags.
4. implement attached properties.

**Acceptance:** Precedence matrix; inheritance; no layout invalidation on paint-only changes; type mismatch tests.

### 4.12 `gaf-binding`

**Purpose:** Typed and dynamic binding plans independent of concrete controls.

**Dependencies:** gaf-core, gaf-reactive, gaf-mvvm, gaf-property, gaf-diagnostics. **First slice:** M3.

**Public surface:** `Binding<T>`, `BindingMode`, `BindingPlan`, `BindingTarget`, `DataContext`, `Converter`.

**Implementation steps**

1. Implement one-way and two-way subscriptions with feedback guard.
2. add update triggers, converters and nested path rebinding.
3. compile object mapping once.
4. implement flattening, multi-binding, transactions and diagnostics.

**Acceptance:** Two-way no loops; detach/rebind; explicit override independent of builder order; strict mismatch tests; no name lookup on updates.

### 4.13 `gaf-graphics`

**Purpose:** Portable GPU resource and submission contracts.

**Dependencies:** gaf-core. **First slice:** M0.

**Public surface:** `GraphicsDevice`, `Surface`, `TextureHandle`, `BufferHandle`, `PipelineHandle`, `Capabilities`, `GraphicsProvider`.

**Implementation steps**

1. Define opaque handles and resource descriptors.
2. specify formats, usage, lifetimes and device loss.
3. define batched submission and async readback.
4. isolate advanced shader capabilities.

**Acceptance:** Fake provider conformance; stale handle rejection; no wgpu in API; WebGL capability checks.

### 4.14 `gaf-text`

**Purpose:** Text shaping, font resolution and layout contracts.

**Dependencies:** gaf-core. **First slice:** M1.

**Public surface:** `TextEngine`, `FontResolver`, `TextLayout`, `GlyphRun`, `TextMetrics`.

**Implementation steps**

1. Define text indices and grapheme mapping.
2. expose shaping, wrapping, caret and hit testing.
3. define fallback and font cache keys.
4. separate rasterization from layout.

**Acceptance:** Mixed RTL/CJK, emoji, selection and caret fixtures; deterministic font tests.

### 4.15 `gaf-render`

**Purpose:** RenderContext, retained display lists, scene, batching and compositor.

**Dependencies:** gaf-core, gaf-graphics, gaf-text, gaf-diagnostics. **First slice:** M1.

**Public surface:** `RenderContext`, `DisplayList`, `Scene`, `RenderEngine`, `Material`, `RenderTarget`.

**Implementation steps**

1. Record primitives and scoped transforms/clips.
2. build retained scene and dirty tracking.
3. implement culling and batching.
4. manage glyph/image atlases and resource budgets.
5. add offscreen targets, WGSL material and device recovery.

**Acceptance:** Golden scenes; clipping/order correctness; dirty subtree tests; resource eviction and GPU timing benchmarks.

### 4.16 `gaf-layout`

**Purpose:** Layout contract and intrinsic measurement independent of Taffy.

**Dependencies:** gaf-core. **First slice:** M2.

**Public surface:** `LayoutEngine`, `LayoutNode`, `Constraints`, `LayoutStyle`, `MeasureCallback`.

**Implementation steps**

1. Define flex/grid/absolute style model.
2. implement measure/arrange protocol and cache keys.
3. support dirty propagation and pixel snapping.
4. add provider conformance suite.

**Acceptance:** Nested layout, intrinsic text, min/max, DPI and partial layout fixtures.

### 4.17 `gaf-ui`

**Purpose:** Control lifecycle, logical/visual trees, input, focus and event routing.

**Dependencies:** gaf-core, gaf-property, gaf-binding, gaf-layout, gaf-render, gaf-platform, gaf-mvvm, gaf-diagnostics. **First slice:** M2.

**Public surface:** `Control`, `ControlId`, `LayoutContext`, `EventContext`, `Behavior`, `UiTree`, `FocusManager`.

**Implementation steps**

1. Implement mount/unmount and tree ownership.
2. implement measure/arrange/paint.
3. route capture/target/bubble events.
4. implement hit testing, focus, pointer capture and IME events.
5. attach behaviors and DataContext.
6. add frame invalidation scheduler.

**Acceptance:** Tree mutation and disposal; keyboard/focus; routed event order; no idle redraw; binding lifecycle tests.

### 4.18 `gaf-style`

**Purpose:** CSS parsing, cascade, selectors, theme tokens and style invalidation.

**Dependencies:** gaf-core, gaf-property, gaf-ui, gaf-layout. **First slice:** M4.

**Public surface:** `StyleSheet`, `StyleEngine`, `ComputedStyle`, `ThemeRegistry`, `ThemeService`.

**Implementation steps**

1. Define supported CSS subset.
2. parse selectors/declarations and variables.
3. implement specificity, inheritance, pseudo states and cascade.
4. map to typed properties.
5. ship light/dark/high contrast themes.
6. add atomic style replacement.

**Acceptance:** CSS fixture suite, Tailwind generated fixture, theme swap preserves VM state, invalid CSS retains last good sheet.

### 4.19 `gaf-accessibility`

**Purpose:** Semantic tree and assistive technology bridge contract.

**Dependencies:** gaf-core, gaf-ui. **First slice:** M2.

**Public surface:** `SemanticNode`, `SemanticRole`, `SemanticAction`, `AccessibilityBridge`.

**Implementation steps**

1. Generate semantic nodes from controls.
2. map focus and value changes.
3. support virtualized items and action routing.
4. add platform bridge interface.

**Acceptance:** Keyboard-only gallery, semantic snapshot, accessible names, focus and virtual item actions.

### 4.20 `gaf-virtualization`

**Purpose:** Data paging, realization, recycling and scroll anchoring.

**Dependencies:** gaf-core, gaf-reactive, gaf-tasks, gaf-layout, gaf-ui. **First slice:** M6.

**Public surface:** `VirtualDataSource<T>`, `DataPage<T>`, `VirtualLayout`, `ItemKey`, `RealizationPool`.

**Implementation steps**

1. Implement cancellable page cache and unknown count.
2. compute visible range and overscan.
3. recycle by stable key.
4. add variable size prefix index and anchoring.
5. add 2D and tree/masonry adapters.

**Acceptance:** Million logical items without full allocation; stale fetch rejection; bounded realized nodes; scroll benchmark.

### 4.21 `gaf-controls`

**Purpose:** Standard control behavior, templates and default styling.

**Dependencies:** gaf-ui, gaf-style, gaf-accessibility, gaf-virtualization, gaf-mvvm. **First slice:** M5.

**Public surface:** `Button`, `TextBox`, `ComboBox`, `ListView`, `DataGrid`, `ControlTemplate`, `DataTemplate`.

**Implementation steps**

1. Implement basic controls and templates.
2. add text editing with IME/undo.
3. implement selection and scrolling.
4. add virtual collections and professional controls incrementally.
5. provide gallery.

**Acceptance:** Every control has binding metadata, keyboard, accessibility, CSS states, automation ID and tests.

### 4.22 `gaf-interaction`

**Purpose:** Navigation, dialogs, overlays, popup hosting and window composition.

**Dependencies:** gaf-ui, gaf-controls, gaf-runtime, gaf-platform, gaf-mvvm. **First slice:** M5.

**Public surface:** `DialogService`, `PopupService`, `NavigationService`, `WindowService`, `OverlayManager`, `TitleBar`.

**Implementation steps**

1. Implement view registry and scoped navigation.
2. add overlay stack/focus restoration.
3. add async dialog results and native dispatch.
4. add popup window hosting and title bar hit regions.
5. persist window state.

**Acceptance:** Nested modal, cancel on owner close, native/mock dialogs, popup placement and chrome tests.

### 4.23 `gaf-canvas`

**Purpose:** High-performance custom drawing and large image editing surface.

**Dependencies:** gaf-ui, gaf-render, gaf-graphics, gaf-tasks. **First slice:** M2.

**Public surface:** `Canvas`, `CanvasScene`, `ImageTileSource`, `Viewport`, `CanvasLayer`.

**Implementation steps**

1. Expose generic paint callbacks and retained layers.
2. add zoom/pan/coordinate mapping.
3. implement tiled image loading, mipmaps and cache budgets.
4. add masks, blend, custom materials and export.

**Acceptance:** 100MP image workload; no full reupload on pan; tile cancellation; offscreen export and hit testing.

### 4.24 `gaf-media`

**Purpose:** Video/audio control and provider contracts.

**Dependencies:** gaf-platform, gaf-ui, gaf-graphics, gaf-mvvm. **First slice:** M7.

**Public surface:** `MediaPlayer`, `MediaSource`, `MediaFrame`, `VideoPlayer`, `PlaybackState`.

**Implementation steps**

1. Define async playback state machine.
2. bind position/volume/rate.
3. integrate texture or native surface frames.
4. add captions, seeking and frame extraction.
5. handle capability/codec errors.

**Acceptance:** Playback state, seek, A/V sync, disposal and supported codec matrix.

### 4.25 `gaf-browser`

**Purpose:** Embedded browser host and secure theme bridge.

**Dependencies:** gaf-platform, gaf-ui, gaf-style. **First slice:** M7.

**Public surface:** `BrowserHost`, `BrowserView`, `NavigationPolicy`, `BrowserTheme`, `ScriptBridge`.

**Implementation steps**

1. Define navigation and surface lifecycle.
2. add trusted-origin CSS token injection.
3. implement message schema and permission checks.
4. handle iframe/native overlay clipping limitations.

**Acceptance:** Untrusted origin denied bridge; navigation policy; owned page theme sync; unsupported embedding reported.

### 4.26 `gaf-provider-wgpu`

**Purpose:** Default GPU backend, native and web.

**Dependencies:** gaf-core, gaf-graphics. **First slice:** M1.

**Public surface:** `WgpuProvider`, `provider-specific interop`.

**Implementation steps**

1. Map portable resource descriptors.
2. create surface/device and pipelines.
3. implement batched submission and readback.
4. add WebGPU/WebGL2 capability tiers and device-loss recovery.

**Acceptance:** Graphics conformance suite on native and web; resource leak tests; timestamp capability reporting.

### 4.27 `gaf-provider-taffy`

**Purpose:** Default flex/grid layout implementation.

**Dependencies:** gaf-core, gaf-layout. **First slice:** M2.

**Public surface:** `TaffyLayoutEngine`.

**Implementation steps**

1. Map style and node IDs.
2. bridge intrinsic measurement.
3. cache dirty nodes.
4. normalize layout results.

**Acceptance:** Layout conformance suite; compare fixtures against reference CSS behavior.

### 4.28 `gaf-provider-text`

**Purpose:** Default shaping and font implementation.

**Dependencies:** gaf-core, gaf-text. **First slice:** M1.

**Public surface:** `CosmicTextEngine`, `font provider`.

**Implementation steps**

1. Integrate candidate shaping library.
2. resolve system or bundled fonts.
3. cache glyph runs and rasterization.
4. implement bidi/caret mapping.

**Acceptance:** Text conformance suite on native and wasm; cache benchmark.

### 4.29 `gaf-provider-desktop`

**Purpose:** Desktop event loop and OS services, with target-specific modules.

**Dependencies:** gaf-platform, gaf-tasks, gaf-graphics. **First slice:** M1.

**Public surface:** `DesktopProvider`, `desktop service registration`.

**Implementation steps**

1. Integrate winit and surface handles.
2. implement native filesystem/network/task pools.
3. add Windows/macOS/Linux modules for dialogs/chrome/accessibility.
4. add optional media/browser adapters.
5. later optional integration modules depend on accessibility/media/browser contracts only when enabled.

**Acceptance:** Native smoke tests on three OSes; platform capability matrix; no browser dependencies.

### 4.30 `gaf-provider-web`

**Purpose:** Browser event loop and service replacements.

**Dependencies:** gaf-platform, gaf-tasks, gaf-graphics. **First slice:** M1.

**Public surface:** `WebProvider`, `WebWorkerHost`.

**Implementation steps**

1. Integrate canvas, resize and input.
2. implement Fetch and permission-based storage.
3. add worker message protocol.
4. bridge DOM accessibility and media/iframe.
5. report restricted capabilities.
6. later optional integration modules depend on accessibility/media/browser contracts only when enabled.

**Acceptance:** Browser smoke test, denied permissions, worker cancellation, CORS failure and accessible keyboard tests.

### 4.31 `gaf-automation`

**Purpose:** ViewModel-first semantic automation and observation.

**Dependencies:** gaf-core, gaf-mvvm, gaf-binding, gaf-ui, gaf-interaction, gaf-diagnostics. **First slice:** M8.

**Public surface:** `AutomationSession`, `VmHandle`, `CommandOperation`, `AutomationSchema`.

**Implementation steps**

1. Discover active VM instances and exposed members.
2. route typed/dynamic operations through dispatcher and validation.
3. observe state and await operations.
4. add dialog response and optional control interaction.
5. enforce authorization.

**Acceptance:** No private member access; async dialog no deadlock; property and command schema tests; audit and cancellation.

### 4.32 `gaf-testing`

**Purpose:** Test host, scenario runner and isolated execution.

**Dependencies:** gaf-runtime, gaf-automation, gaf-diagnostics. **First slice:** M3.

**Public surface:** `TestHost`, `Scenario`, `Step`, `SuiteRunner`, `Assertion`, `Fixture`.

**Implementation steps**

1. Build fake service test host.
2. parse versioned YAML.
3. implement VM operations, waits and assertions.
4. add screenshots and input tests.
5. implement dependency DAG and isolated parallel runs.
6. report per-step traces.

**Acceptance:** Cycle detection, deterministic waits, serial order, parallel isolation, screenshot and perf assertion tests.

### 4.33 `gaf-devtools`

**Purpose:** Inspector, profiler and hot reload protocol.

**Dependencies:** gaf-automation, gaf-diagnostics, gaf-style, gaf-render. **First slice:** M4.

**Public surface:** `InspectorSession`, `ReloadService`, `TraceSnapshot`.

**Implementation steps**

1. Implement versioned local transport.
2. expose tree/VM/binding/style inspection.
3. apply validated CSS/theme updates.
4. add GPU/resource and task metrics.
5. build inspector UI separately.

**Acceptance:** Reload preserves state; invalid edits rejected; bounded trace capture; production disabled by default.

### 4.34 `gaf-ai`

**Purpose:** AI-facing schemas and optional MCP adapter.

**Dependencies:** gaf-automation, gaf-testing. **First slice:** M9.

**Public surface:** `CapabilityManifest`, `AgentSession`, `ToolAdapter`.

**Implementation steps**

1. Generate JSON schemas from explicitly exposed VM commands.
2. add scoped authorization and confirmation policies.
3. expose inspection and scenario execution.
4. implement protocol adapter with audit.

**Acceptance:** Schema validity, unauthorized calls denied, destructive operation policy, no arbitrary eval.

### 4.35 `gaf`

**Purpose:** Public facade and composition root; optional provider and tooling features.

**Dependencies:** gaf-runtime, gaf-ui, gaf-controls, gaf-interaction, gaf-style, gaf-canvas, gaf-mvvm, gaf-binding, gaf-macros. **First slice:** M1.

**Public surface:** `Application`, `prelude`, `platform defaults`.

**Implementation steps**

1. Re-export stable APIs.
2. select target providers by feature.
3. wire host/view registry/render loop.
4. add optional media/browser/tooling features.
5. keep examples on facade only.

**Acceptance:** Minimal app compiles native/web; feature matrix; no provider types in ordinary API.

### 4.36 `gaf-cli`

**Purpose:** Developer CLI and project tooling.

**Dependencies:** gaf-testing, gaf-devtools. **First slice:** M4.

**Public surface:** `gaf new/dev/generate/test/profile/build/package`.

**Implementation steps**

1. Implement project manifest and templates.
2. invoke Cargo and web build tooling.
3. add dev watcher and test runner.
4. add profile comparison and packaging adapters.

**Acceptance:** Generated app builds; CLI exit codes; offline fixture tests; packaging smoke tests.

## 5. Foundational contracts and implementation conventions

The following Rust fragments are contract sketches, not compiled code. M0 must turn them into compiling prototypes before freezing the APIs.

### 5.1 Ownership, threading and asynchronous operations

Use a UI-local `Rc`-backed handle for controls and ViewModels; do not hold `RefCell` borrows across await. Keep thread-safe services behind `Arc` only where the contract requires it. UI mutations are scheduled on the dispatcher. A command takes a snapshot of inputs, awaits service work, and posts the result back to its owning scope. Reject stale results by operation generation and cancel on scope disposal. Native and browser local futures must not require `Send`.

```rust
pub type LocalFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;
pub trait Dispatcher {
    fn post(&self, action: Box<dyn FnOnce()>) -> Result<(), DispatchError>;
    fn is_current(&self) -> bool;
}
pub trait FileSystem {
    fn open_read(&self, file: FileReference)
        -> LocalFuture<'_, Result<Box<dyn AsyncReadStream>, PlatformError>>;
}
```

`FileReference` is an opaque provider-owned reference, not a path string; support display name, permission state and optional native path separately. A browser worker receives a named job and serializable inputs, not an arbitrary Rust closure captured from the UI thread. Native providers may also support typed closure jobs as an extension. The portable API uses named jobs and cancellation/progress messages. Explicitly define whether cancellation is cooperative, whether a task can be retried, and what happens on shutdown.

### 5.2 DI and application composition

Implement type-keyed factories first. Use explicit registration for trait objects and validate the declared dependency graph. Do not hold container locks while invoking user factories. Cache scoped instances in the scope, not in the root. Register disposal hooks for services with external resources. A scope cannot resolve after closing. The browser composition root substitutes platform implementations and loads configuration from bundled JSON or permitted network sources.

```rust
Application::builder()
    .use_platform_defaults()
    .use_configuration()
    .configure_services(|s| {
        s.add_singleton::<PhotoService>();
        s.add_transient::<MainViewModel>();
    })
    .register_view::<MainViewModel, MainView>()
    .run::<MainViewModel>();
```

Configuration precedence: framework defaults < appsettings.json < environment-specific JSON < user settings < environment/host overrides < command line. Treat arrays as replacement unless a source explicitly declares merge behavior. Never bundle secrets into WASM. Logging is structured; configuration changes must validate before replacing the active snapshot.

### 5.3 Properties, binding and ViewModels

Use generated static property descriptors with stable IDs, types, getter/setter functions, default binding mode, invalidation flags and exposure metadata. A control property stores its effective value and source; a binding connection owns its subscriptions. Do not store arbitrary string paths in the frame loop. Compile typed paths when possible; resolve dynamic paths once at attach time. Nested paths resubscribe when intermediate objects change.

```rust
#[derive(ViewModel, Injectable)]
struct MainViewModel {
    #[flatten]
    window: WindowViewModel,
    #[observable]
    search_text: String,
    #[inject]
    library: Arc<dyn PhotoLibraryService>,
}
Window::new().bind(vm.clone()).content(MainView::new());
TextBox::new().text(bind_two_way!(vm.search_text));
```

Proposed binding rules: explicit local value or explicit binding wins over convention-based mapping, regardless of builder call order; style is below local values; animation temporarily overrides the effective animatable value. A local explicit binding is itself a local value source, not a competing independent priority. Clearing it restores the next eligible source. `.bind(vm)` sets DataContext by default and maps only compatible declared properties; `.data_context(vm)` does not map properties. Unmatched VM fields are ignored; explicit incompatible mappings fail; convention type conflicts produce diagnostics and can fail in strict mode. Target metadata determines default mode. Never write a read-only source. Guard feedback loops with transaction/origin IDs and equality checks; preserve invalid user text while reporting conversion errors. Dispose subscriptions on unmount or rebind. Keep commands and validation on the VM, not the control.

### 5.4 Control lifecycle and rendering

```rust
pub trait Control {
    fn measure(&mut self, available: Size, cx: &mut LayoutContext) -> Size;
    fn arrange(&mut self, bounds: Rect, cx: &mut LayoutContext);
    fn paint(&self, cx: &mut RenderContext);
    fn on_event(&mut self, event: &UiEvent, cx: &mut EventContext);
}
```

Mount → establish scope/context → attach bindings and behaviors → style → measure → arrange → paint → compose → present. Unmount reverses ownership, cancels tasks and releases resources. Maintain separate logical, visual and semantic trees with stable IDs. Queue tree mutations during event dispatch. Frame scheduling: drain input and dispatcher work; flush reactive transactions; resolve dirty styles; layout dirty subtrees; rebuild dirty display lists; submit batched GPU work; present; publish diagnostics. Sleep when no work or animation is pending. Use RAII clip/transform scopes to prevent unbalanced state. Handle surface resize, zero-size/minimized surfaces and device loss explicitly.

RenderContext must expose rects, rounded rects, paths, text, images, transforms, clipping, shadows, layers and custom materials. Display lists store compact typed commands; preserve blending order and batch only compatible draws. Graphics handles include generation checks; defer destruction until GPU work completes. WGSL validation and shader compilation errors are surfaced without crashing the frame. Compute and advanced texture features require capabilities; WebGL2 fallback must never claim compute support.

### 5.5 CSS and themes

Publish a supported CSS property/selector matrix. First support type/class/id, descendant selectors, hover/focus/active/disabled, variables, colors, spacing, typography, borders, flex/grid and sizing. Then add transforms, transitions, keyframes, media queries and Tailwind output as tested. Test actual generated Tailwind CSS, not merely class names. Unsupported declarations produce actionable diagnostics. Default themes use semantic tokens; custom themes override tokens dynamically at app/window/subtree scope. Hot reload parses and validates a new stylesheet, swaps atomically, invalidates affected nodes and preserves ViewModel instances. Rust code reload initially means rebuild/restart, not unsafe runtime patching.

### 5.6 Virtualization and Canvas

```rust
pub trait VirtualDataSource<T> {
    fn count(&self) -> Option<usize>;
    fn key(&self, index: usize) -> Option<ItemKey>;
    fn fetch(&self, range: Range<usize>, cx: FetchContext)
        -> LocalFuture<'_, Result<DataPage<T>, DataError>>;
}
```

Unknown counts and unloaded keys are legal. Data pages carry generation and stable keys. Use bounded page caches, overscan, prefetch and cancellation; recycle realized controls by template type, reset state and bindings on reuse. Variable-size layout uses estimated sizes and a prefix-sum index; anchor the visible item when measurements change. Canvas uses tiled image sources and mip levels, prioritizes visible tiles, bounds CPU/GPU cache memory and never reuploads an entire image for pan/zoom. Provide GPU offscreen export with readback and explicit color-space/alpha conventions. Benchmark with synthetic and real fixtures.

### 5.7 Interaction and native hosting

Use an asynchronous dialog request with owner scope, presentation policy, typed result and cancellation. Framework dialogs are rendered in an overlay or separate Matrix window; native dialogs are OS-owned. A native popup window can host Matrix-rendered controls. Preserve focus, modal ownership, outside-click behavior and DPI-aware placement. Window decoration modes include System, Extended, Custom, Borderless and fullscreen state. Title bar supports native drag/resize regions, system buttons and platform snap/fullscreen where available. Browser providers return explicit unsupported errors or documented in-window equivalents. Do not silently substitute a native request when strict native presentation is requested.

### 5.8 Automation and scenarios

Expose only opt-in VM properties and commands; enforce type checks, command availability, validation and authorization. Register active VM instances weakly and scope by window/document. Dynamic calls are resolved from generated schemas; typed Rust calls share the same dispatch path. Control automation is secondary, used for input, binding and visual assertions. Never bypass application confirmation policy in production.

```yaml
version: 1
name: Import and verify
steps:
  - execute: { viewmodel: library, command: import_photos, args: { files: [fixture.jpg] } }
  - wait: { viewmodel: library, property: is_busy, equals: false, timeout_ms: 5000 }
  - assert: { viewmodel: library, property: photo_count, equals: 1 }
  - assert_view: { control: library.count, property: text, equals: "1" }
  - screenshot: { name: imported }
```

Every step has a timeout, trace ID, duration, status and structured failure. For commands awaiting dialogs, start without awaiting, respond to the dialog, then await the operation. Parallel suites use isolated processes or browser contexts, storage, DI scopes and fixture copies. Dependencies transfer explicit artifacts, not shared mutable UI state. Support deterministic clocks and event-driven waits rather than sleeps. AI/MCP access is opt-in, authenticated and audited; remote access disabled by default. No arbitrary code execution.

## 6. Implementation order and dependency gates

The crate inventory describes final dependencies, not a mandate to implement all downstream features before an early slice. Bootstrap with minimal compiling modules of the required contracts. For example, the facade initially wires only the host and renderer; later it adds UI and controls. Runtime starts with minimal configuration/task contracts; UI starts with minimal binding contracts. Testing starts with a test host, adding automation when available. Provider integrations for accessibility/media/browser are optional late modules; their final optional dependencies must be added explicitly to Cargo manifests. Split provider crates by OS or media backend only when the dependency footprint warrants it.

| Gate | Ordered work and demonstrable deliverable | Required exit test |
|---|---|---|
| M0 | Core, macros prototype, reactive, DI, platform and graphics contracts; spike native/WASM window and async ownership | Compile native and wasm; ADRs for ownership, providers, CSS and crate split |
| M1 | Diagnostics, minimal config/tasks/runtime; graphics/text providers, render engine, desktop/web providers, minimal facade | Same hello sample draws text/image and responds to resize on desktop and browser |
| M2 | Property store, minimal binding/MVVM contracts, layout/provider, UI tree, accessibility, Canvas | Interactive custom control, text input/IME spike, GPU shader and offscreen image test |
| M3 | Full DI/config/tasks, MVVM, binding, test host | Object binding window and text box; two-way validation; worker progress; headless tests |
| M4 | Style engine, themes, hot reload, CLI and minimal devtools transport | Runtime theme switch and CSS reload without losing VM state |
| M5 | Controls, templates, interaction, native dialogs, chrome and navigation | Accessible gallery, custom title bar, native picker and nested modal tests |
| M6 | Virtualization, collection controls, tiled Canvas optimization | Million logical items, bounded realization/cache, reproducible scroll benchmark |
| M7 | Media/browser contracts and provider integrations, desktop services | Video playback/seek and trusted embedded page theme sync; capability matrix |
| M8 | Automation, scenario runner, full inspector and profiling | VM-driven suite serial/parallel, screenshots, per-step traces and UI assertions |
| M9 | AI schema and MCP adapter, workflow support | Discover and invoke permitted commands; deny unauthorized calls |
| M10 | Pilot apps, packaging, security, accessibility, performance and API review | Native/web pilot acceptance, release artifacts, documented limitations |

### First sprint: concrete task sequence

1. Create workspace, shared lint config, CI and ADR template. Add only core, macros prototype, platform and graphics contracts initially.
2. Implement geometry, errors, cancellation, fake providers and conformance test harness. Run native and wasm compile checks.
3. Prototype a UI-local observable and generated property descriptor; prove two-way binding with a fake target and disposal.
4. Prototype DI singleton/scoped/transient and trait-object registration; prove native and browser-compatible local services.
5. Spike wgpu surface creation on Windows/macOS/Linux and browser WebGPU; document fallback capability and device loss.
6. Build one triangle/rectangle/text demo with portable graphics descriptors. Add frame timing and screenshot artifact.
7. Review ADRs and only then finalize crate names, public API signatures and dependency versions. Do not begin the full control library until the first vertical slice works.

## 7. External dependency ownership

| Adapter / subsystem | Candidate dependencies | Selection test |
|---|---|---|
| GPU | wgpu, WGSL, optional Lyon/Vello | Native/WebGPU/WebGL2 feature matrix, path quality, resource recovery |
| Desktop | winit, OS-specific bindings, native picker library | Custom chrome, popup ownership, IME, multi-monitor |
| Browser | wasm-bindgen, web-sys, js-sys | Canvas input, Fetch, workers, permissions, accessibility |
| Layout | Taffy | Flex/grid fixtures, intrinsic text measurement, incremental layout |
| Text | cosmic-text, Rustybuzz, font database | CJK, bidi, emoji, fallback, caret, WASM footprint |
| CSS | cssparser, Lightning CSS (evaluate) | Selector parsing, generated Tailwind fixture, diagnostics |
| Tasks | Tokio, Rayon or dedicated pools | Bounded queues, cancellation, UI responsiveness |
| Diagnostics/config | tracing, Serde, serde_json, YAML parser | Trace correlation, config merge, schema and redaction |
| Macros | syn, quote, proc-macro2, trybuild | Compile-time type checks and diagnostics |
| Accessibility | AccessKit and browser ARIA bridge | Screen-reader and keyboard tests |
| Media/browser | OS media APIs, GStreamer/FFmpeg optional, WebView2/WKWebView/WebKitGTK, HTML media/iframe | Codec/license review, compositing, sandbox and security |

No version is pinned in this document because compatibility and licensing have not been verified. M0 records selected versions, feature flags, license inventory and upgrade policy. Avoid leaking these dependencies through public signatures.

## 8. Testing, CI and performance acceptance

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` for the supported native feature set, `cargo test --workspace`, and target-specific `cargo check` for wasm32-unknown-unknown packages. Do not blindly build native-only CLI or provider crates for WASM. Use OS runners for native integration; browser tests run against a real browser, with software rendering only as a separate baseline. GPU tests must report skipped capabilities rather than false passes. Add dependency DAG checks, license audit, unsafe review, snapshot tests and release build size tracking.

| Workload | Proposed initial budget / invariant |
|---|---|
| Ordinary UI | 60 FPS target; p99 frame interval measured on named hardware |
| High refresh | 120 FPS target (8.33 ms interval), where supported |
| Idle | No continuous redraw without pending work |
| CSS reload | Target under 100 ms for reference stylesheet, measured separately from disk watch latency |
| Virtual list | 1M logical items, bounded realized nodes and cache; report p95/p99 frame time |
| Canvas | 100MP tiled image, no full texture upload on pan; report memory and upload bytes |
| Binding | 100k update microbenchmark, subscription leak checks, no per-frame name resolution |
| Background | CPU/IO workload while interacting; report input latency and dropped frames |
| E2E | Per-step wall time, correlated CPU/GPU spans, queue wait and failure artifacts |

Record hardware, OS, browser, driver, build mode, dataset, warmup and sample count. GPU timing is optional by capability; CPU submit time is not GPU execution time. CPU/GPU spans may overlap. Establish baseline before enforcing regression thresholds; use stable runners and repeat measurements. Store raw JSON and comparison reports in CI artifacts.

## 9. Coding-agent implementation protocol

Each task should specify crate, prerequisite ADR, allowed dependency edges, public API changes, test commands, acceptance criteria and documentation updates. Agents work on isolated branches/worktrees. Contract changes require review before downstream agents implement against them. Assign independent tasks in parallel only after shared contracts stabilize. Never merge generated stubs that report success without implementing behavior.

Suggested issue template:

```yaml
id: GAF-M0-CORE-001
crate: gaf-core
objective: Implement logical geometry and checked transforms
requires: []
allowed_dependencies: []
outputs: [public geometry API, unit tests, rustdoc]
acceptance:
  - round-trip transform property tests pass
  - native and wasm compile
  - no provider types in public API
verification: [cargo test -p gaf-core, cargo check -p gaf-core --target wasm32-unknown-unknown]
```

Definition of done per crate: public API documented, dependencies checked, error paths and disposal tested, native/WASM compatibility documented, contract tests passing, diagnostics integrated where applicable, no unresolved critical security or correctness issues. Update the compatibility matrix and ADRs when behavior changes. API examples in this specification must be replaced with tested examples as implementation proceeds.

## 10. Review decisions before implementation

Approve or revise the proposed crate granularity, Rust edition/MSRV, target OS/browser versions, public declarative syntax, UI-local handle model, strictness of object binding, CSS subset, default theme design, WebGL2 fallback tier, licensing, and first pilot app. The most important feasibility spikes are browser threading and storage, text editing/accessibility, native chrome, GPU resource abstraction, and typed macro ergonomics. These are open engineering decisions, not omissions to silently fill with assumptions.
