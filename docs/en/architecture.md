# Architecture

## Layers

| Layer | Location | Responsibility |
|---|---|---|
| Public API | `src/common/` | Stable types and methods (`System`, `Process`, `Cpu`, `Disk`, `Network`, `Component`, `Gpu`, `User`). |
| Platform backends | `src/platform/` | OS-specific implementations and dispatch (`unix`, `windows`, `unknown`). |
| Support | `src/errors.rs`, `debug.rs`, `macros.rs`, `utils.rs`, `serde.rs`, `pcis.rs` | Cross-cutting helpers. |

## Module flow

```text
src/lib.rs
  └── mod platform;            // cfg_select! picks a backend
        ├── platform/unix/     // apple, bsd, linux
        ├── platform/windows/
        └── platform/unknown/
  └── mod common;              // public API types
```

`src/platform/mod.rs` exposes the selected backend as `crate::platform::sys`.
The public API in `src/common` calls into `sys` and stays OS-independent.

## Platform domains

Each backend implements the same domain split:

- `system`, `process`, `cpu`
- `disk`, `component`, `gpu`
- `network`
- `users`, `groups`
- `motherboard`, `product`

## Feature gating

`Cargo.toml` features select which domains are compiled. See
[features.md](features.md).

## Adding a platform

1. Create `src/platform/<name>/` with the domain modules.
2. Register it in `src/platform/mod.rs` with `cfg_select!`.
3. Provide the `sys` alias so `src/common` can reach it.
4. Add stubs in `src/platform/unknown/` for unsupported targets.
