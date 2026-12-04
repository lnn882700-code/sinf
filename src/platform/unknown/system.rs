// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{
    Cpu, CpuRefreshKind, Error, LoadAvg, MemoryRefreshKind, Pid, Process, ProcessRefreshKind,
    ProcessesToUpdate,
};

use std::collections::HashMap;
use std::time::Duration;

declare_signals! {
    (),
    _ => None,
}

#[doc = r#"Returns the signals supported on this system. Used by
[`Process::kill_with`][crate::Process::kill_with].

```
use sinf::{System, SUPPORTED_SIGNALS};

println!("supported signals: {:?}", SUPPORTED_SIGNALS);
```"#]
pub const SUPPORTED_SIGNALS: &[crate::Signal] = supported_signals();
#[doc = r#"Minimum interval used internally by `sinf` when refreshing CPU time.

The value differs between operating systems.

The interval exists because refreshing too often drives process CPU usage to `0`; on
Linux it instead reports the maximum value (`number of CPUs * 100`)."#]
pub const MINIMUM_CPU_UPDATE_INTERVAL: Duration = Duration::from_millis(0);

pub(crate) struct SystemInner;

impl SystemInner {
    pub(crate) fn new() -> Result<Self, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn refresh_memory_specifics(&mut self, _refresh_kind: MemoryRefreshKind) {}

    pub(crate) fn cgroup_limits(&self) -> Option<crate::CGroupLimits> {
        unreachable!()
    }

    pub(crate) fn refresh_cpu_specifics(&mut self, _refresh_kind: CpuRefreshKind) {}

    pub(crate) fn refresh_cpu_list(&mut self, _refresh_kind: CpuRefreshKind) {}

    pub(crate) fn refresh_processes_specifics(
        &mut self,
        _processes_to_update: ProcessesToUpdate<'_>,
        _refresh_kind: ProcessRefreshKind,
    ) -> usize {
        unreachable!()
    }

    // Shared portion; move it into a common file to avoid duplication.

    pub(crate) fn processes(&self) -> &HashMap<Pid, Process> {
        unreachable!()
    }

    pub(crate) fn processes_mut(&mut self) -> &mut HashMap<Pid, Process> {
        unreachable!()
    }

    pub(crate) fn process(&self, _pid: Pid) -> Option<&Process> {
        unreachable!()
    }

    pub(crate) fn global_cpu_usage(&self) -> f32 {
        unreachable!()
    }

    pub(crate) fn cpus(&self) -> &[Cpu] {
        unreachable!()
    }

    pub(crate) fn total_memory(&self) -> u64 {
        unreachable!()
    }

    pub(crate) fn free_memory(&self) -> u64 {
        unreachable!()
    }

    pub(crate) fn available_memory(&self) -> u64 {
        unreachable!()
    }

    pub(crate) fn used_memory(&self) -> u64 {
        unreachable!()
    }

    pub(crate) fn total_swap(&self) -> u64 {
        unreachable!()
    }

    pub(crate) fn free_swap(&self) -> u64 {
        unreachable!()
    }

    pub(crate) fn used_swap(&self) -> u64 {
        unreachable!()
    }

    pub(crate) fn uptime() -> Result<u64, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn boot_time() -> Result<u64, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn load_average() -> Result<LoadAvg, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn name() -> Result<String, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn long_os_version() -> Result<String, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn kernel_version() -> Result<String, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn os_version() -> Result<String, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn distribution_id() -> String {
        std::env::consts::OS.to_owned()
    }

    pub(crate) fn distribution_id_like() -> Vec<String> {
        Vec::new()
    }

    pub(crate) fn kernel_name() -> Option<&'static str> {
        None
    }

    pub(crate) fn host_name() -> Result<String, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn cpu_arch() -> Option<String> {
        None
    }

    pub(crate) fn physical_core_count() -> Result<usize, Error> {
        Err(Error::Unsupported)
    }

    pub(crate) fn open_files_limit() -> Result<usize, Error> {
        Err(Error::Unsupported)
    }
}
