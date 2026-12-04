# Arquitectura

## Capas

| Capa | Ubicación | Responsabilidad |
|---|---|---|
| API pública | `src/system/`, `src/disk/`, `src/component/`, `src/gpu/`, `src/network/`, `src/user/` | Módulos de dominio tras feature flags. Cada uno expone sus tipos (`sinf::system::System`, `sinf::disk::Disks`, ...). |
| Tipos compartidos | `src/common/` | Tipos usados por más de un dominio (`DiskUsage`, `Uid`, `Gid`). |
| Backends de plataforma | `src/platform/` | Implementación y despacho por SO (`linux`, `freebsd`, `netbsd`, `windows`, `unknown`). |
| Soporte compartido | `src/platform/unix/`, `src/platform/apple/`, `src/platform/bsd/` | Código compartido entre backends (helpers libc, usuarios/grupos, internals Apple, helpers sysctl BSD). |
| Soporte | `src/support/` (`macros`, `errors`, `debug`, `utils`, `serde`, `impl_get_set`, `pci_ids`) | Utilidades transversales. |

Cada carpeta de dominio es independiente: al desactivar su feature de Cargo se
elimina el módulo completo, así que un fallo en un dominio no afecta a los demás.

## Flujo de módulos

```text
src/lib.rs
  ├── pub mod system;        // feature = "system"
  ├── pub mod disk;          // feature = "disk"
  ├── pub mod component;     // feature = "component"
  ├── pub mod gpu;           // feature = "gpu"
  ├── pub mod network;       // feature = "network"
  ├── pub mod user;          // feature = "user"
  ├── pub mod common;        // tipos compartidos
  ├── pub mod prelude;       // re-exports de conveniencia
  └── mod platform;          // cfg_select! elige un backend como `crate::sys`
        ├── linux/
        ├── freebsd/
        ├── netbsd/
        ├── windows/
        ├── unknown/
        ├── apple/           // macOS + iOS
        ├── bsd/             // helpers compartidos FreeBSD/NetBSD
        └── unix/            // helpers compartidos Unix
```

`src/platform/mod.rs` expone el backend elegido como `crate::platform::sys`.

La raíz de `src/` solo contiene `lib.rs` y `prelude.rs`; el resto son carpetas de dominio, plataforma o soporte.
Los módulos públicos de dominio llaman a `sys` y se mantienen independientes del SO.

Los backends grandes están divididos por responsabilidad:

- `linux/process/`: `inner`, `refresh`, helpers de parseo, escaneo fdinfo `gpu`, `status`, `tests`.
- `linux/system/`: `inner` (refresh), `info` (`/proc`, os-release), `tests`.
- `linux/cgroup/`: `limits`, `parse`, `types`, `tests`.
- `linux/cpu/`: parseo de `cpuinfo`, tablas ARM, `tests`.
- `linux/gpu/`: helpers `sysfs`, `nvidia`, `vulkan`.
- `windows/process/`, `windows/system/`, `apple/system/`, `apple/macos/process/`,
  `freebsd/system/`, `netbsd/system/`: `inner` (impl blocks) + tests.

## Dominios por plataforma

Cada backend implementa el mismo conjunto de dominios:

- `system`, `process`, `cpu`
- `disk`, `component`, `gpu`
- `network`
- `users`, `groups`
- `motherboard`, `product`

## Features

Las features de `Cargo.toml` seleccionan qué dominios se compilan. Ver
[features.md](features.md).

## Añadir una plataforma

1. Crear `src/platform/<nombre>/` con los módulos de dominio.
2. Registrarla en `src/platform/mod.rs` con `cfg_select!`.
3. Exponer el alias `sys` para que los módulos de dominio la usen.
4. Añadir stubs en `src/platform/unknown/` para objetivos no soportados.
