// Take a look at the license at the top of the repository in the LICENSE file.

use super::*;

impl ProcessInner {
    pub(crate) fn new(pid: Pid, parent: Option<Pid>, now: u64, name: OsString) -> Self {
        let (handle, start_time, run_time) = if let Some(handle) = get_process_handler(pid) {
            let (start_time, run_time) = get_start_and_run_time(*handle, now);
            (Some(Arc::new(handle)), start_time, run_time)
        } else {
            (None, 0, 0)
        };
        Self {
            handle,
            name,
            pid,
            parent,
            user_id: None,
            cmd: Vec::new(),
            environ: Vec::new(),
            exe: None,
            cwd: None,
            root: None,
            status: ProcessStatus::Run,
            memory: 0,
            virtual_memory: 0,
            cpu_usage: 0.,
            cpu_calc_values: CPUsageCalculationValues::new(),
            start_time,
            run_time,
            updated: true,
            old_read_bytes: 0,
            old_written_bytes: 0,
            read_bytes: 0,
            written_bytes: 0,
            accumulated_cpu_time: 0,
            exists: true,
            #[cfg(feature = "gpu")]
            gpu_info: GpuInfo::new(),
        }
    }

    pub(crate) fn cgroup_limits(&self) -> Option<crate::CGroupLimits> {
        None
    }

    pub(crate) fn update(
        &mut self,
        refresh_kind: crate::ProcessRefreshKind,
        nb_cpus: u64,
        now: u64,
        refresh_parent: bool,
        nb_threads: u32,
        #[cfg(feature = "gpu")] gpu_query: &mut Option<Query>,
    ) {
        // A threadless process never exits: it is destroyed once every handle to it is
        // closed, so holding one would keep it alive.
        if nb_threads == 0 {
            self.handle = None;
        }
        if refresh_kind.cpu() {
            compute_cpu_usage(self, nb_cpus);
        }
        if refresh_kind.disk_usage() {
            update_disk_usage(self);
        }
        if refresh_kind.memory() {
            let mut mem_info = PROCESS_MEMORY_COUNTERS_EX::default();
            if let Some(handle) = self.get_handle() {
                if let Err(_error) = unsafe {
                    GetProcessMemoryInfo(
                        handle,
                        &mut mem_info as *mut _ as *mut _,
                        std::mem::size_of_val::<PROCESS_MEMORY_COUNTERS_EX>(&mem_info) as _,
                    )
                } {
                    sinf_debug!("GetProcessMemoryInfo failed: {_error:?}");
                } else {
                    self.memory = mem_info.WorkingSetSize as _;
                    self.virtual_memory = mem_info.PrivateUsage as _;
                }
            }
        }
        unsafe {
            get_process_user_id(self, refresh_kind);
            get_process_params(self, refresh_kind, refresh_parent);
        }
        if refresh_kind.exe().needs_update(|| self.exe.is_none()) {
            unsafe {
                self.exe = match self.handle.as_ref() {
                    Some(handle) => get_exe(handle),
                    None => get_executable_path(self.pid),
                };
            }
        }
        #[cfg(feature = "gpu")]
        {
            refresh_gpu(self, refresh_kind, gpu_query);
        }
        self.run_time = now.saturating_sub(self.start_time());
        self.updated = true;
    }

    pub(crate) fn from_process_entry(entry: &PROCESSENTRY32W, now: u64) -> Self {
        let pid = Pid::from_u32(entry.th32ProcessID);
        let name = match OsString::from_str(
            String::from_utf16_lossy(&entry.szExeFile).trim_end_matches('\0'),
        ) {
            Ok(name) => name,
            Err(_) => format!("<no name> Process {pid}").into(),
        };
        let ppid = {
            if entry.th32ParentProcessID == 0 {
                // no parent pid
                None
            } else {
                Some(Pid::from_u32(entry.th32ParentProcessID))
            }
        };

        Self::new(pid, ppid, now, name)
    }

    pub(crate) fn get_handle(&self) -> Option<HANDLE> {
        self.handle.as_ref().map(|h| ***h)
    }

    pub(crate) fn kill_with(&self, signal: Signal) -> Option<bool> {
        crate::sys::system::convert_signal(signal)?;
        let mut kill = process::Command::new("taskkill.exe");
        kill.arg("/PID").arg(self.pid.to_string()).arg("/F");
        kill.creation_flags(CREATE_NO_WINDOW.0);
        match kill.output() {
            Ok(o) => Some(o.status.success()),
            Err(_) => Some(false),
        }
    }

    pub(crate) fn name(&self) -> &OsStr {
        &self.name
    }

    pub(crate) fn cmd(&self) -> &[OsString] {
        &self.cmd
    }

    pub(crate) fn exe(&self) -> Option<&Path> {
        self.exe.as_deref()
    }

    pub(crate) fn pid(&self) -> Pid {
        self.pid
    }

    pub(crate) fn environ(&self) -> &[OsString] {
        &self.environ
    }

    pub(crate) fn cwd(&self) -> Option<&Path> {
        self.cwd.as_deref()
    }

    pub(crate) fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    pub(crate) fn memory(&self) -> u64 {
        self.memory
    }

    pub(crate) fn virtual_memory(&self) -> u64 {
        self.virtual_memory
    }

    pub(crate) fn parent(&self) -> Option<Pid> {
        self.parent
    }

    pub(crate) fn status(&self) -> ProcessStatus {
        self.status
    }

    pub(crate) fn start_time(&self) -> u64 {
        self.start_time
    }

    pub(crate) fn run_time(&self) -> u64 {
        self.run_time
    }

    pub(crate) fn cpu_usage(&self) -> f32 {
        self.cpu_usage
    }

    pub(crate) fn accumulated_cpu_time(&self) -> u64 {
        self.accumulated_cpu_time
    }

    pub(crate) fn disk_usage(&self) -> DiskUsage {
        DiskUsage {
            written_bytes: self.written_bytes.saturating_sub(self.old_written_bytes),
            total_written_bytes: self.written_bytes,
            read_bytes: self.read_bytes.saturating_sub(self.old_read_bytes),
            total_read_bytes: self.read_bytes,
        }
    }

    pub(crate) fn user_id(&self) -> Option<&Uid> {
        self.user_id.as_ref()
    }

    pub(crate) fn effective_user_id(&self) -> Option<&Uid> {
        None
    }

    pub(crate) fn group_id(&self) -> Option<Gid> {
        None
    }

    pub(crate) fn effective_group_id(&self) -> Option<Gid> {
        None
    }

    pub(crate) fn wait(&self) -> Option<ExitStatus> {
        if let Some(handle) = self.get_handle() {
            // `GetExitCodeProcess` stops returning "STILL_ACTIVE" as soon as the process starts
            // exiting, but the process may take some time to finish. To cover this, first try to
            // open a new `HANDLE` with `PROCESS_SYNCHRONIZE` permission. If that fails, use the
            // fallback based on `GetExitCodeProcess`.
            //
            // A process cannot terminate while `sinf` holds a `HANDLE` to it, so the PID remains
            // reserved for the current process. There is therefore no need to verify that it is
            // still the same process by using logic similar to Linux's:
            let mut need_fallback = true;
            match HandleWrapper::new(unsafe {
                OpenProcess(PROCESS_SYNCHRONIZE, false, self.pid.0 as u32).unwrap_or_default()
            }) {
                Some(sync_handle) => {
                    if unsafe { WaitForSingleObject(*sync_handle, INFINITE) } != WAIT_OBJECT_0 {
                        sinf_debug!(
                            "`WaitForSingleObject` failed: {:?}. Using fallback",
                            io::Error::last_os_error()
                        );
                    } else {
                        need_fallback = false;
                    }
                }
                None => {
                    sinf_debug!(
                        "OpenProcess with `PROCESS_SYNCHRONIZE` failed: {:?}. Using fallback",
                        io::Error::last_os_error()
                    );
                }
            }
            if need_fallback {
                while is_proc_running(handle) {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            }
            let mut exit_status = 0;
            unsafe {
                match GetExitCodeProcess(handle, &mut exit_status) {
                    Ok(_) => Some(ExitStatus::from_raw(exit_status)),
                    Err(_error) => {
                        sinf_debug!("failed to retrieve process exit status: {_error:?}");
                        None
                    }
                }
            }
        } else {
            // Nothing can be done in this case, so return.
            sinf_debug!("can't wait on this process so returning");
            None
        }
    }

    pub(crate) fn session_id(&self) -> Option<Pid> {
        unsafe {
            let mut out = 0;
            if ProcessIdToSessionId(self.pid.as_u32(), &mut out).is_ok() {
                return Some(Pid(out as _));
            }
            sinf_debug!(
                "ProcessIdToSessionId failed, error: {:?}",
                io::Error::last_os_error()
            );
            None
        }
    }

    pub(crate) fn switch_updated(&mut self) -> bool {
        std::mem::replace(&mut self.updated, false)
    }

    pub(crate) fn set_nonexistent(&mut self) {
        self.exists = false;
    }

    pub(crate) fn exists(&self) -> bool {
        self.exists
    }

    pub(crate) fn open_files(&self) -> Option<usize> {
        if let Some(ref handle) = self.handle {
            let mut handles_count = 0;
            unsafe {
                if let Err(_error) = GetProcessHandleCount(***handle, &mut handles_count) {
                    sinf_debug!("GetProcessHandleCount failed: {_error:?}");
                    None
                } else {
                    Some(handles_count as _)
                }
            }
        } else {
            None
        }
    }

    pub(crate) fn open_files_limit(&self) -> Option<usize> {
        crate::System::open_files_limit().ok()
    }

    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_usage(&self) -> Option<f32> {
        self.gpu_info.gpu_usage
    }

    #[cfg(feature = "gpu")]
    pub fn gpu_memory(&self) -> Option<u64> {
        self.gpu_info.gpu_memory
    }
}

// Kept separate; used only for internal cleanup.
#[cfg(feature = "gpu")]
impl ProcessInner {
    pub(crate) fn remove_counter(&self, gpu_query: &mut Option<Query>) {
        if let Some(gpu_query) = gpu_query {
            if let Some(ref percent_key) = self.gpu_info.percent_key {
                gpu_query.remove_counter(percent_key);
            }
            if let Some(ref memory_key) = self.gpu_info.memory_key {
                gpu_query.remove_counter(memory_key);
            }
        }
    }
}
