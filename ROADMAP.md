# sinf roadmap

Build a Rust library for querying system information across operating systems. Start with the data XFetch actually consumes. Extend coverage as each platform gains a reliable test environment. This is a proposed plan. Confirm the current API, dependencies and platform support before assigning milestones.

## Phase 0 — Establish the baseline

- Record the upstream revision used during development. Identify inherited files, tests and docs. Restore the applicable copyright and license notices before publishing or updating a public release. The upstream `sysinfo` project uses the MIT license. Keep its notice on copied or substantially derived portions, and record any other applicable notices. [Upstream repository](https://github.com/GuillaumeGomez/sysinfo) · [MIT license terms](https://opensource.org/license/mit)
- Inventory the metrics XFetch reads, the backends already implemented in `sinf`, and the default and optional dependency trees. Record the current test results as the baseline.
- Triage upstream issues by applicability and impact. Link an upstream issue when its behavior matters to `sinf`, and turn the smallest relevant case into a regression test.

## Phase 1 — Define the API and prove the Linux backend

- Separate shared types from platform-specific data collection. Group capabilities by OS, architecture and runtime environment, including containers and restricted sessions where relevant.
- Start with the XFetch inventory. Likely candidates include OS identity, uptime, CPU, memory and disks. Add process, network, GPU and sensor data when a consumer needs them.
- Define units, refresh behavior and what callers receive for unsupported, inaccessible and temporarily unavailable data. CPU and network rates need explicit sampling behavior. A missing metric should remain distinguishable from a measured zero.
- Aim for native runtime tests on Linux x86_64 and aarch64. Document the capabilities verified on each target.

## Phase 2 — Expand platform coverage

The table describes proposed priorities. Audit the current tree to determine what is already implemented, what compiles and what has passed native runtime tests.

| Target | Proposed priority | Evidence required |
| --- | --- | --- |
| Linux x86_64 and aarch64 | First | Run the shared contract tests natively on each architecture. Cover a container and a standard Linux environment. |
| macOS and Windows | Next | Test the XFetch metrics against native OS interfaces. List the architectures tested separately. |
| Android and Termux | Evaluate | Run on a device or emulator and document restricted metrics. |
| FreeBSD, NetBSD and iOS | Evaluate individually | Record the demand, available test environment and first useful set of metrics before committing to support. |
| Raspberry Pi | Linux hardware coverage | Confirm the Linux architecture and test board-specific sensors or hardware data on a representative device if needed. |

Upstream's platform list is a comparison point for the audit. [Upstream platform reference](https://github.com/GuillaumeGomez/sysinfo#supported-oses)

## Test depth and release criteria

| Level | What it covers | When to run |
| --- | --- | --- |
| Unit and fixture tests | Parsing, normalization and unit conversions. Include empty, incomplete and malformed input, boundary values and counter resets where relevant. | Every PR. |
| Backend contract tests | Exercise the same public behaviors on native runners. Check units, bounds, refresh behavior and missing-data semantics. Avoid assertions about live CPU load or exact memory usage. | Every PR on verified targets. Record compile-only coverage separately. |
| Integration and regression tests | Compare selected metrics with a documented native source. Exercise restricted environments and record a regression case for each fixed bug. If the C API is shipped, compile and run a minimal C consumer. | Every PR where the environment is available. Use a scheduled or release job for hardware-specific cases. |
| Consumer and performance tests | Compare XFetch output for affected fields using fixtures and representative live runs. Record binary size and collection time using the same machine and workload. | Before changing XFetch's default provider and before major backend changes. |

Require formatting, lint and applicable test jobs on PRs. Before declaring a target supported, require a native run for each advertised capability and record any limitations in the platform matrix.

## Phase 3 — Reduce dependencies deliberately

- Measure direct and transitive dependencies for the default build and each optional feature. Separate runtime, build and test dependencies.
- Define the medium-term milestone as zero third-party runtime crates for the default build on the initial targets, subject to the audit. Track optional features separately. Decide explicitly whether the long-term goal also includes build and test dependencies.
- Open one issue per dependency candidate. Record what it provides, the native or standard-library replacement, platform coverage, and the effect on maintenance and performance. Review any native interface and its safety assumptions before replacing a library that already handles them.
- Verify progress with `cargo tree` for the relevant targets and feature sets. Keep an exception documented when removal creates a larger maintenance burden or loses required behavior.

## Phase 4 — Pilot sinf in XFetch

- Add a small adapter behind an opt-in feature and keep the existing provider available during evaluation.
- Compare behavior for every field XFetch uses on its supported targets. Document intentional differences and agree on acceptable size and performance changes before switching defaults.
- Remove the direct `sysinfo` dependency only after the parity tests pass and maintainers agree on the migration. Verify the default dependency tree and document the rollout.

## Proposed first issues

| Issue | Suggested labels | Done when |
| --- | --- | --- |
| Audit code provenance and restore required notices | `licensing`, `release` | Upstream revision and inherited files are recorded, and applicable notices are present. |
| Inventory the system metrics XFetch consumes | `api`, `xfetch` | Each call maps to a metric, unit and required platform. |
| Define backend contracts and platform tiers | `api`, `platforms` | The matrix distinguishes compile coverage from runtime verification and documents missing-data behavior. |
| Add fixture and native Linux contract tests | `testing`, `ci` | x86_64 and aarch64 run the shared suite, with regression cases for the initial metrics. |
| Audit default and optional runtime dependencies | `dependencies`, `roadmap` | A baseline and one scoped issue per viable removal are recorded. |
| Prototype a sinf provider for XFetch | `xfetch`, `integration` | An opt-in adapter and an output comparison exist for the first supported target. |
