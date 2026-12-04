// Take a look at the license at the top of the repository in the LICENSE file.

use std::collections::HashMap;
use std::ffi::OsString;

use crate::{Error, NetworkData, NetworksInner};

/// Provides access to network interface information.
#[doc = include_str!("../../docs/snippets/network.md")]
pub struct Networks {
    pub(crate) inner: NetworksInner,
}

impl<'a> IntoIterator for &'a Networks {
    type Item = (&'a OsString, &'a NetworkData);
    type IntoIter = std::collections::hash_map::Iter<'a, OsString, NetworkData>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Networks {
    /// Creates an empty [`Networks`][crate::Networks].
    ///
    /// To load the interface list immediately, use [`Networks::new_with_refreshed_list`].
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            inner: NetworksInner::new()?,
        })
    }

    /// Creates a [`Networks`][crate::Networks] with the interface list loaded.
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        let mut networks = Self::new()?;
        networks.refresh(false);
        Ok(networks)
    }

    /// Refreshes network interface data.
    pub fn refresh(&mut self, remove_not_listed_interfaces: bool) {
        // Most supported systems first list all interfaces, then `retain` only the refreshed
        // ones, then read each interface. Cleanup therefore cannot happen here.
        self.inner.refresh(remove_not_listed_interfaces);
    }
}

impl std::ops::Deref for Networks {
    type Target = HashMap<OsString, NetworkData>;

    fn deref(&self) -> &Self::Target {
        self.inner.list()
    }
}
