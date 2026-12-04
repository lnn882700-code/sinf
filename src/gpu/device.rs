// Take a look at the license at the top of the repository in the LICENSE file.

use std::cmp::Ordering;

use crate::{GpuInner, PCI};

/// Information about a single GPU.
///
/// Returned by [`Gpus`][crate::Gpus].
pub struct Gpu {
    pub(crate) inner: GpuInner,
}

impl PartialEq for Gpu {
    fn eq(&self, other: &Self) -> bool {
        self.pci() == other.pci()
    }
}

impl Eq for Gpu {}

impl PartialOrd for Gpu {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Gpu {
    fn cmp(&self, other: &Self) -> Ordering {
        self.pci().cmp(other.pci())
    }
}

impl Gpu {
    /// Returns the PCI address of this GPU. It is unique to the GPU and can be used as an
    /// identifier.
    ///
    /// Returns the invalid PCI address `ffffffff:ff:ff.255` for Apple M-series GPUs.
    pub fn pci(&self) -> &PCI {
        self.inner.pci()
    }

    /// Returns the GPU vendor name. Returns `None` when the information cannot be retrieved.
    pub fn vendor(&self) -> Option<&str> {
        self.inner.vendor()
    }

    /// Returns the GPU model. Returns `None` when the information cannot be retrieved.
    pub fn model(&self) -> Option<&str> {
        self.inner.model()
    }

    /// Returns the usage of this GPU as a percentage.
    ///
    /// On Linux, this information is generally difficult to obtain; only some GPUs, such as
    /// NVIDIA and AMD models, provide it.
    ///
    /// On macOS, the information is always available.
    ///
    /// On Windows, the first query returns `None` because the value is based on a time
    /// difference.
    pub fn usage(&self) -> Option<f32> {
        self.inner.usage()
    }

    /// Returns the total VRAM of this GPU in bytes.
    ///
    /// It excludes GPU memory shared with system RAM.
    ///
    /// On macOS, GPUs share memory with the system, so this always returns `None`.
    ///
    /// Returns `None` when the information cannot be retrieved.
    pub fn total_memory(&self) -> Option<u64> {
        self.inner.total_memory()
    }

    /// Returns the used VRAM of this GPU in bytes.
    ///
    /// It excludes GPU memory shared with system RAM.
    ///
    /// On macOS, GPUs share memory with the system, so this always returns `None`.
    ///
    /// Returns `None` when the information cannot be retrieved.
    pub fn used_memory(&self) -> Option<u64> {
        self.inner.used_memory()
    }
}
