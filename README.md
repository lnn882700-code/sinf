# sinf [![][img_crates]][crates] [![][img_doc]][doc]

`sinf` reads the state of a system and exposes it as typed Rust values. It
covers processes, CPUs, memory, disks, components, GPUs, networks and users,
with a backend for each supported operating system.

Source code: <https://github.com/rscluster/sinf>

The technical documentation is available in English and Spanish under `docs/`.

## Supported OSes

`sinf` currently supports the following operating systems, listed alphabetically:

 * Android
 * FreeBSD
 * NetBSD
 * iOS
 * Linux
 * macOS
 * Raspberry Pi
 * Windows

On other targets the crate still compiles, but the API returns empty data or
`Error::Unsupported`.

The minimum supported Rust version is **1.95**.

## Modules

The public API is organized by domain. Each module is enabled by its Cargo
feature, so a build only contains the code for the domains it uses:

| Module | Feature | Main types |
|---|---|---|
| `sinf::system` | `system` | `System`, `Process`, `Cpu`, `Pid`, `RefreshKind`, `Signal` |
| `sinf::disk` | `disk` | `Disks`, `Disk`, `DiskKind`, `DiskRefreshKind` |
| `sinf::component` | `component` | `Components`, `Component` |
| `sinf::gpu` | `gpu` | `Gpus`, `Gpu`, `PCI` |
| `sinf::network` | `network` | `Networks`, `NetworkData`, `MacAddr`, `IpNetwork` |
| `sinf::user` | `user` | `Users`, `User`, `Groups`, `Group` |
| `sinf::common` | shared | `DiskUsage`, `Uid`, `Gid` |

`sinf::prelude` re-exports the most commonly used types and `sinf::Error` is
available at the crate root.

## Usage

Most values are derived from the difference between two readings, so always
refresh an object before reading it. For the same reason, keep a single
[`System`] instance alive for the lifetime of the program instead of rebuilding
it on every query.

The following sample covers the main entry points:

```rust,ignore
use sinf::{ component::Components, disk::Disks, network::Networks, system::System };

// Use `new_all` so that the CPU and process lists are populated.
println!("=> system:");

// Static system information:
println!("System name:             {:?}", System::name());
println!("System kernel version:   {:?}", System::kernel_version());
println!("System OS version:       {:?}", System::os_version());
println!("System host name:        {:?}", System::host_name());

if let Ok(mut sys) = System::new_all() {
    // Refresh every enabled domain before reading.
    sys.refresh_all();

    // Memory and swap:
    println!("total memory: {} bytes", sys.total_memory());
    println!("used memory : {} bytes", sys.used_memory());
    println!("total swap  : {} bytes", sys.total_swap());
    println!("used swap   : {} bytes", sys.used_swap());

    // CPU count:
    println!("NB CPUs: {}", sys.cpus().len());

    // Processes: identifier, name and disk usage:
    for (pid, process) in sys.processes() {
        println!("[{pid}] {:?} {:?}", process.name(), process.disk_usage());
    }
}

// Disks:
println!("=> disks:");
if let Ok(disks) = Disks::new_with_refreshed_list() {
    for disk in &disks {
        println!("{disk:?}");
    }
}

// Network interfaces: accumulated received and transmitted bytes.
if let Ok(networks) = Networks::new_with_refreshed_list() {
    println!("=> networks:");
    for (interface_name, data) in &networks {
        println!(
            "{}: {} B (down) / {} B (up)",
            interface_name.display(),
            data.total_received(),
            data.total_transmitted(),
        );
        // For the delta since the previous `Networks::refresh`, use `received`
        // and `transmitted`.
    }
}

// Components and temperatures:
if let Ok(components) = Components::new_with_refreshed_list() {
    println!("=> components:");
    for component in &components {
        println!("{component:?}");
    }
}
```

Every object that reports changing data has a matching refresh method. CPU usage,
for example, requires two samples:

```rust,ignore
use sinf::system::System;

let Ok(mut sys) = System::new() else { return };

loop {
    sys.refresh_cpu_usage();
    for cpu in sys.cpus() {
        print!("{}% ", cpu.usage());
    }
    // CPU usage is computed from the interval between two reads.
    std::thread::sleep(sinf::system::MINIMUM_CPU_UPDATE_INTERVAL);
}
```

The `multithread` feature, disabled by default, lets `sinf` query information on
more than one thread. It improves throughput but can increase memory use on some
platforms, macOS in particular.

### Good practice and performance

Most programs need only part of the available information. Prefer the
`refresh_specifics(...)` methods and request only the domains you use; the
performance difference is significant.

Reuse one `System` instance for the whole program. Many values depend on a
previous measurement — CPU usage is the clearest case — and the first refresh has
to allocate the structures for every process, which is the most expensive pass.

### Running on Raspberry Pi

Cross-compilation is usually more practical than building on the device itself.
Install the ARM toolchain first; on Ubuntu:

```bash
> sudo apt-get install gcc-arm-linux-gnueabihf
```

Then configure Cargo to use the corresponding toolchain:

```bash
cat << EOF > ~/.cargo/config
[target.armv7-unknown-linux-gnueabihf]
linker = "arm-linux-gnueabihf-gcc"
EOF
```

Finally, add the target and build:

```bash
rustup target add armv7-unknown-linux-gnueabihf
cargo build --target=armv7-unknown-linux-gnueabihf
```

### Linux on Docker and Windows Subsystem for Linux

Virtualized Linux environments, including Docker and WSL, do not expose host
hardware through `/sys/class/hwmon` or `/sys/class/thermal`. Component queries
may therefore return no data, or data that does not match the host.

### Binaries inside the macOS or iOS sandbox

Apple restricts the APIs that may be linked into binaries distributed through
the App Store. `sinf` does not satisfy those restrictions by default. Enable the
`apple-app-store` feature to disable the prohibited APIs; it also enables
`apple-sandbox`. For sandboxed applications distributed outside the App Store,
`apple-sandbox` can be enabled on its own to avoid runtime policy violations.

### How it works

The `docs/` directory contains the technical documentation, in English and
Spanish, describing how `sinf` collects information on each platform.

### Running tests

System-information tests are sensitive to concurrent system activity. Running
them with a single test thread gives the most reliable results:

```bash
cargo test -- --test-threads=1
```

### Benchmarks

The benchmarks require a nightly toolchain:

```bash
> cargo bench
```

## License

This project is distributed under the GNU General Public License, version 3 or
later (`GPL-3.0-or-later`). The full text is in `LICENSE`.

[img_crates]: https://img.shields.io/crates/v/sinf.svg
[img_doc]: https://img.shields.io/badge/rust-documentation-blue.svg

[crates]: https://crates.io/crates/sinf
[doc]: https://docs.rs/sinf/
