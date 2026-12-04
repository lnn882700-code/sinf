// Take a look at the license at the top of the repository in the LICENSE file.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::ExitStatus;

use crate::common::DiskUsage;
use crate::{CpuInner, Error, Gid, MotherboardInner, ProcessInner, ProductInner, SystemInner, Uid};

mod pid;
mod refresh;
mod types;

pub use pid::Pid;
pub use refresh::{
    CpuRefreshKind, MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate, RefreshKind,
    UpdateKind,
};
pub use types::{CGroupLimits, KillError, LoadAvg, ProcessStatus, Signal, ThreadKind};

/// Holds system information such as processes, memory and CPU.
///
/// Newer Android versions restrict the system information available to a
/// non-system application, so CPU information might be unavailable.
///
/// ```
/// use sinf::System;
///
/// match System::new_all() {
///     Ok(system) => println!("System: {system:?}"),
///     Err(error) => println!("Failed to initialize system: {error:?}"),
/// }
/// ```
pub struct System {
    pub(crate) inner: SystemInner,
}

impl System {
    /// Creates a [`System`] instance with nothing loaded.
    ///
    /// A refresh method, such as [`refresh_all`], loads the information.
    ///
    /// [`System`]: crate::System
    /// [`refresh_all`]: #method.refresh_all
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// let Ok(s) = System::new() else {
    ///     println!("Failed to initialize `System`");
    ///     return;
    /// };
    /// ```
    pub fn new() -> Result<Self, Error> {
        Self::new_with_specifics(RefreshKind::nothing())
    }

    /// Creates a [`System`] instance with everything loaded.
    ///
    /// Equivalent to [`System::new_with_specifics`]`(`[`RefreshKind::everything`]`())`.
    ///
    /// [`System`]: crate::System
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// let Ok(s) = System::new_all() else {
    ///     println!("Failed to initialize `System`");
    ///     return;
    /// };
    /// ```
    pub fn new_all() -> Result<Self, Error> {
        Self::new_with_specifics(RefreshKind::everything())
    }

    /// Creates a [`System`] instance and refreshes the data selected by the
    /// given [`RefreshKind`].
    ///
    /// [`System`]: crate::System
    ///
    /// ```
    /// use sinf::{ProcessRefreshKind, RefreshKind, System};
    ///
    /// // We want to only refresh processes.
    /// if let Ok(mut system) = System::new_with_specifics(
    ///      RefreshKind::nothing().with_processes(ProcessRefreshKind::everything()),
    /// ) {
    /// # if !cfg!(feature = "apple-sandbox") {
    ///     assert!(!system.processes().is_empty());
    /// # }
    /// }
    /// ```
    pub fn new_with_specifics(refreshes: RefreshKind) -> Result<Self, Error> {
        let mut s = Self {
            inner: SystemInner::new()?,
        };
        s.refresh_specifics(refreshes);
        Ok(s)
    }

    /// Refreshes the domains selected by the given [`RefreshKind`]. It calls the
    /// corresponding refresh methods.
    ///
    /// Dead processes are removed when [`RefreshKind::processes`] returns `Some`.
    /// To keep dead processes, call [`System::refresh_processes_specifics`]
    /// directly.
    ///
    /// ```
    /// use sinf::{ProcessRefreshKind, RefreshKind, System};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     // Let's just update processes:
    ///     s.refresh_specifics(
    ///         RefreshKind::nothing().with_processes(ProcessRefreshKind::everything()),
    ///     );
    /// }
    /// ```
    pub fn refresh_specifics(&mut self, refreshes: RefreshKind) {
        if let Some(kind) = refreshes.memory() {
            self.refresh_memory_specifics(kind);
        }
        if let Some(kind) = refreshes.cpu() {
            self.refresh_cpu_specifics(kind);
        }
        if let Some(kind) = refreshes.processes() {
            self.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        }
    }

    /// Refreshes all system and process information.
    ///
    /// Equivalent to `system.refresh_specifics(RefreshKind::everything())`.
    ///
    /// See [`ProcessRefreshKind::everything`] for the process fields this call
    /// updates.
    ///
    /// Dead processes are removed. To keep dead processes, call
    /// [`System::refresh_processes_specifics`] directly.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(mut s) = System::new() {
    ///     s.refresh_all();
    /// }
    /// ```
    pub fn refresh_all(&mut self) {
        self.refresh_specifics(RefreshKind::everything());
    }

    /// Refreshes RAM and SWAP usage.
    ///
    /// Equivalent to `system.refresh_memory_specifics(MemoryRefreshKind::everything())`.
    ///
    /// To refresh only one of them, use [`System::refresh_memory_specifics`].
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(mut s) = System::new() {
    ///     s.refresh_memory();
    /// }
    /// ```
    pub fn refresh_memory(&mut self) {
        self.refresh_memory_specifics(MemoryRefreshKind::everything())
    }

    /// Refreshes the selected system memory information.
    ///
    /// ```no_run
    /// use sinf::{MemoryRefreshKind, System};
    ///
    /// if let Ok(mut s) = System::new() {
    ///     s.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    /// }
    /// ```
    pub fn refresh_memory_specifics(&mut self, refresh_kind: MemoryRefreshKind) {
        self.inner.refresh_memory_specifics(refresh_kind)
    }

    /// Refreshes CPU usage.
    ///
    /// The first call is very likely inaccurate. CPU usage is derived from the
    /// previous reading, so call this method at least twice, with an interval
    /// between calls (about 200 ms; see [`MINIMUM_CPU_UPDATE_INTERVAL`]).
    ///
    /// Equivalent to
    /// `system.refresh_cpu_specifics(CpuRefreshKind::nothing().with_usage())`.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     // Wait a bit because CPU usage is based on diff.
    ///     std::thread::sleep(sinf::MINIMUM_CPU_UPDATE_INTERVAL);
    ///     // Refresh CPUs again.
    ///     s.refresh_cpu_usage();
    /// }
    /// ```
    ///
    /// [`MINIMUM_CPU_UPDATE_INTERVAL`]: crate::MINIMUM_CPU_UPDATE_INTERVAL
    pub fn refresh_cpu_usage(&mut self) {
        self.refresh_cpu_specifics(CpuRefreshKind::nothing().with_usage())
    }

    /// Refreshes CPU frequency information.
    ///
    /// Equivalent to
    /// `system.refresh_cpu_specifics(CpuRefreshKind::nothing().with_frequency())`.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     s.refresh_cpu_frequency();
    /// }
    /// ```
    pub fn refresh_cpu_frequency(&mut self) {
        self.refresh_cpu_specifics(CpuRefreshKind::nothing().with_frequency())
    }

    /// Refreshes the CPU list.
    ///
    /// Rarely needed, since a computer seldom adds a CPU while running. Some
    /// systems power down a CPU under low load, so the list can change.
    ///
    /// The `refresh_kind` argument selects the information retrieved for each CPU.
    ///
    /// ```no_run
    /// use sinf::{CpuRefreshKind, System};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     // We already have the list of CPU filled, but we want to recompute it
    ///     // in case new CPUs were added.
    ///     s.refresh_cpu_list(CpuRefreshKind::everything());
    /// }
    /// ```
    pub fn refresh_cpu_list(&mut self, refresh_kind: CpuRefreshKind) {
        self.inner.refresh_cpu_list(refresh_kind);
    }

    /// Refreshes all CPU information. It does not refresh the CPU list.
    /// To refresh the CPU list, call [`System::refresh_cpu_list`] instead.
    ///
    /// For CPU usage only, call [`System::refresh_cpu_usage`] instead.
    ///
    /// The first call is inaccurate. CPU usage is derived from the previous
    /// reading, so call this method at least twice, with an interval between
    /// calls (about 200 ms; see [`MINIMUM_CPU_UPDATE_INTERVAL`]).
    ///
    /// Equivalent to
    /// `system.refresh_cpu_specifics(CpuRefreshKind::everything())`.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     s.refresh_cpu_all();
    /// }
    /// ```
    ///
    /// [`MINIMUM_CPU_UPDATE_INTERVAL`]: crate::MINIMUM_CPU_UPDATE_INTERVAL
    pub fn refresh_cpu_all(&mut self) {
        self.refresh_cpu_specifics(CpuRefreshKind::everything())
    }

    /// Refreshes the selected CPU information. It does not refresh the CPU list.
    /// To refresh the CPU list, call [`System::refresh_cpu_list`] instead.
    ///
    /// ```no_run
    /// use sinf::{System, CpuRefreshKind};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     s.refresh_cpu_specifics(CpuRefreshKind::everything());
    /// }
    /// ```
    pub fn refresh_cpu_specifics(&mut self, refresh_kind: CpuRefreshKind) {
        self.inner.refresh_cpu_specifics(refresh_kind)
    }

    /// Fetches all processes and updates each process and its tasks.
    ///
    /// Equivalent to:
    ///
    /// ```no_run
    /// # use sinf::{ProcessesToUpdate, ProcessRefreshKind, System, UpdateKind};
    /// # if let Ok(mut system) = System::new() {
    /// system.refresh_processes_specifics(
    ///     ProcessesToUpdate::All,
    ///     true,
    ///     ProcessRefreshKind::nothing()
    ///         .with_memory()
    ///         .with_cpu()
    ///         .with_disk_usage()
    ///         .with_exe(UpdateKind::OnlyIfNotSet)
    ///         .with_tasks()
    /// );
    /// # }
    /// ```
    ///
    /// `remove_dead_processes` removes an updated process when it is dead. Given
    /// an update of pids 1, 2 and 3, if pids 2 and 7 are dead, only pid 2 is
    /// removed, because pid 7 is not part of the update.
    ///
    /// On Linux, when process tasks are not needed, call
    /// `refresh_processes_specifics` with `ProcessRefreshKind::everything().without_tasks()`.
    /// Refreshing all processes and their tasks can be expensive. See
    /// [`ProcessRefreshKind`].
    ///
    /// Example:
    ///
    /// ```no_run
    /// use sinf::{ProcessesToUpdate, System};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     s.refresh_processes(ProcessesToUpdate::All, true);
    /// }
    /// ```
    pub fn refresh_processes(
        &mut self,
        processes_to_update: ProcessesToUpdate<'_>,
        remove_dead_processes: bool,
    ) -> usize {
        self.refresh_processes_specifics(
            processes_to_update,
            remove_dead_processes,
            ProcessRefreshKind::nothing()
                .with_memory()
                .with_cpu()
                .with_disk_usage()
                .with_exe(UpdateKind::OnlyIfNotSet)
                .with_tasks(),
        )
    }

    /// Fetches all processes and updates the selected information.
    ///
    /// Returns the number of updated processes.
    ///
    /// `remove_dead_processes` removes an updated process when it is dead. Given
    /// an update of pids 1, 2 and 3, if pids 2 and 7 are dead, only pid 2 is
    /// removed, because pid 7 is not part of the update.
    ///
    /// ```no_run
    /// use sinf::{ProcessesToUpdate, ProcessRefreshKind, System};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     s.refresh_processes_specifics(
    ///         ProcessesToUpdate::All,
    ///         true,
    ///         ProcessRefreshKind::everything(),
    ///     );
    /// }
    /// ```
    pub fn refresh_processes_specifics(
        &mut self,
        processes_to_update: ProcessesToUpdate<'_>,
        remove_dead_processes: bool,
        refresh_kind: ProcessRefreshKind,
    ) -> usize {
        // FIXME: Replace the slice with a `&HashSet<Pid>`.
        let mut data;
        let processes_to_update = match processes_to_update {
            ProcessesToUpdate::All => ProcessesToUpdate::All,
            ProcessesToUpdate::Some(pids) => {
                data = pids.to_vec();
                data.sort_unstable();
                data.dedup();
                ProcessesToUpdate::Some(data.as_slice())
            }
        };
        let nb_updated = self
            .inner
            .refresh_processes_specifics(processes_to_update, refresh_kind);

        // FIXME: This code is poor. Find a way to remove GPU counters when a
        // process is removed without the extra machinery.
        cfg_select! {
            all(windows, feature = "gpu") => {
                fn update_and_remove(
                    pid: &Pid,
                    processes: &mut HashMap<Pid, Process>,
                    gpu_query: &mut Option<crate::sys::cpu::Query>,
                ) {
                    if let Some(proc) = processes.get_mut(pid) {
                        let updated = proc.inner.switch_updated();
                        if !updated {
                            proc.inner.remove_counter(gpu_query);
                            processes.remove(pid);
                        }
                    }
                }
                fn update(
                    pid: &Pid,
                    processes: &mut HashMap<Pid, Process>,
                    _gpu_query: &mut Option<crate::sys::cpu::Query>,
                ) {
                    if let Some(proc) = processes.get_mut(pid)
                        && !proc.inner.switch_updated()
                    {
                        proc.inner.set_nonexistent();
                    }
                }

                let mut gpu_query = self.inner.gpu_query.take();
                let processes = self.inner.processes_mut();
                match processes_to_update {
                    ProcessesToUpdate::All => {
                        if remove_dead_processes {
                            processes.retain(|_, v| {
                                let to_keep = v.inner.switch_updated();
                                if !to_keep {
                                    v.inner.remove_counter(&mut gpu_query);
                                }
                                to_keep
                            });
                        } else {
                            for proc in processes.values_mut() {
                                proc.inner.switch_updated();
                            }
                        }
                    }
                    ProcessesToUpdate::Some(pids) => {
                        let call = if remove_dead_processes {
                            update_and_remove
                        } else {
                            update
                        };
                        for pid in pids {
                            call(pid, processes, &mut gpu_query);
                        }
                    }
                }
                self.inner.gpu_query = gpu_query;
            }
            _ => {
                fn update_and_remove(pid: &Pid, processes: &mut HashMap<Pid, Process>) {
                    let updated = if let Some(proc) = processes.get_mut(pid) {
                        proc.inner.switch_updated()
                    } else {
                        return;
                    };
                    if !updated {
                        processes.remove(pid);
                    }
                }
                fn update(pid: &Pid, processes: &mut HashMap<Pid, Process>) {
                    if let Some(proc) = processes.get_mut(pid)
                        && !proc.inner.switch_updated()
                    {
                        proc.inner.set_nonexistent();
                    }
                }

                let processes = self.inner.processes_mut();
                match processes_to_update {
                    ProcessesToUpdate::All => {
                        if remove_dead_processes {
                            processes.retain(|_, v| v.inner.switch_updated());
                        } else {
                            for proc in processes.values_mut() {
                                proc.inner.switch_updated();
                            }
                        }
                    }
                    ProcessesToUpdate::Some(pids) => {
                        let call = if remove_dead_processes {
                            update_and_remove
                        } else {
                            update
                        };
                        for pid in pids {
                            call(pid, processes);
                        }
                    }
                }
            }
        }
        nb_updated
    }

    /// Returns the process list.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     for (pid, process) in s.processes() {
    ///         println!("{} {:?}", pid, process.name());
    ///     }
    /// }
    /// ```
    pub fn processes(&self) -> &HashMap<Pid, Process> {
        self.inner.processes()
    }

    /// Returns the process with the given `pid`, or `None` if no such process exists.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all() {
    ///     if let Some(process) = s.process(Pid::from(1337)) {
    ///         println!("{:?}", process.name());
    ///     }
    /// }
    /// ```
    pub fn process(&self, pid: Pid) -> Option<&Process> {
        self.inner.process(pid)
    }

    /// Returns an iterator over the processes whose name contains `name`.
    ///
    /// For processes whose name matches `name` exactly, use
    /// [`System::processes_by_exact_name`].
    ///
    /// **Important**
    ///
    /// On **Linux**, a process name has two constraints:
    ///  1. It is limited to 15 characters.
    ///  2. It is not always the exe name.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     for process in s.processes_by_name("htop".as_ref()) {
    ///         println!("{} {:?}", process.pid(), process.name());
    ///     }
    /// }
    /// ```
    pub fn processes_by_name<'a: 'b, 'b>(
        &'a self,
        name: &'b OsStr,
    ) -> impl Iterator<Item = &'a Process> + 'b {
        let finder = memchr::memmem::Finder::new(name.as_encoded_bytes());
        self.processes()
            .values()
            .filter(move |val: &&Process| finder.find(val.name().as_encoded_bytes()).is_some())
    }

    /// Returns an iterator over the processes whose name matches `name` exactly.
    ///
    /// For processes whose name contains `name`, use
    /// [`System::processes_by_name`].
    ///
    /// **Important**
    ///
    /// On **Linux**, a process name has two constraints:
    ///  1. It is limited to 15 characters.
    ///  2. It is not always the exe name.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     for process in s.processes_by_exact_name("htop".as_ref()) {
    ///         println!("{} {:?}", process.pid(), process.name());
    ///     }
    /// }
    /// ```
    pub fn processes_by_exact_name<'a: 'b, 'b>(
        &'a self,
        name: &'b OsStr,
    ) -> impl Iterator<Item = &'a Process> + 'b {
        self.processes()
            .values()
            .filter(move |val: &&Process| val.name() == name)
    }

    /// Returns global CPU usage, the sum of all CPUs.
    ///
    /// For current values, call [`System::refresh_cpu_specifics`] or
    /// [`System::refresh_specifics`] with `cpu` enabled first.
    ///
    /// ```no_run
    /// use sinf::{CpuRefreshKind, RefreshKind, System};
    ///
    /// if let Ok(mut s) = System::new_with_specifics(
    ///     RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
    /// ) {
    ///     // Wait a bit because CPU usage is based on diff.
    ///     std::thread::sleep(sinf::MINIMUM_CPU_UPDATE_INTERVAL);
    ///     // Refresh CPUs again to get actual value.
    ///     s.refresh_cpu_usage();
    ///     println!("{}%", s.global_cpu_usage());
    /// }
    /// ```
    pub fn global_cpu_usage(&self) -> f32 {
        self.inner.global_cpu_usage()
    }

    /// Returns the CPU list.
    ///
    /// The list is empty until [`System::refresh_cpu_specifics`] or
    /// [`System::refresh_specifics`] runs with `cpu` enabled.
    ///
    /// ```no_run
    /// use sinf::{CpuRefreshKind, RefreshKind, System};
    ///
    /// if let Ok(mut s) = System::new_with_specifics(
    ///     RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
    /// ) {
    ///     // Wait a bit because CPU usage is based on diff.
    ///     std::thread::sleep(sinf::MINIMUM_CPU_UPDATE_INTERVAL);
    ///     // Refresh CPUs again to get actual value.
    ///     s.refresh_cpu_usage();
    ///     for cpu in s.cpus() {
    ///         println!("{}%", cpu.usage());
    ///     }
    /// }
    /// ```
    pub fn cpus(&self) -> &[Cpu] {
        self.inner.cpus()
    }

    /// Returns the RAM size in bytes.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     println!("{} bytes", s.total_memory());
    /// }
    /// ```
    ///
    /// On Linux, use [`cgroup_limits`](System::cgroup_limits) to see this value
    /// alongside the cgroup limit.
    pub fn total_memory(&self) -> u64 {
        self.inner.total_memory()
    }

    /// Returns the amount of free RAM in bytes.
    ///
    /// "Free" memory is unallocated memory. "Available" memory is memory
    /// available for (re)use.
    ///
    /// Windows reports no "free" memory, so this method returns the same value
    /// as [`available_memory`](System::available_memory).
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     println!("{} bytes", s.free_memory());
    /// }
    /// ```
    pub fn free_memory(&self) -> u64 {
        self.inner.free_memory()
    }

    /// Returns the amount of available RAM in bytes.
    ///
    /// "Free" memory is unallocated memory. "Available" memory is memory
    /// available for (re)use.
    ///
    /// Windows reports no "available" memory, so [`System::free_memory`]
    /// returns the same value as this method.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     println!("{} bytes", s.available_memory());
    /// }
    /// ```
    pub fn available_memory(&self) -> u64 {
        self.inner.available_memory()
    }

    /// Returns the amount of used RAM in bytes.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     println!("{} bytes", s.used_memory());
    /// }
    /// ```
    pub fn used_memory(&self) -> u64 {
        self.inner.used_memory()
    }

    /// Returns the SWAP size in bytes.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     println!("{} bytes", s.total_swap());
    /// }
    /// ```
    pub fn total_swap(&self) -> u64 {
        self.inner.total_swap()
    }

    /// Returns the amount of free SWAP in bytes.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     println!("{} bytes", s.free_swap());
    /// }
    /// ```
    pub fn free_swap(&self) -> u64 {
        self.inner.free_swap()
    }

    /// Returns the amount of used SWAP in bytes.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     println!("{} bytes", s.used_swap());
    /// }
    /// ```
    pub fn used_swap(&self) -> u64 {
        self.inner.used_swap()
    }

    /// Returns the limits of the root cgroup, or `None` when none exist.
    ///
    /// Computed on every call.
    ///
    /// Implemented only on Linux. It always returns `None` on all other systems.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     println!("limits: {:?}", s.cgroup_limits());
    /// }
    /// ```
    pub fn cgroup_limits(&self) -> Option<CGroupLimits> {
        self.inner.cgroup_limits()
    }

    /// Returns the system uptime in seconds.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// match System::uptime() {
    ///     Ok(uptime) => println!("System running since {uptime} seconds"),
    ///     Err(error) => eprintln!("Failed to get `uptime`: {error}"),
    /// }
    /// ```
    pub fn uptime() -> Result<u64, Error> {
        SystemInner::uptime()
    }

    /// Returns the time the system booted, in seconds since the UNIX epoch.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// match System::boot_time() {
    ///     Ok(boot_time) => println!("System booted at {boot_time} seconds"),
    ///     Err(error) => eprintln!("Failed to get `boot_time`: {error}"),
    /// }
    /// ```
    pub fn boot_time() -> Result<u64, Error> {
        SystemInner::boot_time()
    }

    /// Returns the system load average.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// Currently not working on **Windows**.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// match System::load_average() {
    ///     Ok(load_avg) => {
    ///         println!(
    ///             "one minute: {}%, five minutes: {}%, fifteen minutes: {}%",
    ///             load_avg.one,
    ///             load_avg.five,
    ///             load_avg.fifteen,
    ///         );
    ///     }
    ///     Err(error) => eprintln!("Failed to get `load_average`: {error}"),
    /// }
    /// ```
    pub fn load_average() -> Result<LoadAvg, Error> {
        SystemInner::load_average()
    }

    /// Returns the system name.
    ///
    /// | example platform | value of `System::name()` |
    /// |---|---|
    /// | linux laptop | "Ubuntu" |
    /// | android phone | "Pixel 9 Pro" |
    /// | apple laptop | "Darwin" |
    /// | windows server | "Windows" |
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("OS: {:?}", System::name());
    /// ```
    pub fn name() -> Result<String, Error> {
        SystemInner::name()
    }

    /// Returns the system's kernel version.
    ///
    /// | example platform | value of `System::kernel_version()` |
    /// |---|---|
    /// | linux laptop | "6.8.0-48-generic" |
    /// | android phone | "6.1.84-android14-11" |
    /// | apple laptop | "24.1.0" |
    /// | windows server | "20348" |
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("kernel version: {:?}", System::kernel_version());
    /// ```
    pub fn kernel_version() -> Result<String, Error> {
        SystemInner::kernel_version()
    }

    /// Returns the system version. On macOS, for example, it returns 15.1 rather
    /// than the kernel version.
    ///
    /// | example platform | value of `System::os_version()` |
    /// |---|---|
    /// | linux laptop | "24.04" |
    /// | android phone | "15" |
    /// | apple laptop | "15.1.1" |
    /// | windows server | "10 (20348)" |
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("OS version: {:?}", System::os_version());
    /// ```
    pub fn os_version() -> Result<String, Error> {
        SystemInner::os_version()
    }

    /// Returns the long OS version.
    ///
    /// | example platform | value of `System::long_os_version()` |
    /// |---|---|
    /// | linux laptop | "Linux (Ubuntu 24.04)" |
    /// | android phone | "Android 15 on Pixel 9 Pro" |
    /// | apple laptop | "macOS 15.1.1 Sequoia" |
    /// | windows server | "Windows Server 2022 Datacenter" |
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("Long OS Version: {:?}", System::long_os_version());
    /// ```
    pub fn long_os_version() -> Result<String, Error> {
        SystemInner::long_os_version()
    }

    /// Returns the distribution ID defined by os-release, or
    /// [`std::env::consts::OS`].
    ///
    /// See also
    /// - <https://www.freedesktop.org/software/systemd/man/os-release.html#ID=>
    /// - <https://doc.rust-lang.org/std/env/consts/constant.OS.html>
    ///
    /// | example platform | value of `System::distribution_id()` |
    /// |---|---|
    /// | linux laptop | "ubuntu" |
    /// | android phone | "android" |
    /// | apple laptop | "macos" |
    /// | windows server | "windows" |
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("Distribution ID: {:?}", System::distribution_id());
    /// ```
    pub fn distribution_id() -> String {
        SystemInner::distribution_id()
    }

    /// Returns the distribution IDs of operating systems closely related to the
    /// local one with respect to packaging and programming interfaces. These are
    /// the OS identifiers the local OS derives from.
    ///
    /// See also
    /// - <https://www.freedesktop.org/software/systemd/man/latest/os-release.html#ID_LIKE=>
    ///
    /// | example platform | value of `System::distribution_id_like()` |
    /// |---|---|
    /// | android phone | [] |
    /// | archlinux laptop | [] |
    /// | centos server | ["rhel", "fedora"] |
    /// | ubuntu laptop | ["debian"] |
    /// | windows laptop | [] |
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("Distribution ID_LIKE: {:?}", System::distribution_id_like());
    /// ```
    pub fn distribution_id_like() -> Vec<String> {
        SystemInner::distribution_id_like()
    }

    /// Returns the kernel version in the following string format:
    ///
    /// | Platform | Result |
    /// |-|-|
    /// | Windows | Windows OS Build 20348.2227 |
    /// | Linux | Linux 6.12.13-200.fc41.x86_64 |
    /// | Android | Android 612.13-200 |
    /// | MacOS | Darwin 21.6.0 |
    /// | FreeBSD | FreeBSD 199506 |
    ///
    /// Any unavailable information is replaced with "unknown".
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("Kernel long version: {:?}", System::kernel_long_version());
    /// ```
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
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("Hostname: {:?}", System::host_name());
    /// ```
    pub fn host_name() -> Result<String, Error> {
        SystemInner::host_name()
    }

    /// Returns the CPU architecture (for example, x86, amd64, or aarch64).
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("CPU Architecture: {:?}", System::cpu_arch());
    /// ```
    pub fn cpu_arch() -> String {
        SystemInner::cpu_arch().unwrap_or_else(|| std::env::consts::ARCH.to_owned())
    }

    /// Returns the number of physical CPU cores.
    ///
    /// With multiple CPUs, the result combines the physical core count of all
    /// CPUs.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new() {
    ///     println!("{:?}", System::physical_core_count());
    /// }
    /// ```
    pub fn physical_core_count() -> Result<usize, Error> {
        SystemInner::physical_core_count()
    }

    /// Returns the default maximum number of open files for a process.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// println!("Max open files: {:?}", System::open_files_limit());
    /// ```
    pub fn open_files_limit() -> Result<usize, Error> {
        SystemInner::open_files_limit()
    }
}

/// Provides motherboard information.
///
/// Not implemented on NetBSD.
///
/// ```
/// use sinf::Motherboard;
///
/// if let Ok(m) = Motherboard::new() {
///     println!("{m:?}");
/// }
/// ```
pub struct Motherboard {
    pub(crate) inner: MotherboardInner,
}

impl Motherboard {
    /// Creates a `Motherboard` instance.
    ///
    /// ```
    /// use sinf::Motherboard;
    ///
    /// if let Ok(m) = Motherboard::new() {
    ///     println!("{m:?}");
    /// }
    /// ```
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            inner: MotherboardInner::new()?,
        })
    }

    /// Returns the motherboard name.
    ///
    /// This is the model identifier assigned by the motherboard manufacturer
    /// (e.g. "20BE0061MC").
    /// Unavailable on ARM-based macOS systems.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Motherboard;
    ///
    /// if let Ok(m) = Motherboard::new() {
    ///     println!("Motherboard name: {:?}", m.name());
    /// }
    /// ```
    pub fn name(&self) -> Option<String> {
        self.inner.name()
    }

    /// Returns the motherboard vendor name.
    ///
    /// This is the name of the motherboard manufacturer (e.g. "LENOVO").
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Motherboard;
    ///
    /// if let Ok(m) = Motherboard::new() {
    ///     println!("Motherboard vendor: {:?}", m.vendor_name());
    /// }
    /// ```
    pub fn vendor_name(&self) -> Option<String> {
        self.inner.vendor_name()
    }

    /// Returns the motherboard version.
    ///
    /// This is the version or model number assigned by the motherboard
    /// manufacturer (e.g. "0B98401 Pro").
    /// Unavailable on ARM-based macOS systems.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Motherboard;
    ///
    /// if let Ok(m) = Motherboard::new() {
    ///     println!("Motherboard version: {:?}", m.version());
    /// }
    /// ```
    pub fn version(&self) -> Option<String> {
        self.inner.version()
    }

    /// Returns the motherboard serial number.
    ///
    /// This is the serial number assigned by the motherboard manufacturer
    /// (e.g. "W1KS427111E").
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Motherboard;
    ///
    /// if let Ok(m) = Motherboard::new() {
    ///     println!("Motherboard serial number: {:?}", m.serial_number());
    /// }
    /// ```
    pub fn serial_number(&self) -> Option<String> {
        self.inner.serial_number()
    }

    /// Returns the motherboard asset tag.
    ///
    /// This is the identifier assigned by the motherboard manufacturer to track
    /// the physical device for inventory purposes.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// Not supported on macOS/iOS.
    ///
    /// ```no_run
    /// use sinf::Motherboard;
    ///
    /// if let Ok(m) = Motherboard::new() {
    ///     println!("Motherboard asset tag: {:?}", m.asset_tag());
    /// }
    /// ```
    pub fn asset_tag(&self) -> Option<String> {
        self.inner.asset_tag()
    }
}

/// Provides product information.
///
/// Not implemented on NetBSD.
///
/// ```
/// use sinf::Product;
///
/// println!("{:?}", Product);
/// ```
pub struct Product;

impl Product {
    /// Returns the product name.
    ///
    /// This is the product name assigned by the hardware manufacturer
    /// (e.g. "20AN").
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Product;
    ///
    /// println!("Product name: {:?}", Product::name());
    /// ```
    pub fn name() -> Result<String, Error> {
        ProductInner::name()
    }

    /// Returns the product family identifier.
    ///
    /// This is the product family assigned by the hardware manufacturer
    /// (e.g. "T440p").
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Product;
    ///
    /// println!("Product family: {:?}", Product::family());
    /// ```
    pub fn family() -> Result<String, Error> {
        ProductInner::family()
    }

    /// Returns the product serial number.
    ///
    /// This is the serial identifier assigned by the hardware manufacturer
    /// (e.g. "W1KS427111E").
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Product;
    ///
    /// println!("Product serial: {:?}", Product::serial_number());
    /// ```
    pub fn serial_number() -> Result<String, Error> {
        ProductInner::serial_number()
    }

    /// Returns the product Stock Keeping Unit (SKU).
    ///
    /// This is the Stock Keeping Unit assigned by the hardware manufacturer
    /// (e.g. "LENOVO_MT_20AN"). It identifies a specific model or
    /// configuration.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// Not supported on macOS/iOS.
    ///
    /// ```no_run
    /// use sinf::Product;
    ///
    /// println!("Product sku: {:?}", Product::stock_keeping_unit());
    /// ```
    #[doc(alias = "sku")]
    pub fn stock_keeping_unit() -> Result<String, Error> {
        ProductInner::stock_keeping_unit()
    }

    /// Returns the product UUID.
    ///
    /// This is the unique identifier assigned by the hardware manufacturer
    /// (e.g. "407488fe-960a-43b5-a265-8fd0e9200b8f"). It identifies the
    /// physical system.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Product;
    ///
    /// println!("Product UUID: {:?}", Product::uuid());
    /// ```
    pub fn uuid() -> Result<String, Error> {
        ProductInner::uuid()
    }

    /// Returns the product version.
    ///
    /// This is the version assigned by the hardware manufacturer
    /// (e.g. "Lenovo ThinkPad T440p"). It identifies the specific version or
    /// revision of the product.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Product;
    ///
    /// println!("Product version: {:?}", Product::version());
    /// ```
    pub fn version() -> Result<String, Error> {
        ProductInner::version()
    }

    /// Returns the product vendor name.
    ///
    /// This is the vendor name assigned by the hardware manufacturer
    /// (e.g. "LENOVO").
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::Product;
    ///
    /// println!("Vendor name: {:?}", Product::vendor_name());
    /// ```
    pub fn vendor_name() -> Result<String, Error> {
        ProductInner::vendor_name()
    }
}

/// Contains information about a process.
///
/// ## iOS
///
/// Sandboxing prevents retrieval of this information on iOS.
///
/// ## Apple App Store
///
/// A binary distributed through the macOS App Store cannot retrieve this
/// information.
///
/// ```no_run
/// use sinf::{Pid, System};
///
/// if let Ok(s) = System::new_all()
///     && let Some(process) = s.process(Pid::from(1337))
/// {
///     println!("{:?}", process.name());
/// }
/// ```
pub struct Process {
    pub(crate) inner: ProcessInner,
}

impl Process {
    /// Sends [`Signal::Kill`] to the process. This is the only signal supported on
    /// every platform of this crate.
    ///
    /// Returns `true` if the signal was sent. To wait for termination, use
    /// [`Process::wait`] or [`Process::kill_and_wait`].
    ///
    /// A `true` result means the signal was sent, not that the process was
    /// killed.
    ///
    /// Some processes cannot be killed, for example when they run with higher
    /// privileges than the current process.
    ///
    /// For another signal, use [`Process::kill_with`].
    ///
    /// To get the list of the supported signals on this system, use
    /// [`SUPPORTED_SIGNALS`][crate::SUPPORTED_SIGNALS].
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     process.kill();
    /// }
    /// ```
    pub fn kill(&self) -> bool {
        self.kill_with(Signal::Kill).unwrap_or(false)
    }

    /// Sends `signal` to the process. If the signal does not exist on this
    /// platform, it does nothing and returns `None`. Otherwise it returns
    /// `Some(bool)`, where the boolean reports whether the signal was sent.
    ///
    /// To kill the process, use [`Process::kill`]. To wait for termination, use
    /// [`Process::wait`] or [`Process::kill_with_and_wait`].
    ///
    /// Some processes cannot be killed, for example when they run with higher
    /// privileges than the current process.
    ///
    /// To get the list of the supported signals on this system, use
    /// [`SUPPORTED_SIGNALS`][crate::SUPPORTED_SIGNALS].
    ///
    /// ```no_run
    /// use sinf::{Pid, Signal, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("Trying to send `kill` signal to {}", process.pid());
    ///     if process.kill_with(Signal::Kill).is_none() {
    ///         println!("This signal isn't supported on this platform");
    ///     }
    /// }
    /// ```
    pub fn kill_with(&self, signal: Signal) -> Option<bool> {
        self.inner.kill_with(signal)
    }

    /// Sends [`Signal::Kill`] to the process, then waits for termination.
    ///
    /// Internally, this method calls [`Process::kill`] and then [`Process::wait`].
    ///
    /// Some processes cannot be killed, for example when they run with higher
    /// privileges than the current process. In that case, this method can loop
    /// indefinitely.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("Trying to kill and wait for process {}", process.pid());
    ///     if let Err(error) = process.kill_and_wait() {
    ///         println!("`kill_and_wait` failed: {error:?}");
    ///     }
    /// }
    /// ```
    pub fn kill_and_wait(&self) -> Result<Option<ExitStatus>, KillError> {
        self.kill_with_and_wait(Signal::Kill)
    }

    /// Sends `signal` to the process, then waits for termination.
    ///
    /// Internally, this method calls [`Process::kill_with`] and then
    /// [`Process::wait`].
    ///
    /// Some processes cannot be killed, for example when they run with higher
    /// privileges than the current process. In that case, this method can loop
    /// indefinitely.
    ///
    /// To get the list of the supported signals on this system, use
    /// [`SUPPORTED_SIGNALS`][crate::SUPPORTED_SIGNALS].
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("Trying to kill and wait process {}", process.pid());
    ///     if let Err(error) = process.kill_and_wait() {
    ///         println!("`kill_and_wait` failed: {error:?}");
    ///     }
    /// }
    /// ```
    pub fn kill_with_and_wait(&self, signal: Signal) -> Result<Option<ExitStatus>, KillError> {
        match self.inner.kill_with(signal) {
            Some(sent) => {
                if !sent {
                    return Err(KillError::FailedToSendSignal);
                }
            }
            None => return Err(KillError::SignalDoesNotExist),
        }

        Ok(self.inner.wait())
    }

    /// Waits for process termination and returns its [`ExitStatus`] when it can
    /// be retrieved, or `None` otherwise. While the process is alive, this
    /// method does not return.
    ///
    /// On **macOS** and **FreeBSD**, if the process died and a new one took its
    /// PID, the method waits for the new process unless the process was
    /// refreshed.
    ///
    /// On **Windows**, an internal handle always allows retrieval of the exit
    /// status.
    ///
    /// On **Linux**/**Android**, the method compares the start time of the
    /// waiting PID with the current process start time. A mismatch means the
    /// process died and a new one took its PID.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     println!("Looking for process 1337");
    ///     if let Some(process) = s.process(Pid::from(1337)) {
    ///         println!("Waiting for pid 1337");
    ///         let exit_status = process.wait();
    ///         println!("Pid 1337 exited with: {exit_status:?}");
    ///     }
    /// }
    /// ```
    pub fn wait(&self) -> Option<ExitStatus> {
        self.inner.wait()
    }

    /// Returns the process name.
    ///
    /// **Important**
    ///
    /// On **Linux**, a process name has two constraints:
    ///  1. It is limited to 15 characters.
    ///  2. It is not always the exe name.
    ///
    /// To find a specific process, [`Process::exe`] is usually the better
    /// source, though it too can be empty.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{:?}", process.name());
    /// }
    /// ```
    pub fn name(&self) -> &OsStr {
        self.inner.name()
    }

    /// Returns the command line.
    ///
    /// **Important**
    ///
    /// On **Windows**, `administrator` privileges may be required to access this
    /// information.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{:?}", process.cmd());
    /// }
    /// ```
    pub fn cmd(&self) -> &[OsString] {
        self.inner.cmd()
    }

    /// Returns the path to the process executable.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{:?}", process.exe());
    /// }
    /// ```
    ///
    /// ### Implementation notes
    ///
    /// On Linux, this method returns an empty path when reading
    /// `/proc/<pid>/exe` fails. This can happen, for example, when the caller
    /// and target processes have different permission levels or UID namespaces.
    ///
    /// `cmd[0]` is usually not a correct replacement for this value.
    /// A process [may change its `cmd[0]` value](https://man7.org/linux/man-pages/man5/proc.5.html)
    /// freely, which makes it an untrustworthy source.
    pub fn exe(&self) -> Option<&Path> {
        self.inner.exe()
    }

    /// Returns the PID of the process.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{}", process.pid());
    /// }
    /// ```
    pub fn pid(&self) -> Pid {
        self.inner.pid()
    }

    /// Returns the limits of the process cgroup, or `None` when none exist.
    ///
    /// Computed on every call.
    ///
    /// Implemented only on Linux. It always returns `None` on all other systems.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("limits: {:?}", process.cgroup_limits());
    /// }
    /// ```
    pub fn cgroup_limits(&self) -> Option<CGroupLimits> {
        self.inner.cgroup_limits()
    }

    /// Returns the environment variables of the process.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{:?}", process.environ());
    /// }
    /// ```
    pub fn environ(&self) -> &[OsString] {
        self.inner.environ()
    }

    /// Returns the current working directory.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{:?}", process.cwd());
    /// }
    /// ```
    pub fn cwd(&self) -> Option<&Path> {
        self.inner.cwd()
    }

    /// Returns the path of the root directory.
    ///
    /// Not implemented on NetBSD.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{:?}", process.root());
    /// }
    /// ```
    pub fn root(&self) -> Option<&Path> {
        self.inner.root()
    }

    /// Returns the memory usage in bytes.
    ///
    /// This method returns the [size of the resident set]: the memory the process
    /// allocated and currently maps in physical RAM. It excludes swapped-out
    /// memory and, on some operating systems, memory allocated but never used.
    ///
    /// The value therefore reflects the physical RAM the process uses now. It may
    /// not indicate the total memory used over the process lifetime. For that,
    /// use [`virtual_memory`](Process::virtual_memory).
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{} bytes", process.memory());
    /// }
    /// ```
    ///
    /// [size of the resident set]: https://en.wikipedia.org/wiki/Resident_set_size
    pub fn memory(&self) -> u64 {
        self.inner.memory()
    }

    /// Returns the virtual memory usage in bytes.
    ///
    /// This method returns the [size of virtual memory]: the memory the process
    /// can access, whether currently mapped in physical RAM or not. It includes
    /// physical RAM, allocated but unused regions, swapped-out regions, and
    /// memory associated with
    /// [memory-mapped files](https://en.wikipedia.org/wiki/Memory-mapped_file).
    ///
    /// The value has limitations. Depending on the operating system and process
    /// type, it may indicate the total memory used over the process lifetime. On
    /// macOS 14, for example, it reaches hundreds of gigabytes per process and is
    /// not very informative. A process that maps a very large file also raises
    /// the value, even when the memory is not actively used.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{} bytes", process.virtual_memory());
    /// }
    /// ```
    ///
    /// [size of virtual memory]: https://en.wikipedia.org/wiki/Virtual_memory
    pub fn virtual_memory(&self) -> u64 {
        self.inner.virtual_memory()
    }

    /// Returns the parent PID.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{:?}", process.parent());
    /// }
    /// ```
    pub fn parent(&self) -> Option<Pid> {
        self.inner.parent()
    }

    /// Returns the process status.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{:?}", process.status());
    /// }
    /// ```
    pub fn status(&self) -> ProcessStatus {
        self.inner.status()
    }

    /// Returns the time the process started, in seconds since the epoch.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("Started at {} seconds", process.start_time());
    /// }
    /// ```
    pub fn start_time(&self) -> u64 {
        self.inner.start_time()
    }

    /// Returns how long the process has been running, in seconds.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("Running since {} seconds", process.run_time());
    /// }
    /// ```
    pub fn run_time(&self) -> u64 {
        self.inner.run_time()
    }

    /// Returns the total CPU usage in percent. On a multi-core machine, the
    /// value can exceed 100.
    ///
    /// For a value between 0% and 100%, divide the result by the CPU count.
    ///
    /// CPU usage is derived from a time difference: process time over a period
    /// divided by total system time over the same period. A process therefore
    /// needs two refreshes before the value is accurate.
    ///
    /// For accurate values, leave an interval between calls (see
    /// [`MINIMUM_CPU_UPDATE_INTERVAL`][crate::MINIMUM_CPU_UPDATE_INTERVAL]).
    ///
    /// ```no_run
    /// use sinf::{Pid, ProcessesToUpdate, ProcessRefreshKind, System};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     // Wait a bit because CPU usage is based on diff.
    ///     std::thread::sleep(sinf::MINIMUM_CPU_UPDATE_INTERVAL);
    ///     // Refresh CPU usage to get actual value.
    ///     s.refresh_processes_specifics(
    ///         ProcessesToUpdate::All,
    ///         true,
    ///         ProcessRefreshKind::nothing().with_cpu()
    ///     );
    ///     if let Some(process) = s.process(Pid::from(1337)) {
    ///         println!("{}%", process.cpu_usage());
    ///     }
    /// }
    /// ```
    pub fn cpu_usage(&self) -> f32 {
        self.inner.cpu_usage()
    }

    /// Returns the total accumulated CPU time in CPU-milliseconds. On a
    /// multi-core machine, the value can exceed the process clock run time.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("{}", process.accumulated_cpu_time());
    /// }
    /// ```
    pub fn accumulated_cpu_time(&self) -> u64 {
        self.inner.accumulated_cpu_time()
    }

    /// Returns the number of bytes read from and written to disk.
    ///
    /// On Windows, this method returns **all** I/O read and written bytes.
    ///
    /// The operating system may cache files in memory, so reading or writing
    /// them may not raise the `read_bytes`/`written_bytes` values. See the
    /// `proc_pid_io` manual (`man proc_pid_io` on Unix platforms).
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     let disk_usage = process.disk_usage();
    ///     println!("read bytes   : new/total => {}/{}",
    ///         disk_usage.read_bytes,
    ///         disk_usage.total_read_bytes,
    ///     );
    ///     println!("written bytes: new/total => {}/{}",
    ///         disk_usage.written_bytes,
    ///         disk_usage.total_written_bytes,
    ///     );
    /// }
    /// ```
    pub fn disk_usage(&self) -> DiskUsage {
        self.inner.disk_usage()
    }

    /// Returns the ID of the user that owns this process, or `None` if the
    /// information could not be retrieved. To resolve it to a [`User`], use
    /// [`Users::get_user_by_id`].
    ///
    /// [`User`]: crate::User
    /// [`Users::get_user_by_id`]: crate::Users::get_user_by_id
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(mut s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("User id for process 1337: {:?}", process.user_id());
    /// }
    /// ```
    pub fn user_id(&self) -> Option<&Uid> {
        self.inner.user_id()
    }

    /// Returns the user ID of the effective owner of this process, or `None` if
    /// the information could not be retrieved. To resolve it to a [`User`], use
    /// [`Users::get_user_by_id`].
    ///
    /// Under `sudo`, the real user ID of the launched process is the ID of the
    /// logged-in user, while the effective user ID is `0` (root).
    ///
    /// Always returns `None` on Windows.
    ///
    /// [`User`]: crate::User
    /// [`Users::get_user_by_id`]: crate::Users::get_user_by_id
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(mut s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("User id for process 1337: {:?}", process.effective_user_id());
    /// }
    /// ```
    pub fn effective_user_id(&self) -> Option<&Uid> {
        self.inner.effective_user_id()
    }

    /// Returns the group ID of the process.
    ///
    /// Always returns `None` on Windows.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(mut s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("Group ID for process 1337: {:?}", process.group_id());
    /// }
    /// ```
    pub fn group_id(&self) -> Option<Gid> {
        self.inner.group_id()
    }

    /// Returns the effective group ID of the process.
    ///
    /// Under `sudo`, the real group ID of the launched process is the primary
    /// group ID of the logged-in user, while the effective group ID is `0`
    /// (root).
    ///
    /// Always returns `None` on Windows.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(mut s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("User id for process 1337: {:?}", process.effective_group_id());
    /// }
    /// ```
    pub fn effective_group_id(&self) -> Option<Gid> {
        self.inner.effective_group_id()
    }

    /// Returns the session ID of the process, or `None` if it could not be
    /// retrieved.
    ///
    /// Computed on every call.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(mut s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     println!("Session ID for process 1337: {:?}", process.session_id());
    /// }
    /// ```
    pub fn session_id(&self) -> Option<Pid> {
        self.inner.session_id()
    }

    /// Returns the tasks run by this process, or `None` when there are none.
    ///
    /// Always returns `None` on platforms other than Linux.
    ///
    /// ```no_run
    /// use sinf::{Pid, System};
    ///
    /// if let Ok(mut s) = System::new_all()
    ///     && let Some(process) = s.process(Pid::from(1337))
    /// {
    ///     if let Some(tasks) = process.tasks() {
    ///         println!("Listing tasks for process {:?}", process.pid());
    ///         for task_pid in tasks {
    ///             if let Some(task) = s.process(*task_pid) {
    ///                 println!("Task {:?}: {:?}", task.pid(), task.name());
    ///             }
    ///         }
    ///     }
    /// }
    /// ```
    pub fn tasks(&self) -> Option<&HashSet<Pid>> {
        cfg_select! {
            all(
                any(target_os = "linux", target_os = "android"),
                not(feature = "unknown-ci")
            ) => {
                self.inner.tasks.as_ref()
            }
            _ => {
                None
            }
        }
    }

    /// Returns `Some` with the thread kind when the process is a thread, and
    /// `None` otherwise.
    ///
    /// Always returns `None` on platforms other than Linux.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     for (_, process) in s.processes() {
    ///         if let Some(thread_kind) = process.thread_kind() {
    ///             println!("Process {:?} is a {thread_kind:?} thread", process.pid());
    ///         }
    ///     }
    /// }
    /// ```
    pub fn thread_kind(&self) -> Option<ThreadKind> {
        cfg_select! {
            all(
                any(target_os = "linux", target_os = "android"),
                not(feature = "unknown-ci")
            ) => self.inner.thread_kind(),
            _ => None,
        }
    }

    /// Returns `true` if the process no longer exists but remains in the process
    /// list because `remove_dead_processes` was `false` in a method such as
    /// [`System::refresh_processes`].
    ///
    /// ```no_run
    /// use sinf::{ProcessesToUpdate, System};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     // We set the `remove_dead_processes` to `false`.
    ///     s.refresh_processes(ProcessesToUpdate::All, false);
    ///
    ///     for (_, process) in s.processes() {
    ///         println!(
    ///             "Process {:?} {}",
    ///             process.pid(),
    ///             if process.exists() { "exists" } else { "doesn't exist" },
    ///         );
    ///     }
    /// }
    /// ```
    pub fn exists(&self) -> bool {
        self.inner.exists()
    }

    /// Returns the number of open files in the process.
    ///
    /// Returns `None` if retrieval fails or the current system is unsupported.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     for (_, process) in s.processes() {
    ///         println!(
    ///             "Process {:?} {:?}",
    ///             process.pid(),
    ///             process.open_files(),
    ///         );
    ///     }
    /// }
    /// ```
    pub fn open_files(&self) -> Option<usize> {
        self.inner.open_files()
    }

    /// Returns the maximum number of open files for the process.
    ///
    /// Returns `None` if retrieval fails or the current system is unsupported.
    ///
    /// **Important**: this value is computed on every call.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     for (_, process) in s.processes() {
    ///         println!(
    ///             "Process {:?} {:?}",
    ///             process.pid(),
    ///             process.open_files_limit(),
    ///         );
    ///     }
    /// }
    /// ```
    pub fn open_files_limit(&self) -> Option<usize> {
        self.inner.open_files_limit()
    }

    /// Returns the total GPU usage of this process, as a percentage across all
    /// GPUs.
    ///
    /// Returns `None` if retrieval fails or the current system is unsupported.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     for (_, process) in s.processes() {
    ///         println!(
    ///             "[Process {:?}] GPU usage: {:?}%",
    ///             process.pid(),
    ///             process.gpu_usage(),
    ///         );
    ///     }
    /// }
    /// ```
    #[cfg(feature = "gpu")]
    pub fn gpu_usage(&self) -> Option<f32> {
        self.inner.gpu_usage()
    }

    /// Returns the GPU memory used by this process across all GPUs, in bytes. This
    /// is not necessarily VRAM; it is the memory used by the GPUs.
    ///
    /// Returns `None` if retrieval fails or the current system is unsupported.
    ///
    /// ```no_run
    /// use sinf::System;
    ///
    /// if let Ok(s) = System::new_all() {
    ///     for (_, process) in s.processes() {
    ///         println!(
    ///             "[Process {:?}] GPU memory usage: {:?} bytes",
    ///             process.pid(),
    ///             process.gpu_memory(),
    ///         );
    ///     }
    /// }
    /// ```
    #[cfg(feature = "gpu")]
    pub fn gpu_memory(&self) -> Option<u64> {
        self.inner.gpu_memory()
    }
}

/// Returns the PID of the current process.
///
/// Returns `Err` when the platform is not supported.
///
/// ```no_run
/// use sinf::get_current_pid;
///
/// match get_current_pid() {
///     Ok(pid) => {
///         println!("current pid: {}", pid);
///     }
///     Err(e) => {
///         println!("failed to get current pid: {}", e);
///     }
/// }
/// ```
#[allow(clippy::unnecessary_wraps)]
pub fn get_current_pid() -> Result<Pid, Error> {
    cfg_select! {
        feature = "unknown-ci" => {
            fn inner() -> Result<Pid, Error> {
                Err(Error::Unsupported)
            }
        }
        any(
            target_os = "freebsd",
            target_os = "netbsd",
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios",
        ) => {
            fn inner() -> Result<Pid, Error> {
                unsafe { Ok(Pid(libc::getpid())) }
            }
        }
        windows => {
            fn inner() -> Result<Pid, Error> {
                use windows::Win32::System::Threading::GetCurrentProcessId;

                unsafe { Ok(Pid(GetCurrentProcessId() as _)) }
            }
        }
        _ => {
            fn inner() -> Result<Pid, Error> {
                Err(Error::Unsupported)
            }
        }
    }
    inner()
}

/// Methods of the [`Cpu`][crate::Cpu] struct.
///
/// ```no_run
/// use sinf::{System, RefreshKind, CpuRefreshKind};
///
/// if let Ok(mut s) = System::new_with_specifics(
///     RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
/// ) {
///     // Wait a bit because CPU usage is based on diff.
///     std::thread::sleep(sinf::MINIMUM_CPU_UPDATE_INTERVAL);
///     // Refresh CPUs again to get actual value.
///     s.refresh_cpu_all();
///
///     for cpu in s.cpus() {
///         println!("{}%", cpu.usage());
///     }
/// }
/// ```
pub struct Cpu {
    pub(crate) inner: CpuInner,
}

impl Cpu {
    /// Returns this CPU's usage.
    ///
    /// A refresh must happen at least twice before the value is non-zero. CPU
    /// usage is the difference between the first and second reading.
    ///
    /// ```no_run
    /// use sinf::{System, RefreshKind, CpuRefreshKind};
    ///
    /// if let Ok(mut s) = System::new_with_specifics(
    ///     RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
    /// ) {
    ///     // Wait a bit because CPU usage is based on diff.
    ///     std::thread::sleep(sinf::MINIMUM_CPU_UPDATE_INTERVAL);
    ///     // Refresh CPUs again to get actual value.
    ///     s.refresh_cpu_all();
    ///
    ///     for cpu in s.cpus() {
    ///         println!("{}%", cpu.usage());
    ///     }
    /// }
    /// ```
    pub fn usage(&self) -> f32 {
        self.inner.cpu_usage()
    }

    /// Returns this CPU's name.
    ///
    /// ```no_run
    /// use sinf::{System, RefreshKind, CpuRefreshKind};
    ///
    /// if let Ok(s) = System::new_with_specifics(
    ///     RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
    /// ) {
    ///     for cpu in s.cpus() {
    ///         println!("{}", cpu.name());
    ///     }
    /// }
    /// ```
    pub fn name(&self) -> &str {
        self.inner.name()
    }

    /// Returns the CPU vendor ID.
    ///
    /// ```no_run
    /// use sinf::{System, RefreshKind, CpuRefreshKind};
    ///
    /// if let Ok(s) = System::new_with_specifics(
    ///     RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
    /// ) {
    ///     for cpu in s.cpus() {
    ///         println!("{}", cpu.vendor_id());
    ///     }
    /// }
    /// ```
    pub fn vendor_id(&self) -> &str {
        self.inner.vendor_id()
    }

    /// Returns the CPU's brand.
    ///
    /// ```no_run
    /// use sinf::{System, RefreshKind, CpuRefreshKind};
    ///
    /// if let Ok(s) = System::new_with_specifics(
    ///     RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
    /// ) {
    ///     for cpu in s.cpus() {
    ///         println!("{}", cpu.brand());
    ///     }
    /// }
    /// ```
    pub fn brand(&self) -> &str {
        self.inner.brand()
    }

    /// Returns the CPU frequency in MHz.
    ///
    /// ```no_run
    /// use sinf::{System, RefreshKind, CpuRefreshKind};
    ///
    /// if let Ok(s) = System::new_with_specifics(
    ///     RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
    /// ) {
    ///     for cpu in s.cpus() {
    ///         println!("{}", cpu.frequency());
    ///     }
    /// }
    /// ```
    pub fn frequency(&self) -> u64 {
        self.inner.frequency()
    }
}

#[cfg(test)]
mod test {
    use crate::*;
    use std::str::FromStr;

    // If `Process::updated` is misused, `System::refresh_processes` might remove
    // processes. This test guards against that.
    #[test]
    fn check_refresh_process_update() {
        if let Ok(mut s) = System::new_all() {
            let total = s.processes().len() as isize;
            s.refresh_processes(ProcessesToUpdate::All, false);
            let new_total = s.processes().len() as isize;
            // The process count should change by no more than five entries.
            assert!(
                (new_total - total).abs() <= 5,
                "{} <= 5",
                (new_total - total).abs()
            );
        }
    }

    #[test]
    fn check_cpu_arch() {
        assert!(!System::cpu_arch().is_empty());
    }

    // The CPU frequency must not be retrieved until requested.
    #[test]
    fn check_cpu_frequency() {
        let Ok(mut s) = System::new() else { return };
        s.refresh_processes(ProcessesToUpdate::All, false);
        for proc_ in s.cpus() {
            assert_eq!(proc_.frequency(), 0);
        }
        s.refresh_cpu_usage();
        for proc_ in s.cpus() {
            assert_eq!(proc_.frequency(), 0);
        }
        // This fails inside a VM.
        if std::env::var("APPLE_CI").is_ok()
            || std::env::var("FREEBSD_CI").is_ok()
            || std::env::var("NETBSD_CI").is_ok()
        {
            return;
        }
        s.refresh_cpu_specifics(CpuRefreshKind::everything());
        for proc_ in s.cpus() {
            assert_ne!(proc_.frequency(), 0);
        }
    }

    #[test]
    fn check_process_memory_usage() {
        let Ok(mut s) = System::new() else { return };
        s.refresh_specifics(RefreshKind::everything());

        if !cfg!(feature = "apple-sandbox") {
            // No process should report zero memory usage.
            assert!(!s.processes().iter().all(|(_, proc_)| proc_.memory() == 0));
        } else {
            // No process should exist; if one does, its memory usage should be zero.
            assert!(s.processes().iter().all(|(_, proc_)| proc_.memory() == 0));
        }
    }

    #[test]
    fn check_system_implemented_traits() {
        fn check<T: Sized + std::fmt::Debug + Send + Sync>(_: T) {}

        if let Ok(s) = System::new() {
            check(s);
        }
    }

    #[test]
    fn check_memory_usage() {
        let Ok(mut s) = System::new() else { return };

        assert_eq!(s.total_memory(), 0);
        assert_eq!(s.free_memory(), 0);
        assert_eq!(s.available_memory(), 0);
        assert_eq!(s.used_memory(), 0);
        assert_eq!(s.total_swap(), 0);
        assert_eq!(s.free_swap(), 0);
        assert_eq!(s.used_swap(), 0);

        s.refresh_memory();
        if !cfg!(feature = "apple-sandbox") {
            assert!(s.total_memory() > 0);
            assert!(s.used_memory() > 0);
            if s.total_swap() > 0 {
                // Assume that some swap remains free.
                assert!(s.free_swap() > 0);
            }
        } else {
            assert_eq!(s.total_memory(), 0);
            assert_eq!(s.used_memory(), 0);
            assert_eq!(s.total_swap(), 0);
            assert_eq!(s.free_swap(), 0);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn check_processes_cpu_usage() {
        let Ok(mut s) = System::new() else { return };

        s.refresh_processes(ProcessesToUpdate::All, false);
        // CPU usage starts at zero until the second refresh.
        assert!(
            s.processes()
                .iter()
                .all(|(_, proc_)| proc_.cpu_usage() == 0.0)
        );

        // Wait so that CPU usage values update.
        std::thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
        s.refresh_processes(ProcessesToUpdate::All, true);
        assert!(
            s.processes()
                .iter()
                .all(|(_, proc_)| proc_.cpu_usage() >= 0.0
                    && proc_.cpu_usage() <= (s.cpus().len() as f32) * 100.0)
        );
        assert!(
            s.processes()
                .iter()
                .any(|(_, proc_)| proc_.cpu_usage() > 0.0)
        );
    }

    #[test]
    fn check_cpu_usage() {
        let Ok(mut s) = System::new() else { return };
        for _ in 0..10 {
            s.refresh_cpu_usage();
            // Wait so that CPU usage values update.
            std::thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
            if s.cpus().iter().any(|c| c.usage() > 0.0) {
                // A non-zero usage was observed.
                return;
            }
        }
        panic!("CPU usage is always zero...");
    }

    #[test]
    fn check_system_info() {
        // Skip unsupported systems.
        if System::new().is_ok() {
            assert!(
                !System::name()
                    .expect("Failed to get system name")
                    .is_empty()
            );

            assert!(
                !System::kernel_version()
                    .expect("Failed to get kernel version")
                    .is_empty()
            );

            assert!(
                !System::os_version()
                    .expect("Failed to get os version")
                    .is_empty()
            );

            assert!(
                !System::long_os_version()
                    .expect("Failed to get long OS version")
                    .is_empty()
            );
        }

        assert!(!System::distribution_id().is_empty());
    }

    #[test]
    fn check_host_name() {
        // Skip unsupported systems.
        if System::new().is_ok() {
            assert!(System::host_name().is_ok());
        }
    }

    #[test]
    fn check_refresh_process_return_value() {
        // Skip unsupported systems.
        if System::new().is_ok() {
            let _pid = get_current_pid().expect("Failed to get current PID");

            #[cfg(not(feature = "apple-sandbox"))]
            {
                let Ok(mut s) = System::new() else { return };
                // First, the process is not yet in the process list.
                assert_eq!(
                    s.refresh_processes(ProcessesToUpdate::Some(&[_pid]), true),
                    1
                );
                // The result stays 1 when the process is already in the list.
                assert_eq!(
                    s.refresh_processes(ProcessesToUpdate::Some(&[_pid]), true),
                    1
                );
            }
        }
    }

    #[test]
    fn check_cpus_number() {
        let Ok(mut s) = System::new() else { return };

        // This information is not retrieved by default.
        assert!(s.cpus().is_empty());
        if System::new().is_ok() {
            // The physical core count is recomputed on every call, so it must be
            // valid even with nothing initialized.
            let physical_cores_count =
                System::physical_core_count().expect("failed to get number of physical cores");

            s.refresh_cpu_usage();
            // The CPU list must no longer be empty.
            assert!(!s.cpus().is_empty());

            // A VM may expose only logical cores, so the test does not assert
            // `physical_cores_count > 0`.
            let physical_cores_count2 =
                System::physical_core_count().expect("failed to get number of physical cores");
            assert!(physical_cores_count2 <= s.cpus().len());
            assert_eq!(physical_cores_count, physical_cores_count2);
        } else {
            assert!(matches!(
                System::physical_core_count(),
                Err(crate::Error::Unsupported)
            ));
        }
        assert!(System::physical_core_count().unwrap_or(0) <= s.cpus().len());
    }

    // This test exists only to ensure that `ProcessStatus` implements the
    // `Display` and `Debug` traits on all targets.
    #[test]
    fn check_display_impl_process_status() {
        println!("{} {:?}", ProcessStatus::Parked, ProcessStatus::Idle);
    }

    #[test]
    #[allow(clippy::unnecessary_fallible_conversions)]
    fn check_pid_from_impls() {
        assert!(crate::Pid::try_from(0usize).is_ok());
        // The call must not panic.
        let _ = crate::Pid::from(0);
        assert!(crate::Pid::from_str("0").is_ok());
    }

    #[test]
    #[allow(clippy::const_is_empty)]
    fn check_nb_supported_signals() {
        if System::new().is_ok() {
            assert!(
                !SUPPORTED_SIGNALS.is_empty(),
                "SUPPORTED_SIGNALS shouldn't be empty on supported systems!"
            );
        } else {
            assert!(
                SUPPORTED_SIGNALS.is_empty(),
                "SUPPORTED_SIGNALS should be empty on not support systems!"
            );
        }
    }
}

#[cfg(doctest)]
mod doctest {
    // FIXME: Remove once negative trait bounds are supported.
    /// Checks that `Process` does not implement `Clone`.
    ///
    /// First, the basic code compiles:
    ///
    /// ```no_run
    /// use sinf::{Process, System};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     let p: &Process = s.processes().values().next().unwrap();
    /// }
    /// ```
    ///
    /// Then cloning must fail to compile:
    ///
    /// ```compile_fail
    /// use sinf::{Process, System};
    ///
    /// if let Ok(mut s) = System::new_all() {
    ///     let p: &Process = s.processes().values().next().unwrap();
    ///     let p = (*p).clone();
    /// }
    /// ```
    mod process_clone {}

    // FIXME: Remove once negative trait bounds are supported.
    /// Checks that `System` does not implement `Clone`.
    ///
    /// First, the basic code compiles:
    ///
    /// ```no_run
    /// use sinf::{Process, System};
    ///
    /// if let Ok(s) = System::new() {}
    /// ```
    ///
    /// Then cloning must fail to compile:
    ///
    /// ```compile_fail
    /// use sinf::{Process, System};
    ///
    /// if let Ok(s) = System::new() {
    ///     let s = s.clone();
    /// }
    /// ```
    mod system_clone {}
}
