// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{
    CpuRefreshKind, Error, MemoryRefreshKind, Pid, Process, ProcessRefreshKind, ProcessesToUpdate,
    RefreshKind, SystemInner, UpdateKind,
};
use std::collections::HashMap;

/// Holds system information such as processes, memory and CPU.
///
/// Newer Android versions restrict the system information available to a
/// non-system application, so CPU information might be unavailable.
///
/// Static information (name, kernel version, host name, ...) is computed on
/// every call; the rest is cached until the next refresh.
#[doc = include_str!("../../docs/snippets/system.md")]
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
    pub fn new() -> Result<Self, Error> {
        Self::new_with_specifics(RefreshKind::nothing())
    }

    /// Creates a [`System`] instance with everything loaded.
    ///
    /// Equivalent to [`System::new_with_specifics`]`(`[`RefreshKind::everything`]`())`.
    ///
    /// [`System`]: crate::System
    pub fn new_all() -> Result<Self, Error> {
        Self::new_with_specifics(RefreshKind::everything())
    }

    /// Creates a [`System`] instance and refreshes the data selected by the
    /// given [`RefreshKind`].
    ///
    /// [`System`]: crate::System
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
    pub fn refresh_all(&mut self) {
        self.refresh_specifics(RefreshKind::everything());
    }

    /// Refreshes RAM and SWAP usage.
    ///
    /// Equivalent to `system.refresh_memory_specifics(MemoryRefreshKind::everything())`.
    ///
    /// To refresh only one of them, use [`System::refresh_memory_specifics`].
    pub fn refresh_memory(&mut self) {
        self.refresh_memory_specifics(MemoryRefreshKind::everything())
    }

    /// Refreshes the selected system memory information.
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
    /// [`MINIMUM_CPU_UPDATE_INTERVAL`]: crate::MINIMUM_CPU_UPDATE_INTERVAL
    pub fn refresh_cpu_usage(&mut self) {
        self.refresh_cpu_specifics(CpuRefreshKind::nothing().with_usage())
    }

    /// Refreshes CPU frequency information.
    ///
    /// Equivalent to
    /// `system.refresh_cpu_specifics(CpuRefreshKind::nothing().with_frequency())`.
    pub fn refresh_cpu_frequency(&mut self) {
        self.refresh_cpu_specifics(CpuRefreshKind::nothing().with_frequency())
    }

    /// Refreshes the CPU list.
    ///
    /// Rarely needed, since a computer seldom adds a CPU while running. Some
    /// systems power down a CPU under low load, so the list can change.
    ///
    /// The `refresh_kind` argument selects the information retrieved for each CPU.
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
    /// [`MINIMUM_CPU_UPDATE_INTERVAL`]: crate::MINIMUM_CPU_UPDATE_INTERVAL
    pub fn refresh_cpu_all(&mut self) {
        self.refresh_cpu_specifics(CpuRefreshKind::everything())
    }

    /// Refreshes the selected CPU information. It does not refresh the CPU list.
    /// To refresh the CPU list, call [`System::refresh_cpu_list`] instead.
    pub fn refresh_cpu_specifics(&mut self, refresh_kind: CpuRefreshKind) {
        self.inner.refresh_cpu_specifics(refresh_kind)
    }

    /// Fetches all processes and updates each process and its tasks.
    ///
    /// `remove_dead_processes` removes an updated process when it is dead. Given
    /// an update of pids 1, 2 and 3, if pids 2 and 7 are dead, only pid 2 is
    /// removed, because pid 7 is not part of the update.
    ///
    /// On Linux, when process tasks are not needed, call
    /// `refresh_processes_specifics` with `ProcessRefreshKind::everything().without_tasks()`.
    /// Refreshing all processes and their tasks can be expensive. See
    /// [`ProcessRefreshKind`].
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
}
