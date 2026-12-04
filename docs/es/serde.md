# Soporte de serde

Activa la feature `serde` para serializar y deserializar los tipos públicos.

```toml
[dependencies]
sinf = { version = "0.1", features = ["serde"] }
serde_json = "1"
```

```rust
use sinf::system::System;

if let Ok(mut sys) = System::new_all() {
    sys.refresh_all();
    println!("{}", serde_json::to_string(&sys).unwrap());
}
```

La mayoría de tipos públicos implementan `Serialize` y `Deserialize`. Los tipos
que no se pueden reconstruir a partir de datos (handles opacos de plataforma) se
serializan mediante su representación pública.

Nota: la feature `serde` se documentaba antes como fragmento a nivel de crate;
ahora se documenta aquí.
