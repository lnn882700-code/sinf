// Take a look at the license at the top of the repository in the LICENSE file.

use crate::ComponentInner;

/// Temperature information for a component.
pub struct Component {
    pub(crate) inner: ComponentInner,
}

impl Component {
    /// Returns the component temperature in degrees Celsius.
    ///
    /// ## Linux
    ///
    /// Returns `f32::NAN` when the value cannot be read.
    pub fn temperature(&self) -> Option<f32> {
        self.inner.temperature()
    }

    /// Returns the maximum component temperature in degrees Celsius.
    ///
    /// If `temperature` exceeds the current `max`, the `max` value is updated on refresh.
    ///
    /// ## Linux
    ///
    /// May be computed by `sinf` from the kernel.
    /// Returns `f32::NAN` when the value cannot be read.
    pub fn max(&self) -> Option<f32> {
        self.inner.max()
    }

    /// Returns the highest temperature before the component halts, in degrees Celsius.
    ///
    /// ## Linux
    ///
    /// The critical threshold defined by the chip or the kernel.
    pub fn critical(&self) -> Option<f32> {
        self.inner.critical()
    }

    /// Returns the component label.
    ///
    /// ## Linux
    ///
    /// On Linux, the label is built from the available `hwmon` values. See
    /// [`Components`][crate::component::Components] for the exact format.
    pub fn label(&self) -> &str {
        self.inner.label()
    }

    /// Returns the platform-specific component identifier.
    ///
    /// It is reasonably unique, but it comes from the kernel and may change when
    /// the hardware changes or after a reboot. See [`Components`][crate::component::Components] for the
    /// per-platform format.
    pub fn id(&self) -> Option<&str> {
        self.inner.id()
    }

    /// Refreshes the component.
    pub fn refresh(&mut self) {
        self.inner.refresh()
    }
}
