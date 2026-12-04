// Take a look at the license at the top of the repository in the LICENSE file.

use super::System;
use crate::{Error, LoadAvg, SystemInner};

impl System {
    /// Returns the system uptime in seconds.
    pub fn uptime() -> Result<u64, Error> {
        SystemInner::uptime()
    }

    /// Returns the time the system booted, in seconds since the UNIX epoch.
    pub fn boot_time() -> Result<u64, Error> {
        SystemInner::boot_time()
    }

    /// Returns the system load average.
    ///
    /// Currently not working on **Windows**.
    pub fn load_average() -> Result<LoadAvg, Error> {
        SystemInner::load_average()
    }

    /// Returns the system name. The value depends on the platform; see [`System`].
    pub fn name() -> Result<String, Error> {
        SystemInner::name()
    }

    /// Returns the kernel version. The value depends on the platform; see [`System`].
    pub fn kernel_version() -> Result<String, Error> {
        SystemInner::kernel_version()
    }

    /// Returns the OS version. On macOS this is the OS version (15.1) rather
    /// than the kernel version. See [`System`] for platform examples.
    pub fn os_version() -> Result<String, Error> {
        SystemInner::os_version()
    }

    /// Returns the long OS version. See [`System`] for platform examples.
    pub fn long_os_version() -> Result<String, Error> {
        SystemInner::long_os_version()
    }

    /// Returns the distribution ID defined by os-release, or
    /// [`std::env::consts::OS`].
    ///
    /// See also
    /// - <https://www.freedesktop.org/software/systemd/man/os-release.html#ID=>
    /// - <https://doc.rust-lang.org/std/env/consts/constant.OS.html>
    pub fn distribution_id() -> String {
        SystemInner::distribution_id()
    }

    /// Returns the distribution IDs of operating systems closely related to the
    /// local one with respect to packaging and programming interfaces. These are
    /// the OS identifiers the local OS derives from.
    ///
    /// See also
    /// - <https://www.freedesktop.org/software/systemd/man/latest/os-release.html#ID_LIKE=>
    pub fn distribution_id_like() -> Vec<String> {
        SystemInner::distribution_id_like()
    }

    /// Returns the kernel name and version formatted as a single string.
    /// Any unavailable information is replaced with `"unknown"`. See [`System`]
    /// for platform examples.
    ///
    /// [distribution_id]: System::distribution_id
    /// [kernel_version]: System::kernel_version
    pub fn kernel_long_version() -> Result<String, Error> {
        let Some(kernel_name) = SystemInner::kernel_name() else {
            return Err(Error::Unsupported);
        };
        let kernel_version = System::kernel_version();
        let kernel_version = kernel_version.as_deref().unwrap_or("Unknown");
        Ok(if cfg!(windows) {
            format!("{kernel_name} OS Build {kernel_version}")
        } else {
            format!("{kernel_name} {kernel_version}")
        })
    }

    /// Returns the system hostname, resolved via DNS.
    pub fn host_name() -> Result<String, Error> {
        SystemInner::host_name()
    }

    /// Returns the CPU architecture (for example, x86, amd64, or aarch64).
    pub fn cpu_arch() -> String {
        SystemInner::cpu_arch().unwrap_or_else(|| std::env::consts::ARCH.to_owned())
    }

    /// Returns the number of physical CPU cores.
    ///
    /// With multiple CPUs, the result combines the physical core count of all
    /// CPUs.
    pub fn physical_core_count() -> Result<usize, Error> {
        SystemInner::physical_core_count()
    }

    /// Returns the default maximum number of open files for a process.
    pub fn open_files_limit() -> Result<usize, Error> {
        SystemInner::open_files_limit()
    }
}
