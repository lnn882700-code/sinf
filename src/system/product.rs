// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{Error, ProductInner};

/// Provides product information.
///
/// Not implemented on NetBSD.
///
/// All values are computed on every call.
pub struct Product;

impl Product {
    /// Returns the product name.
    ///
    /// This is the product name assigned by the hardware manufacturer
    /// (e.g. "20AN").
    pub fn name() -> Result<String, Error> {
        ProductInner::name()
    }

    /// Returns the product family identifier.
    ///
    /// This is the product family assigned by the hardware manufacturer
    /// (e.g. "T440p").
    pub fn family() -> Result<String, Error> {
        ProductInner::family()
    }

    /// Returns the product serial number.
    ///
    /// This is the serial identifier assigned by the hardware manufacturer
    /// (e.g. "W1KS427111E").
    pub fn serial_number() -> Result<String, Error> {
        ProductInner::serial_number()
    }

    /// Returns the product Stock Keeping Unit (SKU).
    ///
    /// This is the Stock Keeping Unit assigned by the hardware manufacturer
    /// (e.g. "LENOVO_MT_20AN"). It identifies a specific model or
    /// configuration.
    ///
    /// Not supported on macOS/iOS.
    #[doc(alias = "sku")]
    pub fn stock_keeping_unit() -> Result<String, Error> {
        ProductInner::stock_keeping_unit()
    }

    /// Returns the product UUID.
    ///
    /// This is the unique identifier assigned by the hardware manufacturer
    /// (e.g. "407488fe-960a-43b5-a265-8fd0e9200b8f"). It identifies the
    /// physical system.
    pub fn uuid() -> Result<String, Error> {
        ProductInner::uuid()
    }

    /// Returns the product version.
    ///
    /// This is the version assigned by the hardware manufacturer
    /// (e.g. "Lenovo ThinkPad T440p"). It identifies the specific version or
    /// revision of the product.
    pub fn version() -> Result<String, Error> {
        ProductInner::version()
    }

    /// Returns the product vendor name.
    ///
    /// This is the vendor name assigned by the hardware manufacturer
    /// (e.g. "LENOVO").
    pub fn vendor_name() -> Result<String, Error> {
        ProductInner::vendor_name()
    }
}
