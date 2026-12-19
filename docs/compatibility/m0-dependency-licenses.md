# M0 dependency license inventory

Generated from `cargo metadata --format-version 1` for the committed
`Cargo.lock` on 2026-12-19. The companion
[`m0-dependency-license-inventory.csv`](m0-dependency-license-inventory.csv)
lists all 259 locked packages: 252 registry packages and seven workspace crates.

All registry packages report a license expression in Cargo metadata. The seven
workspace crates intentionally have no declared license yet; the repository
license remains an open decision and has not been inferred. This inventory is
metadata, not a legal review or an approval to distribute every feature.

The direct third-party dependencies selected for M0 (`wgpu`, `winit`,
`pollster`, `wasm-bindgen`, `wasm-bindgen-futures`, `web-sys`, `syn`, and
`quote`) declare MIT and/or Apache-2.0 licenses. The full transitive inventory
also contains other declared alternatives, including BSD, Zlib, Unlicense, and
LGPL-2.1-or-later. Review the exact locked feature graph and license conditions
before packaging a release.

Regenerate after changing dependencies or features:

```powershell
$metadata = cargo metadata --format-version 1 | ConvertFrom-Json
$inventory = $metadata.packages | Sort-Object name, version | Select-Object `
  @{Name='name';Expression={$_.name}}, `
  @{Name='version';Expression={$_.version}}, `
  @{Name='license';Expression={$_.license}}, `
  @{Name='source';Expression={if ($_.source) {$_.source} else {'workspace'}}}
$inventory | ConvertTo-Csv -NoTypeInformation |
  Set-Content docs\compatibility\m0-dependency-license-inventory.csv -Encoding utf8
```
