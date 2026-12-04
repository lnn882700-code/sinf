// Take a look at the license at the top of the repository in the LICENSE file.

//! Convenience re-exports for the most commonly used types.
//!
//! ```rust,ignore
//! use sinf::prelude::*;
//! ```

#[cfg(any(feature = "system", feature = "disk"))]
pub use crate::common::DiskUsage;
#[cfg(any(feature = "user", feature = "system"))]
pub use crate::common::{Gid, Uid};
#[cfg(feature = "component")]
pub use crate::component::{Component, Components};
#[cfg(feature = "disk")]
pub use crate::disk::{Disk, DiskKind, DiskRefreshKind, Disks};
#[cfg(feature = "gpu")]
pub use crate::gpu::{Gpu, Gpus, PCI};
#[cfg(feature = "network")]
pub use crate::network::{
    InterfaceOperationalState, IpNetwork, IpNetworkFromStrError, MacAddr, MacAddrFromStrError,
    NetworkData, Networks,
};
#[cfg(feature = "system")]
pub use crate::system::{
    CGroupLimits, Cpu, CpuRefreshKind, KillError, LoadAvg, MemoryRefreshKind, Motherboard, Pid,
    Process, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, Product, RefreshKind, Signal,
    System, ThreadKind, UpdateKind, get_current_pid,
};
#[cfg(feature = "user")]
pub use crate::user::{Group, Groups, User, Users};

pub use crate::support::errors::Error;
