// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{Error, MotherboardInner};

/// Provides motherboard information.
///
/// Not implemented on NetBSD.
///
/// All values are computed on every call.
pub struct Motherboard {
    pub(crate) inner: MotherboardInner,
}

impl Motherboard {
    /// Creates a `Motherboard` instance.
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            inner: MotherboardInner::new()?,
        })
    }

    /// Returns the motherboard name.
    ///
    /// This is the model identifier assigned by the motherboard manufacturer
    /// (e.g. "20BE0061MC").
    /// Unavailable on ARM-based macOS systems.
    pub fn name(&self) -> Option<String> {
        self.inner.name()
    }

    /// Returns the motherboard vendor name.
    ///
    /// This is the name of the motherboard manufacturer (e.g. "LENOVO").
    pub fn vendor_name(&self) -> Option<String> {
        self.inner.vendor_name()
    }

    /// Returns the motherboard version.
    ///
    /// This is the version or model number assigned by the motherboard
    /// manufacturer (e.g. "0B98401 Pro").
    /// Unavailable on ARM-based macOS systems.
    pub fn version(&self) -> Option<String> {
        self.inner.version()
    }

    /// Returns the motherboard serial number.
    ///
    /// This is the serial number assigned by the motherboard manufacturer
    /// (e.g. "W1KS427111E").
    pub fn serial_number(&self) -> Option<String> {
        self.inner.serial_number()
    }

    /// Returns the motherboard asset tag.
    ///
    /// This is the identifier assigned by the motherboard manufacturer to track
    /// the physical device for inventory purposes.
    ///
    /// Not supported on macOS/iOS.
    pub fn asset_tag(&self) -> Option<String> {
        self.inner.asset_tag()
    }
}
