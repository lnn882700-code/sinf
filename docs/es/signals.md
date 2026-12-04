# Señales

`Signal` es la lista de señales independiente de la plataforma. Las señales
realmente soportadas por el SO actual están en `SUPPORTED_SIGNALS`.

```rust
use sinf::{ system::Signal, system::SUPPORTED_SIGNALS };

println!("soportadas: {:?}", SUPPORTED_SIGNALS);
```

## Enviar señales

```rust
use sinf::{ system::Pid, system::System };

let mut sys = System::new().unwrap();
sys.refresh_processes();

if let Some(process) = sys.process(Pid::from(42)) {
    match process.kill_with(sinf::system::Signal::Kill) {
        Some(true) => println!("enviada"),
        Some(false) => println!("falló"),
        None => println!("señal no soportada"),
    }
}
```

`kill_and_wait` devuelve `Result<Option<ExitStatus>, KillError>` y espera al
proceso después de enviar la señal.

## Notas por plataforma

- Windows solo soporta un subconjunto pequeño de señales.
- Las señales no soportadas devuelven `None` desde `kill_with`.
- `KillError::SignalDoesNotExist` significa que la señal no está disponible.
