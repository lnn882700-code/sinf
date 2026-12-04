// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{ComponentInner, ComponentsInner, Error};

/// A collection of components.
///
/// Not implemented on NetBSD.
///
/// ```no_run
/// use sinf::Components;
///
/// if let Ok(components) = Components::new_with_refreshed_list() {
///     for component in &components {
///         println!("{component:?}");
///     }
/// }
/// ```
pub struct Components {
    pub(crate) inner: ComponentsInner,
}

impl std::ops::Deref for Components {
    type Target = [Component];

    fn deref(&self) -> &Self::Target {
        self.inner.list()
    }
}

impl std::ops::DerefMut for Components {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.inner.list_mut()
    }
}

impl<'a> IntoIterator for &'a Components {
    type Item = &'a Component;
    type IntoIter = std::slice::Iter<'a, Component>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.list().iter()
    }
}

impl<'a> IntoIterator for &'a mut Components {
    type Item = &'a mut Component;
    type IntoIter = std::slice::IterMut<'a, Component>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.list_mut().iter_mut()
    }
}

impl Components {
    /// Creates an empty [`Components`][crate::Components].
    ///
    /// To load the component list immediately, use
    /// [`Components::new_with_refreshed_list`].
    ///
    /// ```no_run
    /// use sinf::Components;
    ///
    /// if let Ok(mut components) = Components::new() {
    ///     components.refresh(false);
    ///     for component in &components {
    ///         println!("{component:?}");
    ///     }
    /// }
    /// ```
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            inner: ComponentsInner::new()?,
        })
    }

    /// Creates a [`Components`][crate::Components] with the component list loaded.
    ///
    /// ```no_run
    /// use sinf::Components;
    ///
    /// if let Ok(mut components) = Components::new_with_refreshed_list() {
    ///     for component in &components {
    ///         println!("{component:?}");
    ///     }
    /// }
    /// ```
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        let mut components = Self::new()?;
        components.refresh(true);
        Ok(components)
    }

    /// Refreshes the component list.
    ///
    /// ```no_run
    /// use sinf::Components;
    ///
    /// if let Ok(mut components) = Components::new_with_refreshed_list() {
    ///     // We wait some time...?
    ///     components.refresh(false);
    /// }
    /// ```
    pub fn refresh(&mut self, remove_not_listed_components: bool) {
        self.inner.refresh();
        if remove_not_listed_components {
            // Remove components that are no longer present.
            self.inner.components.retain_mut(|c| {
                if !c.inner.updated {
                    return false;
                }
                c.inner.updated = false;
                true
            });
        } else {
            for c in self.inner.components.iter_mut() {
                c.inner.updated = false;
            }
        }
    }
}

/// Temperature information for a component.
///
/// ```no_run
/// use sinf::Components;
///
/// if let Ok(components) = Components::new_with_refreshed_list() {
///     for component in &components {
///         if let Some(temperature) = component.temperature() {
///             println!("{} {temperature}°C", component.label());
///         } else {
///             println!("{} (unknown temperature)", component.label());
///         }
///     }
/// }
/// ```
pub struct Component {
    pub(crate) inner: ComponentInner,
}

impl Component {
    /// Returns the component temperature in degrees Celsius.
    ///
    /// ## Linux
    ///
    /// Returns `f32::NAN` when the value cannot be read.
    ///
    /// ```no_run
    /// use sinf::Components;
    ///
    /// if let Ok(components) = Components::new_with_refreshed_list() {
    ///     for component in &components {
    ///         if let Some(temperature) = component.temperature() {
    ///             println!("{temperature}°C");
    ///         }
    ///     }
    /// }
    /// ```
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
    ///
    /// ```no_run
    /// use sinf::Components;
    ///
    /// if let Ok(components) = Components::new_with_refreshed_list() {
    ///     for component in &components {
    ///         if let Some(max) = component.max() {
    ///             println!("{max}°C");
    ///         }
    ///     }
    /// }
    /// ```
    pub fn max(&self) -> Option<f32> {
        self.inner.max()
    }

    /// Returns the highest temperature before the component halts, in degrees Celsius.
    ///
    /// ## Linux
    ///
    /// The critical threshold defined by the chip or the kernel.
    ///
    /// ```no_run
    /// use sinf::Components;
    ///
    /// if let Ok(components) = Components::new_with_refreshed_list() {
    ///     for component in &components {
    ///         if let Some(critical) = component.critical() {
    ///             println!("{critical}°C");
    ///         }
    ///     }
    /// }
    /// ```
    pub fn critical(&self) -> Option<f32> {
        self.inner.critical()
    }

    /// Returns the component label.
    ///
    /// ## Linux
    ///
    /// Component information comes from `hwmon`, and labels are generated as follows.
    /// The format may change; it is inspired by the formatting used by `sensors`.
    ///
    /// | name | label | device_model | id_sensor | Label computed by `sinf` |
    /// |---------|--------|------------|----------|----------------------|
    /// | yes    | yes    | yes  | yes | `"{name} {label} {device_model}"` |
    /// | yes    | yes    | no  | yes | `"{name} {label}"` |
    /// | yes    | no    | yes  | yes | `"{name} {device_model}"` |
    /// | yes    | no    | no  | yes | `"{name} temp{id}"` |
    ///
    /// ```no_run
    /// use sinf::Components;
    ///
    /// if let Ok(components) = Components::new_with_refreshed_list() {
    ///     for component in &components {
    ///         println!("{}", component.label());
    ///     }
    /// }
    /// ```
    pub fn label(&self) -> &str {
        self.inner.label()
    }

    /// Returns the component identifier.
    ///
    /// The identifier is reasonably unique but comes from the kernel.
    /// It may change when the hardware changes or after a reboot.
    ///
    /// | OS | ID computed by `sinf` | Example |
    /// |----|--------------------------|----------|
    /// | Linux/hwmon | The hwmon file concatenated with the temperature index. | ` hwmon0_1` if the temperature data comes from the `hwmon0/temp1_input` file. |
    /// | Linux/thermal | The thermal file name | `thermal_zone0` |
    /// | FreeBSD | `cpu_` concatenated with the core index. | `cpu_1` for the first core. |
    /// | macOS/arm | The serial ID reported by the HID driver. | |
    /// | macOS/x86 | The technical ID sent to the OS (see below) | `TXCX` |
    /// | Windows | `Computer`, the same as the label | `Computer` |
    /// | appstore | Components are not available | None |
    /// | unknown | Components are not available | None |
    ///
    /// On macOS x86, the following identifiers are possible:
    /// - `TXCX` or `TXCx` for a PECI CPU, depending on whether it runs on an iMac or a MacBook
    /// - `TC0P` for CPU Proximity
    /// - `TG0P` for GPU
    /// - `TB0T` for Battery
    ///
    /// ```no_run
    /// use sinf::Components;
    ///
    /// if let Ok(components) = Components::new_with_refreshed_list() {
    ///     for component in &components {
    ///         if let Some(id) = component.id() {
    ///             println!("{id}");
    ///         }
    ///     }
    /// }
    /// ```
    pub fn id(&self) -> Option<&str> {
        self.inner.id()
    }

    /// Refreshes the component.
    ///
    /// ```no_run
    /// use sinf::Components;
    ///
    /// if let Ok(mut components) = Components::new_with_refreshed_list() {
    ///     for component in components.iter_mut() {
    ///         component.refresh();
    ///     }
    /// }
    /// ```
    pub fn refresh(&mut self) {
        self.inner.refresh()
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_components_mac_m1() {
        if let Ok(mut components) = Components::new() {
            components.refresh(false);
            components.refresh(false);
        }
    }
}
