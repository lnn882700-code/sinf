# Architecture

## Layers

| Layer | Location | Responsibility |
|---|---|---|
| Public API | `src/system/`, `src/disk/`, `src/component/`, `src/gpu/`, `src/network/`, `src/user/` | Feature-gated domain modules. Each one exposes its own types (`sinf::system::System`, `sinf::disk::Disks`, ...). |
| Shared API types | `src/common/` | Types used by more than one domain (`DiskUsage`, `Uid`, `Gid`). |
| Platform backends | `src/platform/` | OS-specific implementations and dispatch (`linux`, `freebsd`, `netbsd`, `windows`, `unknown`). |
| Shared platform support | `src/platform/unix/`, `src/platform/apple/`, `src/platform/bsd/` | Code shared by several backends (libc helpers, users/groups, Apple internals, BSD sysctl helpers). |
| Support | `src/support/` (`macros`, `errors`, `debug`, `utils`, `serde`, `impl_get_set`, `pci_ids`) | Cross-cutting helpers. |

Every domain folder is independent: disabling its Cargo feature removes the
whole module, so a problem in one domain cannot affect the others.

## Module flow

```text
src/lib.rs
  ├── pub mod system;        // feature = "system"
  ├── pub mod disk;          // feature = "disk"
  ├── pub mod component;     // feature = "component"
  ├── pub mod gpu;           // feature = "gpu"
  ├── pub mod network;       // feature = "network"
  ├── pub mod user;          // feature = "user"
  ├── pub mod common;        // shared types
  ├── pub mod prelude;       // convenience re-exports
  └── mod platform;          // cfg_select! picks a backend as `crate::sys`
        ├── linux/
        ├── freebsd/
        ├── netbsd/
        ├── windows/
        ├── unknown/
        ├── apple/           // macOS + iOS
        ├── bsd/             // shared FreeBSD/NetBSD helpers
        └── unix/            // shared Unix helpers
```

`src/platform/mod.rs` exposes the selected backend as `crate::platform::sys`.

The `src/` root contains only `lib.rs` and `prelude.rs`; everything else lives in domain, platform or support folders.
The public domain modules call into `sys` and stay OS-independent.

Large backends are split by responsibility:

- `linux/process/`: `inner`, `refresh`, `parser` helpers, `gpu` fdinfo scan, `status`, `tests`.
- `linux/system/`: `inner` (refresh logic), `info` (`/proc`, os-release), `tests`.
- `linux/cgroup/`: `limits`, `parse`, `types`, `tests`.
- `linux/cpu/`: `cpuinfo` parsing, ARM tables, `tests`.
- `linux/gpu/`: `sysfs` helpers, `nvidia`, `vulkan`.
- `linux/component/`: `helpers` (hwmon parsing), `tests`.
- `linux/disk/`: `helpers` (device/mount parsing), `stats` (/proc/diskstats), `tests`.
- API domains: `disk/{drive,disks,kind}`, `component/{sensor,components}`, `user/{account,group,users,groups}`.
- `windows/process/`, `windows/system/`, `apple/system/`, `apple/macos/process/`,
  `freebsd/system/`, `netbsd/system/`: `inner` (impl blocks) + tests.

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
3. Provide the `sys` alias so the domain modules can reach it.
4. Add stubs in `src/platform/unknown/` for unsupported targets.
