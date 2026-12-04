// Take a look at the license at the top of the repository in the LICENSE file.

use super::*;

impl SystemInner {
    pub(crate) fn new() -> Result<Self, Error> {
        Ok(Self {
            process_list: HashMap::with_capacity(200),
            mem_total: 0,
            mem_free: 0,
            mem_available: 0,
            mem_used: 0,
            swap_total: 0,
            swap_used: 0,
            system_info: SystemInfo::new(),
            cpus: CpusWrapper::new(),
        })
    }

    pub(crate) fn refresh_memory_specifics(&mut self, refresh_kind: MemoryRefreshKind) {
        if refresh_kind.ram() {
            if self.mem_total == 0 {
                self.mem_total = self.system_info.get_total_memory();
            }
            self.mem_used = self.system_info.get_used_memory();
            self.mem_free = self.system_info.get_free_memory();
            self.mem_available = self.system_info.get_available_memory();
        }
        if refresh_kind.swap() {
            let (swap_used, swap_total) = self.system_info.get_swap_info();
            self.swap_total = swap_total;
            self.swap_used = swap_used;
        }
    }

    pub(crate) fn cgroup_limits(&self) -> Option<crate::CGroupLimits> {
        None
    }

    pub(crate) fn refresh_cpu_specifics(&mut self, refresh_kind: CpuRefreshKind) {
        self.cpus.refresh(refresh_kind)
    }

    pub(crate) fn refresh_cpu_list(&mut self, refresh_kind: CpuRefreshKind) {
        self.cpus = CpusWrapper::new();
        self.cpus.refresh(refresh_kind);
    }

    pub(crate) fn refresh_processes_specifics(
        &mut self,
        processes_to_update: ProcessesToUpdate<'_>,
        refresh_kind: ProcessRefreshKind,
    ) -> usize {
        unsafe { self.refresh_procs(processes_to_update, refresh_kind) }
    }

    // Shared portion; move it into a common file to avoid duplication.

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
        self.cpus.global_cpu_usage
    }

    pub(crate) fn cpus(&self) -> &[Cpu] {
        &self.cpus.cpus
    }

    pub(crate) fn total_memory(&self) -> u64 {
        self.mem_total
    }

    pub(crate) fn free_memory(&self) -> u64 {
        self.mem_free
    }

    pub(crate) fn available_memory(&self) -> u64 {
        self.mem_available
    }

    pub(crate) fn used_memory(&self) -> u64 {
        self.mem_used
    }

    pub(crate) fn total_swap(&self) -> u64 {
        self.swap_total
    }

    pub(crate) fn free_swap(&self) -> u64 {
        self.swap_total - self.swap_used
    }

    pub(crate) fn used_swap(&self) -> u64 {
        self.swap_used
    }

    pub(crate) fn uptime() -> Result<u64, Error> {
        unsafe {
            let csec = libc::time(std::ptr::null_mut());

            Ok(libc::difftime(csec, Self::boot_time()? as _) as u64)
        }
    }

    pub(crate) fn boot_time() -> Result<u64, Error> {
        boot_time()
    }

    pub(crate) fn load_average() -> Result<LoadAvg, Error> {
        let mut loads = vec![0f64; 3];
        unsafe {
            if libc::getloadavg(loads.as_mut_ptr(), 3) == -1 {
                Err(Error::from("getloadavg failed"))
            } else {
                Ok(LoadAvg {
                    one: loads[0],
                    five: loads[1],
                    fifteen: loads[2],
                })
            }
        }
    }

    pub(crate) fn name() -> Result<String, Error> {
        let mut os_type: [c_int; 2] = [0; 2];
        unsafe {
            init_mib(b"kern.ostype\0", &mut os_type);
            Ok(get_system_info(&os_type).unwrap_or_else(|| "FreeBSD".to_owned()))
        }
    }

    pub(crate) fn os_version() -> Result<String, Error> {
        let mut os_release: [c_int; 2] = [0; 2];
        unsafe {
            init_mib(b"kern.osrelease\0", &mut os_release);
            // Returns values such as "13.0-RELEASE"; keep everything before the "-".
            match get_system_info(&os_release)
                .and_then(|s| s.split('-').next().map(|s| s.to_owned()))
            {
                Some(info) => Ok(info),
                None => Err(Error::Other("failed to retrieve OS version".into())),
            }
        }
    }

    pub(crate) fn long_os_version() -> Result<String, Error> {
        let mut os_release: [c_int; 2] = [0; 2];
        unsafe {
            init_mib(b"kern.version\0", &mut os_release);
            match get_system_info(&os_release) {
                Some(info) => Ok(info),
                None => Err(Error::Other("failed to retrieve long OS version".into())),
            }
        }
    }

    pub(crate) fn host_name() -> Result<String, Error> {
        let mut hostname: [c_int; 2] = [0; 2];
        unsafe {
            init_mib(b"kern.hostname\0", &mut hostname);
            match get_system_info(&hostname) {
                Some(info) => Ok(info),
                None => Err(Error::Other("failed to retrieve host name".into())),
            }
        }
    }

    pub(crate) fn kernel_version() -> Result<String, Error> {
        unsafe {
            let mut kern_version: libc::c_int = 0;
            if get_sys_value_by_name(b"kern.osrevision\0", &mut kern_version) {
                Ok(kern_version.to_string())
            } else {
                Err(Error::Other("failed to retrieve kernel version".into()))
            }
        }
    }

    pub(crate) fn distribution_id() -> String {
        std::env::consts::OS.to_owned()
    }

    pub(crate) fn distribution_id_like() -> Vec<String> {
        Vec::new()
    }

    pub(crate) fn kernel_name() -> Option<&'static str> {
        Some("FreeBSD")
    }

    pub(crate) fn cpu_arch() -> Option<String> {
        let mut arch_str: [libc::c_char; 32] = [0; 32];
        let mib = [libc::CTL_HW as _, libc::HW_MACHINE as _];

        unsafe { get_sys_value_str(&mib, &mut arch_str).and_then(|arch| arch.into_string().ok()) }
    }

    pub(crate) fn physical_core_count() -> Result<usize, Error> {
        let mut physical_core_count: u32 = 0;

        unsafe {
            if get_sys_value_by_name(b"hw.ncpu\0", &mut physical_core_count) {
                Ok(physical_core_count as _)
            } else {
                Err(Error::Other(
                    "failed to retrieve physical core count".into(),
                ))
            }
        }
    }

    pub(crate) fn open_files_limit() -> Result<usize, Error> {
        let mut value = 0u32;
        unsafe {
            if get_sys_value_by_name(b"kern.maxfilesperproc\0", &mut value) {
                Ok(value as _)
            } else {
                Err(Error::Other("failed to retrieve open files limit".into()))
            }
        }
    }
}

impl SystemInner {
    unsafe fn refresh_procs(
        &mut self,
        processes_to_update: ProcessesToUpdate<'_>,
        refresh_kind: ProcessRefreshKind,
    ) -> usize {
        let (op, arg) = match processes_to_update {
            ProcessesToUpdate::Some(&[]) => return 0,
            ProcessesToUpdate::Some(&[pid]) => (libc::KERN_PROC_PID, pid.as_u32() as c_int),
            _ => (libc::KERN_PROC_PROC, 0),
        };

        let Some(kd) = self.system_info.get_kd() else {
            return 0;
        };
        let mut count = 0;
        let kvm_procs = unsafe { libc::kvm_getprocs(kd.as_ptr(), op, arg, &mut count) };
        if count < 1 {
            sinf_debug!("kvm_getprocs returned nothing...");
            return 0;
        }

        #[inline(always)]
        fn real_filter(e: &libc::kinfo_proc, filter: &[Pid]) -> bool {
            filter.contains(&Pid(e.ki_pid))
        }

        #[inline(always)]
        fn empty_filter(_e: &libc::kinfo_proc, _filter: &[Pid]) -> bool {
            true
        }

        #[allow(clippy::type_complexity)]
        let (filter, filter_callback): (
            &[Pid],
            &(dyn Fn(&libc::kinfo_proc, &[Pid]) -> bool + Sync + Send),
        ) = match processes_to_update {
            ProcessesToUpdate::All => (&[], &empty_filter),
            ProcessesToUpdate::Some(pids) => {
                if pids.is_empty() {
                    return 0;
                }
                (pids, &real_filter)
            }
        };

        let nb_updated = AtomicUsize::new(0);

        let new_processes = {
            #[cfg(feature = "multithread")]
            use rayon::iter::{ParallelIterator, ParallelIterator as IterTrait};
            #[cfg(not(feature = "multithread"))]
            use std::iter::Iterator as IterTrait;

            unsafe {
                let kvm_procs: &mut [utils::KInfoProc] =
                    std::slice::from_raw_parts_mut(kvm_procs as _, count as _);

                let fscale = self.system_info.fscale;
                let page_size = self.system_info.page_size as isize;
                let now = get_now();
                let proc_list = utils::WrapMap(UnsafeCell::new(&mut self.process_list));

                IterTrait::filter_map(crate::support::utils::into_iter(kvm_procs), |kproc| {
                    if !filter_callback(kproc, filter) {
                        return None;
                    }
                    let ret = super::process::get_process_data(
                        kproc,
                        &proc_list,
                        page_size,
                        fscale,
                        now,
                        refresh_kind,
                    )
                    .ok()?;
                    nb_updated.fetch_add(1, Ordering::Relaxed);
                    ret
                })
                .collect::<Vec<_>>()
            }
        };

        for process in new_processes {
            self.process_list.insert(process.inner.pid, process);
        }
        unsafe {
            let kvm_procs: &mut [utils::KInfoProc] =
                std::slice::from_raw_parts_mut(kvm_procs as _, count as _);

            for kproc in kvm_procs {
                if let Some(process) = self.process_list.get_mut(&Pid(kproc.ki_pid)) {
                    add_missing_proc_info(&mut self.system_info, kproc, process, refresh_kind, kd);
                }
            }
        }
        nb_updated.into_inner()
    }
}

unsafe fn add_missing_proc_info(
    system_info: &mut SystemInfo,
    kproc: &libc::kinfo_proc,
    proc_: &mut Process,
    refresh_kind: ProcessRefreshKind,
    kd: NonNull<libc::kvm_t>,
) {
    {
        let kd = kd.as_ptr();
        let proc_inner = &mut proc_.inner;
        let cmd_needs_update = refresh_kind
            .cmd()
            .needs_update(|| proc_inner.cmd.is_empty());
        if proc_inner.name.is_empty() || cmd_needs_update {
            let cmd = unsafe { from_cstr_array(libc::kvm_getargv(kd, kproc, 0) as _) };

            if !cmd.is_empty() {
                // First, try to retrieve the name from the command line.
                let p = Path::new(&cmd[0]);
                if let Some(name) = p.file_name() {
                    name.clone_into(&mut proc_inner.name);
                }

                if cmd_needs_update {
                    proc_inner.cmd = cmd;
                }
            }
        }
        unsafe {
            get_exe(&mut proc_inner.exe, proc_inner.pid, refresh_kind);
            system_info.get_proc_missing_info(kproc, proc_inner, refresh_kind);
        }
        if proc_inner.name.is_empty() {
            // The name can be cut short because the `ki_comm` field size is limited, so the
            // command line is preferred whenever possible.
            proc_inner.name = c_buf_to_os_string(&kproc.ki_comm);
        }
        if refresh_kind
            .environ()
            .needs_update(|| proc_inner.environ.is_empty())
        {
            proc_inner.environ = unsafe { from_cstr_array(libc::kvm_getenvv(kd, kproc, 0) as _) };
        }
    }
}
