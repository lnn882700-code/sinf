# Features and platforms

## Cargo features

| Feature | Default | Purpose |
|---|---|---|
| `component` | yes | Hardware components and sensors. |
| `disk` | yes | Disks and disk usage. |
| `gpu` | yes | GPU information. |
| `network` | yes | Network interfaces and traffic. |
| `system` | yes | System, CPU, memory and processes. |
| `user` | yes | Users and groups. |
| `serde` | no | `Serialize`/`Deserialize` for public types. |
| `multithread` | no | Parallel refresh with `rayon`. |
| `apple-sandbox` | no | Avoid Apple-restricted APIs. |
| `apple-app-store` | no | App Store profile; enables `apple-sandbox`. |
| `linux-tmpfs` | no | Include tmpfs mount points in the disk list. |
| `debug` | no | Extra debug output (`sinf_debug!`). |
| `unknown-ci` | no | Emulate an unsupported target in CI. |

Example:

```bash
cargo build --no-default-features --features system,disk
```

## Supported platforms

| Platform | Backend |
|---|---|
| Linux / Android / Raspberry Pi | `src/platform/linux` |
| macOS / iOS | `src/platform/apple` (shared) |
| FreeBSD | `src/platform/freebsd` |
| NetBSD | `src/platform/netbsd` |
| FreeBSD + NetBSD helpers | `src/platform/bsd` |
| Windows | `src/platform/windows` |
| Others | `src/platform/unknown` (stubs) |

Unsupported targets compile but return `Error::Unsupported` or empty data.
