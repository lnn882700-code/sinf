// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{GpuInner, GpusInner};

use std::cmp::Ordering;
use std::fmt;

/// Information about a GPU.
///
/// Returned by [`Gpus`][crate::Gpus].
///
/// Currently supported on Linux, Windows and macOS.
///
/// ```no_run
/// use sinf::Gpus;
///
/// if let Ok(gpus) = Gpus::new_with_refreshed_list() {
///     for gpu in &gpus {
///         println!("{gpu:?}");
///     }
/// }
/// ```
pub struct Gpus {
    pub(crate) inner: GpusInner,
}

impl Gpus {
    /// Creates an empty [`Gpus`][crate::Gpus].
    ///
    /// To load the GPU list immediately, use [`Gpus::new_with_refreshed_list`].
    ///
    /// ```no_run
    /// use sinf::Gpus;
    ///
    /// if let Ok(mut gpus) = Gpus::new() {
    ///     gpus.refresh(true);
    ///     for gpu in &gpus {
    ///         println!("{gpu:?}");
    ///     }
    /// }
    /// ```
    pub fn new() -> Result<Self, crate::Error> {
        Ok(Self {
            inner: GpusInner::new()?,
        })
    }

    /// Creates a [`Gpus`][crate::Gpus] with the GPU list loaded.
    ///
    /// ```no_run
    /// use sinf::Gpus;
    ///
    /// if let Ok(gpus) = Gpus::new_with_refreshed_list() {
    ///     for gpu in &gpus {
    ///         println!("{gpu:?}");
    ///     }
    /// }
    /// ```
    pub fn new_with_refreshed_list() -> Result<Self, crate::Error> {
        let mut gpus = Self::new()?;
        gpus.refresh(false);
        Ok(gpus)
    }

    /// Refreshes the GPU list.
    ///
    /// ```no_run
    /// use sinf::Gpus;
    ///
    /// if let Ok(mut gpus) = Gpus::new_with_refreshed_list() {
    ///     // Wait some time...? Then refresh the data of each GPU.
    ///     gpus.refresh(true);
    /// }
    /// ```
    pub fn refresh(&mut self, remove_not_listed_gpus: bool) {
        self.inner.refresh();
        if remove_not_listed_gpus {
            self.inner.gpus.retain_mut(|c| {
                if !c.inner.updated {
                    return false;
                }
                c.inner.updated = false;
                true
            });
        } else {
            for gpu in &mut self.inner.gpus {
                gpu.inner.updated = false;
            }
        }
    }
}

impl std::ops::Deref for Gpus {
    type Target = [Gpu];

    fn deref(&self) -> &Self::Target {
        &self.inner.gpus
    }
}

impl<'a> IntoIterator for &'a Gpus {
    type Item = &'a Gpu;
    type IntoIter = std::slice::Iter<'a, Gpu>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.gpus.iter()
    }
}

impl From<Gpus> for Vec<Gpu> {
    fn from(mut gpus: Gpus) -> Self {
        // Required because `Gpus` implements `Drop` on Windows.
        std::mem::take(&mut gpus.inner.gpus)
    }
}

/// PCI (Peripheral Component Interconnect) is an architecture used to identify and manage
/// hardware devices.
///
/// Returned by [`Gpu::pci`][crate::Gpu::pci].
///
/// For a detailed explanation of PCI, see:
/// <https://en.wikipedia.org/wiki/Peripheral_Component_Interconnect>.
#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct PCI {
    /// The PCI domain, also called a segment.
    pub domain: u32,
    /// The PCI bus.
    pub bus: u32,
    /// The PCI device.
    pub device: u32,
    /// The PCI function.
    pub function: u32,
}

impl fmt::Display for PCI {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Self {
            domain,
            bus,
            device,
            function,
        } = self;
        write!(f, "{domain:04x}:{bus:02x}:{device:02x}.{function}")
    }
}

impl core::str::FromStr for PCI {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn get_next_u32<'a>(
            iter: &mut impl Iterator<Item = &'a str>,
            missing_msg: &'static str,
            invalid_msg: &'static str,
        ) -> Result<u32, &'static str> {
            let Some(value) = iter.next() else {
                return Err(missing_msg);
            };
            u32::from_str_radix(value, 16).map_err(|_| invalid_msg)
        }

        let mut iter = s.split(':');
        let domain = get_next_u32(&mut iter, "missing domain", "invalid domain")?;
        let bus = get_next_u32(&mut iter, "missing bus", "invalid bus")?;
        let Some(last) = iter.next() else {
            return Err("missing device");
        };
        if iter.next().is_some() {
            return Err("unexpected `:` after bus");
        };
        let mut iter = last.split('.');
        let device = get_next_u32(&mut iter, "missing device", "invalid device")?;
        let function = get_next_u32(&mut iter, "missing function", "invalid function")?;
        if iter.next().is_some() {
            return Err("unexpected `:` after function");
        };

        // Skip range checks for the fake address used by M-series GPUs.
        if s != "ffffffff:ff:ff.255" {
            if bus > 0xff {
                return Err("invalid bus");
            }
            if device > 0x1f {
                return Err("invalid device");
            }
            if function > 0x07 {
                return Err("invalid function");
            }
        }

        Ok(Self {
            domain,
            bus,
            device,
            function,
        })
    }
}

/// Information about a single GPU.
///
/// Returned by [`Gpus`][crate::Gpus].
///
/// ```no_run
/// use sinf::Gpus;
///
/// if let Ok(gpus) = Gpus::new_with_refreshed_list() {
///     for gpu in &gpus {
///         println!("{gpu:?}");
///     }
/// }
/// ```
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
