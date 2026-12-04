# Arquitectura

## Capas

| Capa | Ubicación | Responsabilidad |
|---|---|---|
| API pública | `src/common/` | Tipos y métodos estables (`System`, `Process`, `Cpu`, `Disk`, `Network`, `Component`, `Gpu`, `User`). |
| Backends de plataforma | `src/platform/` | Implementación y despacho por SO (`unix`, `windows`, `unknown`). |
| Soporte | `src/errors.rs`, `debug.rs`, `macros.rs`, `utils.rs`, `serde.rs`, `pcis.rs` | Utilidades transversales. |

## Flujo de módulos

```text
src/lib.rs
  └── mod platform;            // cfg_select! elige un backend
        ├── platform/unix/     // apple, bsd, linux
        ├── platform/windows/
        └── platform/unknown/
  └── mod common;              // tipos de la API pública
```

`src/platform/mod.rs` expone el backend elegido como `crate::platform::sys`.
La API pública de `src/common` llama a `sys` y se mantiene independiente del SO.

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
3. Exponer el alias `sys` para que `src/common` la use.
4. Añadir stubs en `src/platform/unknown/` para objetivos no soportados.
