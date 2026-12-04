// Take a look at the license at the top of the repository in the LICENSE file.

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::ExitStatus;

use crate::common::DiskUsage;
use crate::{
    CGroupLimits, Error, Gid, KillError, Pid, ProcessInner, ProcessStatus, Signal, ThreadKind, Uid,
};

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
/// Some values (for example `exe` and `cmd`) are computed on every call; the
/// rest reflect the last refresh.
#[doc = include_str!("../../docs/snippets/process.md")]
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
    pub fn name(&self) -> &OsStr {
        self.inner.name()
    }

    /// Returns the command line.
    ///
    /// **Important**
    ///
    /// On **Windows**, `administrator` privileges may be required to access this
    /// information.
    pub fn cmd(&self) -> &[OsString] {
        self.inner.cmd()
    }

    /// Returns the path to the process executable.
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
    pub fn pid(&self) -> Pid {
        self.inner.pid()
    }

    /// Returns the limits of the process cgroup, or `None` when none exist.
    ///
    /// Computed on every call.
    ///
    /// Implemented only on Linux. It always returns `None` on all other systems.
    pub fn cgroup_limits(&self) -> Option<CGroupLimits> {
        self.inner.cgroup_limits()
    }

    /// Returns the environment variables of the process.
    pub fn environ(&self) -> &[OsString] {
        self.inner.environ()
    }

    /// Returns the current working directory.
    pub fn cwd(&self) -> Option<&Path> {
        self.inner.cwd()
    }

    /// Returns the path of the root directory.
    ///
    /// Not implemented on NetBSD.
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
    /// [size of virtual memory]: https://en.wikipedia.org/wiki/Virtual_memory
    pub fn virtual_memory(&self) -> u64 {
        self.inner.virtual_memory()
    }

    /// Returns the parent PID.
    pub fn parent(&self) -> Option<Pid> {
        self.inner.parent()
    }

    /// Returns the process status.
    pub fn status(&self) -> ProcessStatus {
        self.inner.status()
    }

    /// Returns the time the process started, in seconds since the epoch.
    pub fn start_time(&self) -> u64 {
        self.inner.start_time()
    }

    /// Returns how long the process has been running, in seconds.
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
    pub fn cpu_usage(&self) -> f32 {
        self.inner.cpu_usage()
    }

    /// Returns the total accumulated CPU time in CPU-milliseconds. On a
    /// multi-core machine, the value can exceed the process clock run time.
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
    pub fn disk_usage(&self) -> DiskUsage {
        self.inner.disk_usage()
    }

    /// Returns the ID of the user that owns this process, or `None` if the
    /// information could not be retrieved. To resolve it to a [`User`], use
    /// [`Users::get_user_by_id`].
    ///
    /// [`User`]: crate::User
    /// [`Users::get_user_by_id`]: crate::Users::get_user_by_id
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
    pub fn effective_user_id(&self) -> Option<&Uid> {
        self.inner.effective_user_id()
    }

    /// Returns the group ID of the process.
    ///
    /// Always returns `None` on Windows.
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
    pub fn effective_group_id(&self) -> Option<Gid> {
        self.inner.effective_group_id()
    }

    /// Returns the session ID of the process, or `None` if it could not be
    /// retrieved.
    ///
    /// Computed on every call.
    pub fn session_id(&self) -> Option<Pid> {
        self.inner.session_id()
    }

    /// Returns the tasks run by this process, or `None` when there are none.
    ///
    /// Always returns `None` on platforms other than Linux.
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
    /// [`System::refresh_processes`][crate::system::System::refresh_processes].
    pub fn exists(&self) -> bool {
        self.inner.exists()
    }

    /// Returns the number of open files in the process.
    ///
    /// Returns `None` if retrieval fails or the current system is unsupported.
    pub fn open_files(&self) -> Option<usize> {
        self.inner.open_files()
    }

    /// Returns the maximum number of open files for the process.
    ///
    /// Returns `None` if retrieval fails or the current system is unsupported.
    pub fn open_files_limit(&self) -> Option<usize> {
        self.inner.open_files_limit()
    }

    /// Returns the total GPU usage of this process, as a percentage across all
    /// GPUs.
    ///
    /// Returns `None` if retrieval fails or the current system is unsupported.
    #[cfg(feature = "gpu")]
    pub fn gpu_usage(&self) -> Option<f32> {
        self.inner.gpu_usage()
    }

    /// Returns the GPU memory used by this process across all GPUs, in bytes. This
    /// is not necessarily VRAM; it is the memory used by the GPUs.
    ///
    /// Returns `None` if retrieval fails or the current system is unsupported.
    #[cfg(feature = "gpu")]
    pub fn gpu_memory(&self) -> Option<u64> {
        self.inner.gpu_memory()
    }
}

/// Returns the PID of the current process.
///
/// Returns `Err` when the platform is not supported.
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
