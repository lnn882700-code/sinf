# Signals

`Signal` is the platform-independent list of signals. The signals actually
supported by the current OS are in `SUPPORTED_SIGNALS`.

```rust
use sinf::{ system::Signal, system::SUPPORTED_SIGNALS };

println!("supported: {:?}", SUPPORTED_SIGNALS);
```

## Sending signals

```rust
use sinf::{ system::Pid, system::System };

let mut sys = System::new().unwrap();
sys.refresh_processes();

if let Some(process) = sys.process(Pid::from(42)) {
    match process.kill_with(sinf::system::Signal::Kill) {
        Some(true) => println!("sent"),
        Some(false) => println!("failed"),
        None => println!("unsupported signal"),
    }
}
```

`kill_and_wait` returns `Result<Option<ExitStatus>, KillError>` and waits for
the process after sending the signal.

## Platform notes

- Windows only supports a small subset of signals.
- Unsupported signals return `None` from `kill_with`.
- `KillError::SignalDoesNotExist` means the signal is not available.
