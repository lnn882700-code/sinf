# Reading process information

```rust,ignore
use sinf::system::{Pid, System};

let sys = System::new_all()?;
let Some(process) = sys.process(Pid::from(1337)) else {
    return Ok(());
};

println!("name:  {:?}", process.name());
println!("exe:   {:?}", process.exe());
println!("cmd:   {:?}", process.cmd());
println!("usage: {}%", process.cpu_usage());
println!("disk:  {:?}", process.disk_usage());
```

To stop a process and wait for it:

```rust,ignore
if process.kill() {
    let status = process.wait()?;
    println!("exited with {status:?}");
}
```

Processes are refreshed with `System::refresh_processes` or
`System::refresh_processes_specifics`. Some data (user, environment, cwd, root,
cmd) can be refreshed conditionally with `ProcessRefreshKind`.
