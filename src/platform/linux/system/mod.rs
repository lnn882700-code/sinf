// Take a look at the license at the top of the repository in the LICENSE file.

use crate::sys::cpu::{CpusWrapper, get_physical_core_count};
use crate::sys::process::{compute_cpu_usage, refresh_procs};
use crate::sys::utils::{get_all_utf8_data, to_u64};
use crate::{
    Cpu, CpuRefreshKind, Error, LoadAvg, MemoryRefreshKind, Pid, Process, ProcessRefreshKind,
    ProcessesToUpdate,
};

use libc::{self, _SC_CLK_TCK, _SC_HOST_NAME_MAX, _SC_PAGESIZE, c_char, sysconf};

use std::collections::HashMap;
use std::ffi::CStr;
use std::fs::File;
use std::io::Read;
use std::mem::MaybeUninit;
use std::path::Path;
use std::time::Duration;

mod info;

use self::info::InfoType;
#[cfg(target_os = "android")]
use self::info::get_system_info_android;
#[cfg(not(target_os = "android"))]
use self::info::get_system_info_linux;
use self::info::read_table;
use self::info::system_info_as_list;

#[cfg(test)]
mod tests;

unsafe fn getrlimit() -> Option<libc::rlimit> {
    let mut limits = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };

    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limits) } != 0 {
        None
    } else {
        Some(limits)
    }
}

declare_signals! {
    libc::c_int,
    Signal::Hangup => libc::SIGHUP,
    Signal::Interrupt => libc::SIGINT,
    Signal::Quit => libc::SIGQUIT,
    Signal::Illegal => libc::SIGILL,
    Signal::Trap => libc::SIGTRAP,
    Signal::Abort => libc::SIGABRT,
    Signal::IOT => libc::SIGIOT,
    Signal::Bus => libc::SIGBUS,
    Signal::FloatingPointException => libc::SIGFPE,
    Signal::Kill => libc::SIGKILL,
    Signal::User1 => libc::SIGUSR1,
    Signal::Segv => libc::SIGSEGV,
    Signal::User2 => libc::SIGUSR2,
    Signal::Pipe => libc::SIGPIPE,
    Signal::Alarm => libc::SIGALRM,
    Signal::Term => libc::SIGTERM,
    Signal::Child => libc::SIGCHLD,
    Signal::Continue => libc::SIGCONT,
    Signal::Stop => libc::SIGSTOP,
    Signal::TSTP => libc::SIGTSTP,
    Signal::TTIN => libc::SIGTTIN,
    Signal::TTOU => libc::SIGTTOU,
    Signal::Urgent => libc::SIGURG,
    Signal::XCPU => libc::SIGXCPU,
    Signal::XFSZ => libc::SIGXFSZ,
    Signal::VirtualAlarm => libc::SIGVTALRM,
    Signal::Profiling => libc::SIGPROF,
    Signal::Winch => libc::SIGWINCH,
    Signal::IO => libc::SIGIO,
    Signal::Poll => libc::SIGPOLL,
    Signal::Power => libc::SIGPWR,
    Signal::Sys => libc::SIGSYS,
}

#[doc = r#"Returns the signals supported on this system. Used by
[`Process::kill_with`][crate::Process::kill_with].

"#]
pub const SUPPORTED_SIGNALS: &[crate::Signal] = supported_signals();
#[doc = r#"Minimum interval used internally by `sinf` when refreshing CPU time.

The value differs between operating systems.

The interval exists because refreshing too often drives process CPU usage to `0`; on
Linux it instead reports the maximum value (`number of CPUs * 100`)."#]
pub const MINIMUM_CPU_UPDATE_INTERVAL: Duration = Duration::from_millis(200);

fn boot_time() -> Result<u64, Error> {
    if let Ok(buf) = File::open("/proc/stat").and_then(|mut f| {
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        Ok(buf)
    }) {
        let line = buf.split(|c| *c == b'\n').find(|l| l.starts_with(b"btime"));

        if let Some(line) = line
            && let Some(btime) = line
                .split(|x| *x == b' ')
                .filter(|s| !s.is_empty())
                .nth(1)
                .map(to_u64)
        {
            return Ok(btime);
        }
    }
    // Fall back because either "btime" was missing or "/proc/stat" was unavailable.
    unsafe {
        let mut up: libc::timespec = std::mem::zeroed();
        if libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut up) == 0 {
            Ok(up.tv_sec as u64)
        } else {
            Err(Error::from(
                "clock_gettime failed: boot time cannot be retrieved",
            ))
        }
    }
}

pub(crate) struct SystemInfo {
    pub(crate) page_size_b: u64,
    pub(crate) clock_cycle: u64,
    pub(crate) boot_time: u64,
}

impl SystemInfo {
    fn new() -> Self {
        unsafe {
            Self {
                page_size_b: sysconf(_SC_PAGESIZE) as _,
                clock_cycle: sysconf(_SC_CLK_TCK) as _,
                boot_time: boot_time().unwrap_or(0),
            }
        }
    }
}

pub(crate) struct SystemInner {
    process_list: HashMap<Pid, Process>,
    mem_total: u64,
    mem_free: u64,
    mem_available: u64,
    mem_buffers: u64,
    mem_page_cache: u64,
    mem_shmem: u64,
    mem_slab_reclaimable: u64,
    swap_total: u64,
    swap_free: u64,
    info: SystemInfo,
    cpus: CpusWrapper,
}

impl SystemInner {
    /// A CPU usage computation can occasionally exceed `"number of CPUs" * 100`.
    ///
    /// The maximum is computed ahead of time, and process CPU usage is clamped so it never
    /// exceeds that value.
    fn get_max_process_cpu_usage(&self) -> f32 {
        self.cpus.len() as f32 * 100.
    }

    fn update_procs_cpu(&mut self, refresh_kind: ProcessRefreshKind) {
        if !refresh_kind.cpu() {
            return;
        }
        self.cpus
            .refresh_if_needed(true, CpuRefreshKind::nothing().with_usage());

        if self.cpus.is_empty() {
            sinf_debug!("cannot compute processes CPU usage: no CPU found...");
            return;
        }
        let (new, old) = self.cpus.get_global_raw_times();
        let total_time = if old > new { 1 } else { new - old };
        let total_time = total_time as f32 / self.cpus.len() as f32;
        let max_value = self.get_max_process_cpu_usage();

        for proc_ in self.process_list.values_mut() {
            compute_cpu_usage(&mut proc_.inner, total_time, max_value);
        }
    }

    fn refresh_cpus(&mut self, only_update_global_cpu: bool, refresh_kind: CpuRefreshKind) {
        self.cpus.refresh(only_update_global_cpu, refresh_kind);
    }
}

impl SystemInner {
    pub(crate) fn new() -> Result<Self, Error> {
        Ok(Self {
            process_list: HashMap::new(),
            mem_total: 0,
            mem_free: 0,
            mem_available: 0,
            mem_buffers: 0,
            mem_page_cache: 0,
            mem_shmem: 0,
            mem_slab_reclaimable: 0,
            swap_total: 0,
            swap_free: 0,
            cpus: CpusWrapper::new(),
            info: SystemInfo::new(),
        })
    }

    pub(crate) fn refresh_memory_specifics(&mut self, refresh_kind: MemoryRefreshKind) {
        if !refresh_kind.ram() && !refresh_kind.swap() {
            return;
        }
        let mut mem_available_found = false;
        read_table("/proc/meminfo", ':', |key, value_kib| {
            let field = match key {
                "MemTotal" => &mut self.mem_total,
                "MemFree" => &mut self.mem_free,
                "MemAvailable" => {
                    mem_available_found = true;
                    &mut self.mem_available
                }
                "Buffers" => &mut self.mem_buffers,
                "Cached" => &mut self.mem_page_cache,
                "Shmem" => &mut self.mem_shmem,
                "SReclaimable" => &mut self.mem_slab_reclaimable,
                "SwapTotal" => &mut self.swap_total,
                "SwapFree" => &mut self.swap_free,
                _ => return,
            };
            // `/proc/meminfo` reports KiB despite saying "kB"; convert it.
            *field = value_kib.saturating_mul(1_024);
        });

        // Linux < 3.14 may not provide MemAvailable in /proc/meminfo, so available memory falls
        // back to the older estimate.
        // https://github.com/KittyKatt/screenFetch/issues/386#issuecomment-249312716
        if !mem_available_found {
            self.mem_available = self
                .mem_free
                .saturating_add(self.mem_buffers)
                .saturating_add(self.mem_page_cache)
                .saturating_add(self.mem_slab_reclaimable)
                .saturating_sub(self.mem_shmem);
        }
    }

    pub(crate) fn cgroup_limits(&self) -> Option<crate::CGroupLimits> {
        crate::sys::cgroup::limits_for_system()
    }

    pub(crate) fn refresh_cpu_specifics(&mut self, refresh_kind: CpuRefreshKind) {
        self.refresh_cpus(false, refresh_kind);
    }

    pub(crate) fn refresh_processes_specifics(
        &mut self,
        processes_to_update: ProcessesToUpdate<'_>,
        refresh_kind: ProcessRefreshKind,
    ) -> usize {
        let uptime = Self::uptime().unwrap_or(0);
        let nb_updated = refresh_procs(
            &mut self.process_list,
            Path::new("/proc"),
            uptime,
            &self.info,
            processes_to_update,
            refresh_kind,
        );
        self.update_procs_cpu(refresh_kind);
        nb_updated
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
        self.cpus.global_cpu.usage()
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
        self.mem_total - self.mem_available
    }

    pub(crate) fn total_swap(&self) -> u64 {
        self.swap_total
    }

    pub(crate) fn free_swap(&self) -> u64 {
        self.swap_free
    }

    // Still needs verification.
    pub(crate) fn used_swap(&self) -> u64 {
        self.swap_total - self.swap_free
    }

    pub(crate) fn uptime() -> Result<u64, Error> {
        if cfg!(not(target_os = "android"))
            && let Ok(content) = get_all_utf8_data("/proc/uptime", 50)
            && let Some(uptime) = content.split('.').next().and_then(|t| t.parse().ok())
        {
            Ok(uptime)
        } else {
            Self::uptime_with_sinf()
        }
    }

    fn uptime_with_sinf() -> Result<u64, Error> {
        unsafe {
            let mut s = MaybeUninit::<libc::sysinfo>::uninit();
            if libc::sysinfo(s.as_mut_ptr()) != 0 {
                Err(Error::from("system info call failed"))
            } else {
                let s = s.assume_init();
                Ok(if s.uptime < 1 { 0 } else { s.uptime as u64 })
            }
        }
    }

    pub(crate) fn boot_time() -> Result<u64, Error> {
        boot_time()
    }

    pub(crate) fn load_average() -> Result<LoadAvg, Error> {
        let mut s = String::new();
        File::open("/proc/loadavg").and_then(|mut f| f.read_to_string(&mut s))?;
        let loads = s
            .trim()
            .split(' ')
            .take(3)
            .filter_map(|val| val.parse::<f64>().ok())
            .collect::<Vec<f64>>();
        Ok(match *loads.as_slice() {
            [one, five, fifteen, ..] => LoadAvg { one, five, fifteen },
            [one, five] => LoadAvg {
                one,
                five,
                fifteen: 0.,
            },
            [one] => LoadAvg {
                one,
                five: 0.,
                fifteen: 0.,
            },
            [] => LoadAvg {
                one: 0.,
                five: 0.,
                fifteen: 0.,
            },
        })
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn name() -> Result<String, Error> {
        match get_system_info_linux(
            InfoType::Name,
            Path::new("/etc/os-release"),
            Path::new("/etc/lsb-release"),
        ) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve system name".into())),
        }
    }

    #[cfg(target_os = "android")]
    pub(crate) fn name() -> Result<String, Error> {
        match get_system_info_android(InfoType::Name) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve system name".into())),
        }
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn long_os_version() -> Result<String, Error> {
        let mut long_name = "Linux".to_owned();

        let distro_name = Self::name();
        let distro_version = Self::os_version();
        if let Ok(distro_version) = &distro_version {
            // Example: "Linux (Ubuntu 24.04)".
            long_name.push_str(" (");
            long_name.push_str(distro_name.as_deref().unwrap_or("unknown"));
            long_name.push(' ');
            long_name.push_str(distro_version);
            long_name.push(')');
        } else if let Ok(distro_name) = &distro_name {
            // Example: "Linux (Ubuntu)".
            long_name.push_str(" (");
            long_name.push_str(distro_name);
            long_name.push(')');
        }

        Ok(long_name)
    }

    #[cfg(target_os = "android")]
    pub(crate) fn long_os_version() -> Result<String, Error> {
        let mut long_name = "Android".to_owned();

        if let Ok(os_version) = Self::os_version() {
            long_name.push(' ');
            long_name.push_str(&os_version);
        }

        // Android's name() comes from the system property "ro.product.model", documented as
        // "The end-user-visible name for the end product". This produces a long OS version such
        // as "Android 15 on Pixel 9 Pro".
        if let Ok(product_name) = Self::name() {
            long_name.push_str(" on ");
            long_name.push_str(&product_name);
        }

        Ok(long_name)
    }

    pub(crate) fn host_name() -> Result<String, Error> {
        unsafe {
            let hostname_max = sysconf(_SC_HOST_NAME_MAX);
            let mut buffer = vec![0_u8; hostname_max as usize];
            if libc::gethostname(buffer.as_mut_ptr() as *mut c_char, buffer.len()) == 0 {
                if let Some(pos) = buffer.iter().position(|x| *x == 0) {
                    // Trim the buffer at the first NUL byte.
                    buffer.resize(pos, 0);
                }
                if let Ok(info) = String::from_utf8(buffer) {
                    return Ok(info);
                }
            } else {
                sinf_debug!("gethostname failed: hostname cannot be retrieved...");
            }
        }
        Err(Error::Other("failed to retrieve host name".into()))
    }

    pub(crate) fn kernel_version() -> Result<String, Error> {
        let mut raw = MaybeUninit::<libc::utsname>::zeroed();

        unsafe {
            if libc::uname(raw.as_mut_ptr()) == 0 {
                let info = raw.assume_init();

                let release = info
                    .release
                    .iter()
                    .filter(|c| **c != 0)
                    .map(|c| *c as u8 as char)
                    .collect::<String>();

                Ok(release)
            } else {
                Err(Error::Other("failed to retrieve kernel version".into()))
            }
        }
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn os_version() -> Result<String, Error> {
        match get_system_info_linux(
            InfoType::OsVersion,
            Path::new("/etc/os-release"),
            Path::new("/etc/lsb-release"),
        ) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve OS version".into())),
        }
    }

    #[cfg(target_os = "android")]
    pub(crate) fn os_version() -> Result<String, Error> {
        match get_system_info_android(InfoType::OsVersion) {
            Some(info) => Ok(info),
            None => Err(Error::Other("failed to retrieve OS version".into())),
        }
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn distribution_id() -> String {
        get_system_info_linux(
            InfoType::DistributionID,
            Path::new("/etc/os-release"),
            Path::new(""),
        )
        .unwrap_or_else(|| std::env::consts::OS.to_owned())
    }

    #[cfg(target_os = "android")]
    pub(crate) fn distribution_id() -> String {
        // get_system_info_android does not support InfoType::DistributionID and always returns
        // None. The call is kept for consistency with the non-Android implementation and to
        // suppress the dead-code warning for DistributionID on Android.
        get_system_info_android(InfoType::DistributionID)
            .unwrap_or_else(|| std::env::consts::OS.to_owned())
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn distribution_id_like() -> Vec<String> {
        system_info_as_list(get_system_info_linux(
            InfoType::DistributionIDLike,
            Path::new("/etc/os-release"),
            Path::new(""),
        ))
    }

    #[cfg(target_os = "android")]
    pub(crate) fn distribution_id_like() -> Vec<String> {
        // get_system_info_android does not support InfoType::DistributionIDLike and always returns
        // None. The call is kept for consistency with the non-Android implementation and to
        // suppress the dead-code warning for DistributionIDLike on Android.
        system_info_as_list(get_system_info_android(InfoType::DistributionIDLike))
    }

    #[cfg(not(target_os = "android"))]
    pub(crate) fn kernel_name() -> Option<&'static str> {
        Some("Linux")
    }

    #[cfg(target_os = "android")]
    pub(crate) fn kernel_name() -> Option<&'static str> {
        Some("Android kernel")
    }

    pub(crate) fn cpu_arch() -> Option<String> {
        let mut raw = MaybeUninit::<libc::utsname>::uninit();

        unsafe {
            if libc::uname(raw.as_mut_ptr()) != 0 {
                return None;
            }
            let info = raw.assume_init();
            // Convert `&[i8]` to `&[u8]`.
            let machine: &[u8] =
                std::slice::from_raw_parts(info.machine.as_ptr() as *const _, info.machine.len());

            CStr::from_bytes_until_nul(machine)
                .ok()
                .and_then(|res| match res.to_str() {
                    Ok(arch) => Some(arch.to_string()),
                    Err(_) => None,
                })
        }
    }

    pub(crate) fn physical_core_count() -> Result<usize, Error> {
        get_physical_core_count()
    }

    pub(crate) fn refresh_cpu_list(&mut self, refresh_kind: CpuRefreshKind) {
        self.cpus = CpusWrapper::new();
        self.refresh_cpu_specifics(refresh_kind);
    }

    pub(crate) fn open_files_limit() -> Result<usize, Error> {
        unsafe {
            match getrlimit() {
                Some(limits) => Ok(limits.rlim_cur as _),
                None => {
                    sinf_debug!("getrlimit failed");
                    Err(Error::Other("failed to retrieve open files limit".into()))
                }
            }
        }
    }
}
