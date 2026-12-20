# M1 status

M1 is in progress. The milestone exit test—the same Hello application drawing
text and an image and responding to resize on desktop and browser—has not yet
been met.

| Component | Current slice | Native Windows | WASM |
|---|---|---|---|
| Diagnostics | Local span events, explicit redaction, bounded sink | Unit tested | Compiles |
| Runtime | Synchronous headless host, cancellation, rollback, shutdown | Unit tested | Compiles |
| Text and rendering | Not implemented | Not verified | Not verified |
| Desktop, web and graphics providers | M0 example spike only; no reusable provider | M0 spike only | M0 spike only |
| `gaf` facade and Hello application | Not implemented | Not verified | Not verified |

The host does not yet support asynchronous lifecycle hooks, nested application
scopes, configuration, or scheduling. Diagnostics do not yet provide sampling,
metrics, or JSON export. Browser runtime behavior has not been tested for these
new crates; a WASM compilation check is not a browser test.
