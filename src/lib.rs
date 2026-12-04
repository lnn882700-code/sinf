// Take a look at the license at the top of the repository in the LICENSE file.

#![cfg_attr(
    all(
        feature = "system",
        feature = "disk",
        feature = "component",
        feature = "gpu",
        feature = "network",
        feature = "user"
    ),
    doc = include_str!("../README.md")
)]
#![cfg_attr(
    not(all(
        feature = "system",
        feature = "disk",
        feature = "component",
        feature = "gpu",
        feature = "network",
        feature = "user"
    )),
    doc = "Crate-level documentation is rendered when all features are enabled."
)]
#![cfg_attr(
    feature = "serde",
    doc = r#"

Enabling the `serde` feature makes the public types serializable. The following
example uses `serde_json`:

```rust,ignore
use sinf::system::System;

if let Ok(mut sys) = System::new_all() {
    // Refresh before serializing so the snapshot is complete.
    sys.refresh_all();

    println!("{}", serde_json::to_string(&sys).unwrap());
}
```
"#
)]
#![allow(unknown_lints)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![allow(clippy::upper_case_acronyms)]
#![allow(clippy::non_send_fields_in_send_ty)]
#![allow(renamed_and_removed_lints)]
#![allow(clippy::assertions_on_constants)]

#[macro_use]
mod support;

mod platform;
#[allow(unused_imports)]
use crate::platform::sys;

cfg_select! {
    feature = "unknown-ci" => {
        // Used by CI to verify that unknown targets still compile.
        #[cfg(test)]
    #[allow(dead_code)]
        pub(crate) const MIN_USERS: usize = 0;
    }
    any(
        target_os = "macos", target_os = "ios",
        target_os = "linux", target_os = "android",
        target_os = "freebsd", target_os = "netbsd") =>
    {
        #[cfg(test)]
    #[allow(dead_code)]
        pub(crate) const MIN_USERS: usize = 1;
    }
    windows => {
        #[cfg(test)]
    #[allow(dead_code)]
        pub(crate) const MIN_USERS: usize = 1;
    }
    _ => {
        #[cfg(test)]
    #[allow(dead_code)]
        pub(crate) const MIN_USERS: usize = 0;
    }
}

/// Hardware components and their sensors.
#[cfg(feature = "component")]
pub mod component;
/// Disks and their usage statistics.
#[cfg(feature = "disk")]
pub mod disk;
/// GPUs and PCI device information.
#[cfg(feature = "gpu")]
pub mod gpu;
/// Network interfaces and their addresses.
#[cfg(feature = "network")]
pub mod network;
/// System, CPU, memory, process, motherboard and product information.
#[cfg(feature = "system")]
pub mod system;
/// Users and groups.
#[cfg(feature = "user")]
pub mod user;

/// Types shared by more than one domain.
pub mod common;
/// Convenience re-exports of the most commonly used types.
pub mod prelude;

// Internal re-exports so the backends can keep using `crate::Type` paths.
#[cfg(feature = "component")]
pub(crate) use crate::component::*;
#[cfg(feature = "disk")]
pub(crate) use crate::disk::*;
#[cfg(feature = "gpu")]
pub(crate) use crate::gpu::*;
#[cfg(feature = "network")]
pub(crate) use crate::network::*;
#[cfg(feature = "system")]
pub(crate) use crate::system::*;
#[cfg(feature = "user")]
pub(crate) use crate::user::*;

#[cfg(any(feature = "system", feature = "disk"))]
pub(crate) use crate::common::DiskUsage;
#[cfg(any(feature = "user", feature = "system"))]
pub(crate) use crate::common::{Gid, Uid};

#[cfg(feature = "user")]
pub(crate) use crate::sys::UserInner;
#[cfg(feature = "component")]
pub(crate) use crate::sys::{ComponentInner, ComponentsInner};
#[cfg(feature = "system")]
pub(crate) use crate::sys::{CpuInner, MotherboardInner, ProcessInner, ProductInner, SystemInner};
#[cfg(feature = "disk")]
pub(crate) use crate::sys::{DiskInner, DisksInner};
#[cfg(feature = "gpu")]
pub(crate) use crate::sys::{GpuInner, GpusInner};
#[cfg(feature = "network")]
pub(crate) use crate::sys::{NetworkDataInner, NetworksInner};
#[cfg(feature = "user")]
pub(crate) use crate::user::GroupInner;

pub use crate::support::errors::Error;

// Included so rustfmt can format modules that are compiled out on some targets.
#[cfg(any())]
mod network;
#[cfg(any())]
mod platform;

#[cfg(doctest)]
mod doctest {
    macro_rules! compile_fail_import {
        ($mod_name:ident => $($imports:path),+ $(,)?) => {
            $(#[doc = concat!(r"```compile_fail
use sinf::", stringify!($imports), r";
```
")])+
            mod $mod_name {}
        };
    }

    #[cfg(not(feature = "system"))]
    compile_fail_import!(
        no_system_feature =>
        system::get_current_pid,
        system::CGroupLimits,
        system::Cpu,
        system::CpuRefreshKind,
        system::KillError,
        system::LoadAvg,
        system::MemoryRefreshKind,
        system::Motherboard,
        system::Pid,
        system::Process,
        system::ProcessesToUpdate,
        system::ProcessRefreshKind,
        system::ProcessStatus,
        system::Product,
        system::RefreshKind,
        system::Signal,
        system::System,
        system::ThreadKind,
        system::UpdateKind,
    );

    #[cfg(not(feature = "disk"))]
    compile_fail_import!(
        no_disk_feature =>
        disk::Disk,
        disk::Disks,
        disk::DiskKind,
    );

    #[cfg(not(feature = "component"))]
    compile_fail_import!(
        no_component_feature =>
        component::Component,
        component::Components,
    );

    #[cfg(not(feature = "network"))]
    compile_fail_import!(
        no_network_feature =>
        network::IpNetwork,
        network::MacAddr,
        network::NetworkData,
        network::Networks,
    );

    #[cfg(not(feature = "user"))]
    compile_fail_import!(
        no_user_feature =>
        user::Group,
        user::Groups,
        user::User,
        user::Users,
    );
}

#[cfg(test)]
mod test {
    #[allow(unused_imports)]
    use crate::*;

    #[cfg(all(feature = "unknown-ci", feature = "system"))]
    #[test]
    fn check_unknown_ci_feature() {
        assert!(System::new().is_err());
    }

    // A compilation failure here means the current OS does not implement these
    // items correctly.
    #[cfg(feature = "system")]
    #[test]
    fn check_macro_types() {
        fn check_is_supported(_: bool) {}

        check_is_supported(System::new().is_ok());
    }

    // A compilation failure here means the current OS does not implement these
    // items correctly.
    #[cfg(feature = "system")]
    #[test]
    fn check_macro_types2() {
        fn check_supported_signals(_: &'static [Signal]) {}
        fn check_minimum_cpu_update_interval(_: std::time::Duration) {}

        check_supported_signals(SUPPORTED_SIGNALS);
        check_minimum_cpu_update_interval(MINIMUM_CPU_UPDATE_INTERVAL);
    }

    #[cfg(feature = "user")]
    #[test]
    fn check_uid_gid() {
        let mut users = check_unsupported!(Users::new());
        assert!(users.is_empty());
        users.refresh();
        assert!(users.len() >= MIN_USERS);

        #[cfg(not(target_os = "windows"))]
        {
            let user = users
                .iter()
                .find(|u| u.name() == "root")
                .expect("no root user");
            assert_eq!(**user.id(), 0);
            assert_eq!(*user.group_id(), 0);
            if let Some(user) = users.iter().find(|u| *u.group_id() > 0) {
                assert!(**user.id() > 0);
                assert!(*user.group_id() > 0);
            }
            assert!(users.iter().filter(|u| **u.id() > 0).count() > 0);
        }

        #[cfg(feature = "system")]
        {
            // Verify that `get_user_by_id` resolves the IDs reported by processes.
            if let Ok(s) = System::new_with_specifics(
                RefreshKind::nothing()
                    .with_processes(ProcessRefreshKind::nothing().with_user(UpdateKind::Always)),
            ) {
                assert!(
                    s.processes()
                        .values()
                        .filter_map(|p| p.user_id())
                        .any(|uid| users.get_user_by_id(uid).is_some())
                );
            }
        }
    }

    #[cfg(all(feature = "system", feature = "user"))]
    #[test]
    fn check_all_process_uids_resolvable() {
        // Some Linux user IDs have no entry in the local user database, so they
        // cannot be resolved reliably. The test is skipped on Linux.
        if cfg!(target_os = "linux") {
            return;
        }
        let s = check_unsupported!(System::new_with_specifics(
            RefreshKind::nothing()
                .with_processes(ProcessRefreshKind::nothing().with_user(UpdateKind::Always)),
        ));
        let users = check_unsupported!(Users::new_with_refreshed_list());

        // Every user ID reported by a process must exist in the global user
        // list.
        for process in s.processes().values() {
            if let Some(uid) = process.user_id() {
                assert!(users.get_user_by_id(uid).is_some(), "No UID {uid:?} found");
            }
        }
    }

    #[cfg(feature = "system")]
    #[test]
    fn ensure_is_supported_is_set_correctly() {
        if MIN_USERS > 0 {
            assert!(System::new().is_ok());
        } else {
            assert!(System::new().is_err());
        }
    }

    // A compilation failure here means a public type no longer implements the
    // expected traits.
    #[cfg(any(
        feature = "system",
        feature = "disk",
        feature = "component",
        feature = "user",
        feature = "network"
    ))]
    #[test]
    fn test_send_and_sync() {
        #[allow(dead_code)]
        trait HasSendAndSync: Send + Sync {}

        // Structs
        impl HasSendAndSync for CGroupLimits {}
        impl HasSendAndSync for Component {}
        impl HasSendAndSync for Components {}
        impl HasSendAndSync for Cpu {}
        impl HasSendAndSync for CpuRefreshKind {}
        impl HasSendAndSync for Disk {}
        impl HasSendAndSync for Disks {}
        impl HasSendAndSync for DiskRefreshKind {}
        impl HasSendAndSync for DiskUsage {}
        impl HasSendAndSync for Gid {}
        impl HasSendAndSync for Group {}
        impl HasSendAndSync for Groups {}
        impl HasSendAndSync for IpNetwork {}
        impl HasSendAndSync for LoadAvg {}
        impl HasSendAndSync for MacAddr {}
        impl HasSendAndSync for MemoryRefreshKind {}
        impl HasSendAndSync for NetworkData {}
        impl HasSendAndSync for Networks {}
        impl HasSendAndSync for Pid {}
        impl HasSendAndSync for Process {}
        impl HasSendAndSync for ProcessRefreshKind {}
        impl HasSendAndSync for Product {}
        impl HasSendAndSync for RefreshKind {}
        impl HasSendAndSync for System {}
        impl HasSendAndSync for Uid {}
        impl HasSendAndSync for User {}
        impl HasSendAndSync for Users {}

        // Enums
        impl HasSendAndSync for DiskKind {}
        impl HasSendAndSync for IpNetworkFromStrError {}
        impl HasSendAndSync for KillError {}
        impl HasSendAndSync for MacAddrFromStrError {}
        impl HasSendAndSync for ProcessStatus {}
        impl HasSendAndSync for ProcessesToUpdate<'_> {}
        impl HasSendAndSync for Signal {}
        impl HasSendAndSync for ThreadKind {}
        impl HasSendAndSync for UpdateKind {}
    }
}
