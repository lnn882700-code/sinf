# IDs de proceso

`Pid` es un envoltorio transparente sobre el tipo de identificador de proceso de
la plataforma.

| Plataforma | Tipo subyacente |
|---|---|
| Linux, Android, macOS, iOS, FreeBSD, NetBSD | `pid_t` |
| Windows | `usize` |
| Objetivos no soportados | `usize` |

## Conversiones

```rust
use sinf::system::Pid;

let pid = Pid::from(1337);
let pid = Pid::from_u32(1337);
let raw: u32 = pid.as_u32();
```

`Pid` implementa `Clone`, `Copy`, `Hash`, `Ord`, `Display` y `FromStr`.

## Proceso actual

```rust
use sinf::system::get_current_pid;

match get_current_pid() {
    Ok(pid) => println!("pid actual: {pid}"),
    Err(e) => println!("no soportado: {e}"),
}
```

`get_current_pid` devuelve `Error::Unsupported` en objetivos no soportados.
