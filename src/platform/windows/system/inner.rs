// Take a look at the license at the top of the repository in the LICENSE file.

use super::*;

impl SystemInner {
    fn is_windows_eleven() -> bool {
        WINDOWS_ELEVEN_BUILD_NUMBER
            <= Self::kernel_version()
                .unwrap_or_default()
                .parse()
                .unwrap_or(0)
    }
}

impl SystemInner {
    pub(crate) fn new() -> Result<Self, Error> {
        Ok(Self {
            process_list: HashMap::with_capacity(500),
            mem_total: 0,
            mem_available: 0,
            swap_total: 0,
            swap_used: 0,
            cpus: CpusWrapper::new(),
            query: None,
            #[cfg(feature = "gpu")]
            gpu_query: None,
        })
    }

    fn initialize_cpu_counters(&mut self, refresh_kind: CpuRefreshKind) {
        if let Some(ref mut query) = self.query {
            let total_key = r"\Processor(_Total)\% Idle Time";
            if query.add_english_counter(total_key) {
                self.cpus.global.key_used = Some(KeyHandler::new(total_key.to_owned()));
            }
            for (pos, proc_) in self.cpus.iter_mut(refresh_kind).enumerate() {
                let key = format!(r"\Processor({pos})\% Idle Time");
                if query.add_english_counter(&key) {
                    *get_key_used(proc_) = Some(KeyHandler::new(key));
                }
            }
        }
    }

    pub(crate) fn refresh_cpu_specifics(&mut self, refresh_kind: CpuRefreshKind) {
        self.cpus.init_if_needed(refresh_kind);
        if refresh_kind.frequency() {
            self.cpus.get_frequencies();
        }

        // The PDH query computes cpu_usage, and opening it the first time is slow.
        // Skip it when usage is not requested.
        if !refresh_kind.usage() {
            return;
        }

        if self.query.is_none() {
            self.query = Query::new(false);
            self.initialize_cpu_counters(refresh_kind);
        // When the CPU performance counters cannot be opened because the performance
        // counter registry is in an invalid state, recreate the query at the next CPU
        // refresh and ask the performance library to reload the counter registry.
        } else if self.cpus.global.key_used.is_none() {
            self.query = Query::new(true);
            self.initialize_cpu_counters(refresh_kind);
        }
        if let Some(ref mut query) = self.query {
            query.refresh();
            if let Some(ref key_used) = self.cpus.global.key_used {
                #[allow(clippy::single_match)]
                match query.get(&key_used.unique_id) {
                    Some(total_idle_time) => {
                        self.cpus.global.set_cpu_usage(100.0 - total_idle_time);
                    }
                    None => sinf_debug!("global_key_idle disappeared"),
                }
            }
            for cpu in self.cpus.iter_mut(refresh_kind) {
                if let Some(ref key_used) = *get_key_used(cpu) {
                    #[allow(clippy::single_match)]
                    match query.get(&key_used.unique_id) {
                        Some(idle_time) => {
                            cpu.inner.set_cpu_usage(100.0 - idle_time);
                        }
                        None => sinf_debug!("key_used disappeared"),
                    }
                }
            }
        }
    }

    pub(crate) fn refresh_cpu_list(&mut self, refresh_kind: CpuRefreshKind) {
        self.cpus = CpusWrapper::new();
        self.refresh_cpu_specifics(refresh_kind);
    }

    pub(crate) fn refresh_memory_specifics(&mut self, refresh_kind: MemoryRefreshKind) {
        unsafe {
            if refresh_kind.ram() {
                let mut mem_info: MEMORYSTATUSEX = zeroed();
                mem_info.dwLength = size_of::<MEMORYSTATUSEX>() as _;
                let _err = GlobalMemoryStatusEx(&mut mem_info);
                self.mem_total = mem_info.ullTotalPhys as _;
                self.mem_available = mem_info.ullAvailPhys as _;
            }
            if refresh_kind.swap() {
                let mut perf_info: PERFORMANCE_INFORMATION = zeroed();
                if K32GetPerformanceInfo(&mut perf_info, size_of::<PERFORMANCE_INFORMATION>() as _)
                    .as_bool()
                {
                    let page_size = perf_info.PageSize as u64;
                    let physical_total = perf_info.PhysicalTotal as u64;
                    let commit_limit = perf_info.CommitLimit as u64;
                    let commit_total = perf_info.CommitTotal as u64;
                    self.swap_total =
                        page_size.saturating_mul(commit_limit.saturating_sub(physical_total));
                    self.swap_used =
                        page_size.saturating_mul(commit_total.saturating_sub(physical_total));
                }
            }
        }
    }

    pub(crate) fn cgroup_limits(&self) -> Option<crate::CGroupLimits> {
        None
    }

    #[allow(clippy::cast_ptr_alignment)]
    pub(crate) fn refresh_processes_specifics(
        &mut self,
        processes_to_update: ProcessesToUpdate<'_>,
        refresh_kind: ProcessRefreshKind,
    ) -> usize {
        #[inline(always)]
        fn real_filter(e: Pid, filter: &[Pid]) -> bool {
            filter.contains(&e)
        }

        #[inline(always)]
        fn empty_filter(_e: Pid, _filter: &[Pid]) -> bool {
            true
        }

        #[allow(clippy::type_complexity)]
        let (filter_array, filter_callback): (
            &[Pid],
            &(dyn Fn(Pid, &[Pid]) -> bool + Sync + Send),
        ) = match processes_to_update {
            ProcessesToUpdate::All => (&[], &empty_filter),
            ProcessesToUpdate::Some(pids) => {
                if pids.is_empty() {
                    return 0;
                }
                (pids, &real_filter)
            }
        };

        let now = get_now();

        let nb_cpus = if refresh_kind.cpu() {
            self.cpus.len() as u64
        } else {
            0
        };

        // Use CreateToolhelp32Snapshot to take a snapshot of all running processes,
        // and convert a failure into an error.
        let snapshot = match unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) } {
            Ok(handle) => handle,
            Err(_err) => {
                sinf_debug!(
                    "Error capturing process snapshot: CreateToolhelp32Snapshot returned {}",
                    _err
                );
                return 0;
            }
        };

        // This owns the handle and ensures that it is closed when dropped.
        let snapshot = unsafe { Owned::new(snapshot) };

        // https://learn.microsoft.com/en-us/windows/win32/api/tlhelp32/ns-tlhelp32-processentry32w
        // The Microsoft documentation requires the 'dwSize' field of PROCESSENTRY32W to be
        // set to the size of PROCESSENTRY32W before Process32FirstW is called; otherwise
        // Process32FirstW fails.
        let mut process_entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };

        let mut num_procs = 0; // Tracks the number of updated processes.
        let process_list = &mut self.process_list;

        // Process the first entry.
        unsafe {
            if let Err(_error) = Process32FirstW(*snapshot, &mut process_entry) {
                sinf_debug!("Process32FirstW has failed: {_error:?}");
                return 0;
            }
        }

        #[cfg(feature = "gpu")]
        if (refresh_kind.gpu_usage() || refresh_kind.gpu_memory())
            && let Some(gpu_query) = self.gpu_query.as_mut()
        {
            gpu_query.refresh();
        }

        // Iterate over the processes in the snapshot, using Process32NextW to read
        // each subsequent PROCESSENTRY32W.
        loop {
            let proc_id = Pid::from_u32(process_entry.th32ProcessID);

            if filter_callback(proc_id, filter_array) {
                // The process is already listed.
                if let Some(p) = process_list.get_mut(&proc_id) {
                    // Update it with the most recent information.
                    let p = &mut p.inner;
                    p.update(
                        refresh_kind,
                        nb_cpus,
                        now,
                        false,
                        process_entry.cntThreads,
                        #[cfg(feature = "gpu")]
                        &mut self.gpu_query,
                    );

                    // Update the parent process.
                    let parent = if process_entry.th32ParentProcessID == 0 {
                        None
                    } else {
                        Some(Pid::from_u32(process_entry.th32ParentProcessID))
                    };

                    p.parent = parent;
                } else {
                    // Build a new 'ProcessInner' from the Windows PROCESSENTRY32W struct.
                    let mut p = ProcessInner::from_process_entry(&process_entry, now);
                    p.update(
                        refresh_kind,
                        nb_cpus,
                        now,
                        false,
                        process_entry.cntThreads,
                        #[cfg(feature = "gpu")]
                        &mut self.gpu_query,
                    );
                    process_list.insert(proc_id, Process { inner: p });
                }

                num_procs += 1;
            }

            // Nothing left to process.
            if unsafe { Process32NextW(*snapshot, &mut process_entry).is_err() } {
                break;
            }
        }

        num_procs
    }

    pub(crate) fn processes(&self) -> &HashMap<Pid, Process> {
        &self.process_list
    }

    pub(crate) fn processes_mut(&mut self) -> &mut HashMap<Pid, Process> {
        &mut self.process_list
    }

    pub(crate) fn process(&self, pid: Pid) -> Option<&Process> {
        self.process_list.get(&pid)
    }

    pub(crate) fn global_cpu_usage(&self) -> f32 {
        self.cpus.global_cpu_usage()
    }

    pub(crate) fn cpus(&self) -> &[Cpu] {
        self.cpus.cpus()
    }

    pub(crate) fn total_memory(&self) -> u64 {
        self.mem_total
    }

    pub(crate) fn free_memory(&self) -> u64 {
        // MEMORYSTATUSEX does not report free memory.
        self.mem_available
    }

    pub(crate) fn available_memory(&self) -> u64 {
        self.mem_available
    }

    pub(crate) fn used_memory(&self) -> u64 {
        self.mem_total.saturating_sub(self.mem_available)
    }

    pub(crate) fn total_swap(&self) -> u64 {
        self.swap_total
    }

    pub(crate) fn free_swap(&self) -> u64 {
        self.swap_total.saturating_sub(self.swap_used)
    }

    pub(crate) fn used_swap(&self) -> u64 {
        self.swap_used
    }

    pub(crate) fn uptime() -> Result<u64, Error> {
        unsafe { Ok(GetTickCount64() / 1_000) }
    }

    pub(crate) fn boot_time() -> Result<u64, Error> {
        unsafe { boot_time() }
    }

    pub(crate) fn load_average() -> Result<LoadAvg, Error> {
        get_load_average()
    }

    pub(crate) fn name() -> Result<String, Error> {
        Ok("Windows".to_owned())
    }

    pub(crate) fn long_os_version() -> Result<String, Error> {
        if Self::is_windows_eleven() {
            return match get_reg_string_value(
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                "ProductName",
            ) {
                Some(product_name) => Ok(product_name.replace("Windows 10 ", "Windows 11 ")),
                None => Err(Error::Other("failed to retrieve long OS version".into())),
            };
        }
        match get_reg_string_value(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "ProductName",
        ) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve long OS version".into())),
        }
    }

    pub(crate) fn host_name() -> Result<String, Error> {
        get_dns_hostname()
    }

    pub(crate) fn kernel_version() -> Result<String, Error> {
        match get_reg_string_value(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuildNumber",
        ) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve kernel version".into())),
        }
    }

    pub(crate) fn os_version() -> Result<String, Error> {
        let build_number = get_reg_string_value(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuildNumber",
        )
        .unwrap_or_default();
        let major = if Self::is_windows_eleven() {
            11u32
        } else {
            u32::from_le_bytes(
                get_reg_value_u32(
                    HKEY_LOCAL_MACHINE,
                    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                    "CurrentMajorVersionNumber",
                )
                .unwrap_or_default(),
            )
        };
        Ok(format!("{major} ({build_number})"))
    }

    pub(crate) fn distribution_id() -> String {
        std::env::consts::OS.to_owned()
    }

    pub(crate) fn distribution_id_like() -> Vec<String> {
        Vec::new()
    }

    pub(crate) fn kernel_name() -> Option<&'static str> {
        Some("Windows")
    }

    pub(crate) fn cpu_arch() -> Option<String> {
        unsafe {
            // https://docs.microsoft.com/fr-fr/windows/win32/api/sysinfoapi/ns-sysinfoapi-system_info
            let mut info = SYSTEM_INFO::default();
            GetSystemInfo(&mut info);
            match info.Anonymous.Anonymous.wProcessorArchitecture {
                SystemInformation::PROCESSOR_ARCHITECTURE_ALPHA => Some("alpha".to_string()),
                SystemInformation::PROCESSOR_ARCHITECTURE_ALPHA64 => Some("alpha64".to_string()),
                SystemInformation::PROCESSOR_ARCHITECTURE_AMD64 => Some("x86_64".to_string()),
                SystemInformation::PROCESSOR_ARCHITECTURE_ARM => Some("arm".to_string()),
                SystemInformation::PROCESSOR_ARCHITECTURE_ARM32_ON_WIN64 => Some("arm".to_string()),
                SystemInformation::PROCESSOR_ARCHITECTURE_ARM64 => Some("arm64".to_string()),
                SystemInformation::PROCESSOR_ARCHITECTURE_IA32_ON_ARM64
                | SystemInformation::PROCESSOR_ARCHITECTURE_IA32_ON_WIN64 => {
                    Some("ia32".to_string())
                }
                SystemInformation::PROCESSOR_ARCHITECTURE_IA64 => Some("ia64".to_string()),
                SystemInformation::PROCESSOR_ARCHITECTURE_INTEL => Some("x86".to_string()),
                SystemInformation::PROCESSOR_ARCHITECTURE_MIPS => Some("mips".to_string()),
                SystemInformation::PROCESSOR_ARCHITECTURE_PPC => Some("powerpc".to_string()),
                _ => None,
            }
        }
    }

    pub(crate) fn physical_core_count() -> Result<usize, Error> {
        get_physical_core_count()
    }

    pub(crate) fn open_files_limit() -> Result<usize, Error> {
        // When using the C run-time libraries, the limit is _NHANDLE_, defined as:
        //
        // ```
        // #define IOINFO_L2E          6
        // #define IOINFO_ARRAY_ELTS   (1 << IOINFO_L2E)
        // #define IOINFO_ARRAYS       128
        // #define _NHANDLE_ (IOINFO_ARRAYS * IOINFO_ARRAY_ELTS)
        // ```
        //
        // The result is 128 * (1 << 6) = 8192.
        Ok(8192)
    }
}
