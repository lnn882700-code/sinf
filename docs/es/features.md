# Features y plataformas

## Features de Cargo

| Feature | Por defecto | Propósito |
|---|---|---|
| `component` | sí | Componentes de hardware y sensores. |
| `disk` | sí | Discos y uso de disco. |
| `gpu` | sí | Información de GPU. |
| `network` | sí | Interfaces de red y tráfico. |
| `system` | sí | Sistema, CPU, memoria y procesos. |
| `user` | sí | Usuarios y grupos. |
| `serde` | no | `Serialize`/`Deserialize` para tipos públicos. |
| `multithread` | no | Refresco en paralelo con `rayon`. |
| `apple-sandbox` | no | Evita APIs restringidas por Apple. |
| `apple-app-store` | no | Perfil App Store; activa `apple-sandbox`. |
| `linux-tmpfs` | no | Incluye puntos de montaje tmpfs en la lista de discos. |
| `debug` | no | Salida de depuración (`sinf_debug!`). |
| `unknown-ci` | no | Emula un objetivo no soportado en CI. |

Ejemplo:

```bash
cargo build --no-default-features --features system,disk
```

## Plataformas soportadas

| Plataforma | Backend |
|---|---|
| Linux / Android / Raspberry Pi | `src/platform/linux` |
| macOS / iOS | `src/platform/apple` (shared) |
| FreeBSD | `src/platform/freebsd` |
| NetBSD | `src/platform/netbsd` |
| FreeBSD + NetBSD helpers | `src/platform/bsd` |
| Windows | `src/platform/windows` |
| Otras | `src/platform/unknown` (stubs) |

Los objetivos no soportados compilan pero devuelven `Error::Unsupported` o datos vacíos.
