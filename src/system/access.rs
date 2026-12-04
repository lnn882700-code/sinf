// Take a look at the license at the top of the repository in the LICENSE file.

use std::collections::HashMap;
use std::ffi::OsStr;

use super::System;
use crate::{CGroupLimits, Cpu, Pid, Process};

impl System {
    /// Returns the process list.
    pub fn processes(&self) -> &HashMap<Pid, Process> {
        self.inner.processes()
    }

    /// Returns the process with the given `pid`, or `None` if no such process exists.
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
    pub fn processes_by_name<'a: 'b, 'b>(
        &'a self,
        name: &'b OsStr,
    ) -> impl Iterator<Item = &'a Process> + 'b {
        let needle = name.as_encoded_bytes();
        self.processes()
            .values()
            .filter(move |process| contains_bytes(process.name().as_encoded_bytes(), needle))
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
    pub fn global_cpu_usage(&self) -> f32 {
        self.inner.global_cpu_usage()
    }

    /// Returns the CPU list.
    ///
    /// The list is empty until [`System::refresh_cpu_specifics`] or
    /// [`System::refresh_specifics`] runs with `cpu` enabled.
    pub fn cpus(&self) -> &[Cpu] {
        self.inner.cpus()
    }

    /// Returns the RAM size in bytes.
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
    pub fn available_memory(&self) -> u64 {
        self.inner.available_memory()
    }

    /// Returns the amount of used RAM in bytes.
    pub fn used_memory(&self) -> u64 {
        self.inner.used_memory()
    }

    /// Returns the SWAP size in bytes.
    pub fn total_swap(&self) -> u64 {
        self.inner.total_swap()
    }

    /// Returns the amount of free SWAP in bytes.
    pub fn free_swap(&self) -> u64 {
        self.inner.free_swap()
    }

    /// Returns the amount of used SWAP in bytes.
    pub fn used_swap(&self) -> u64 {
        self.inner.used_swap()
    }

    /// Returns the limits of the root cgroup, or `None` when none exist.
    ///
    /// Computed on every call.
    ///
    /// Implemented only on Linux. It always returns `None` on all other systems.
    pub fn cgroup_limits(&self) -> Option<CGroupLimits> {
        self.inner.cgroup_limits()
    }
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    let Some((&first, rest)) = needle.split_first() else {
        return true;
    };

    haystack
        .windows(needle.len())
        .any(|window| window[0] == first && &window[1..] == rest)
}

#[cfg(test)]
mod tests {
    use super::contains_bytes;

    #[test]
    fn process_name_search_matches_byte_substrings() {
        assert!(contains_bytes(b"worker", b""));
        assert!(contains_bytes(b"worker", b"ork"));
        assert!(!contains_bytes(b"worker", b"missing"));
        assert!(contains_bytes(b"worker\xff", b"r\xff"));
        assert!(!contains_bytes(b"worker\xff", b"r\xfe"));
    }
}
