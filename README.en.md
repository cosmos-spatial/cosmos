# COSMOS

**Canonical Organization of Spatial Models, Operations and Structures**

[简体中文](README.md) · English · [Release notes (中文)](CHANGELOG.md) · [Interface guide (中文)](docs/平面几何能力与接口.md) · [C SDK](include/cosmos/README.md) · [Architecture and specifications](docs/README.md)

COSMOS is an exact planar geometry kernel for PCB, EDA, and CAM software. It represents board outlines, copper, traces, and holes using points, line segments, circular arcs, and closed regions. A versioned C ABI exposes the Rust kernel’s operations and results.

> From Shape to Order, from Order to Space.

## Geometry capabilities

| Capability | Use |
|---|---|
| Point sets, curves, and regions | Construct planar objects and read their boundaries, holes, and connected components |
| Set operations | Compute union, intersection, difference, and symmetric difference, including multi-region combinations and ordered material operations |
| Material and provenance | Combine traces, arcs, and pads of different widths, select material by coverage depth, and trace finished edges and contacts to their sources |
| Spatial relations and measurement | Classify interior and boundary relations, locate copper islands and holes, and measure boundary clearance, area, perimeter, and gaps in a projection |
| [Static scenes](scripts/bridge/scene.c) | Find neighbors and check clearance, exclusion, and enclosure rules. Each conflict identifies the objects and the rule. For two nonempty materials, the report also supplies an exact nearest-point pair. |
| Directed paths | Identify transitions and shared edges in input order. Measure travel within a material component or along a single [continuous run](scripts/bridge/wire-runs.c). |
| Manufacturing constructions | Buffer traces, offset material, and compute Minkowski sums and constrained Delaunay meshes within their supported domains |

When two copper regions share an edge, their ordinary intersection contains that edge and their regularized area intersection is empty. An intersection dimension query distinguishes point contact, edge contact, and area overlap. Applications can compare geometric measurements with their own process thresholds.

A trace that doubles back along a copper edge illustrates two useful length queries. The geometric support counts the shared segment once. Travel length counts both passes. See the [C11 example](scripts/bridge/wire-visit-length.c).

## Precision and supported domains

- The default length unit is one nanometre. Each operation defines its input domain, representable constructions, and output types.
- Intermediate geometry preserves exact values and analytic circular arcs. Export to a manufacturing grid is explicit and follows a separate conversion contract.
- Candidate construction and independent checking have separate responsibilities. Operations report invalid input, insufficient resources, and cancellation through their documented status values. See the [specifications](docs/README.md) and [public headers](include/cosmos/cosmos.h) for the operation contracts and implemented entry points.

## Build and use the C SDK

Use an x64 MSVC developer shell on Windows with PowerShell 7, the Windows SDK, and an MSVC Rust toolchain supporting Edition 2024. Run these commands from the repository root.

```powershell
cargo check --workspace --all-targets --locked --offline
pwsh -NoProfile -File ./scripts/bridge/package.ps1
pwsh -NoProfile -File ./scripts/bridge/verify.ps1 -Configuration Both
```

The SDK is written to `out/sdk/cosmos-c-v1-windows-x64/`. The file `VERSION.txt` identifies the COSMOS release. The `examples/` directory contains standalone C11 programs. Include `<cosmos/cosmos.h>`, link `lib/cosmos.dll.lib`, and put `bin/cosmos.dll` alongside the executable. [C11 shared-edge example](include/cosmos/README.md) · [Build and verification](scripts/README.md) · [C ABI guide](crates/cosmos-ffi/README.md)

## License

COSMOS source code, SDK, and documentation are available under `MIT OR Apache-2.0`, at your option. Separately identified material follows its applicable terms. [MIT](LICENSE-MIT) · [Apache-2.0](LICENSE-APACHE)
