// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{Disk, DiskRefreshKind, Error};

/// A collection of disks.
///
/// tmpfs mounts are excluded by default on Linux. Enable the `linux-tmpfs` feature to
/// include tmpfs mount points.
///
/// Network devices are excluded by default. Enable the [`DiskRefreshKind::with_network`]
/// refresh option to include mount points using the CIFS and NFS protocols. However, sinf
/// may hang under certain circumstances on Linux. For example, a CIFS or NFS share mounted
/// with the _hard_ option may hang when the connection fails, such as when the share server
/// stops.
#[doc = include_str!("../../docs/snippets/disk.md")]
pub struct Disks {
    inner: crate::DisksInner,
}

impl<'a> IntoIterator for &'a Disks {
    type Item = &'a Disk;
    type IntoIter = std::slice::Iter<'a, Disk>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.list().iter()
    }
}

impl<'a> IntoIterator for &'a mut Disks {
    type Item = &'a mut Disk;
    type IntoIter = std::slice::IterMut<'a, Disk>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.list_mut().iter_mut()
    }
}

impl Disks {
    /// Creates an empty [`Disks`].
    ///
    /// To load the disk list immediately, use [`Disks::new_with_refreshed_list`].
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            inner: crate::DisksInner::new()?,
        })
    }

    /// Creates a [`Disks`] with the disk list loaded.
    ///
    /// Equivalent to <code>[Disks::new_with_refreshed_list_specifics]\([DiskRefreshKind::everything]\().without_network\())</code>.
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        Self::new_with_refreshed_list_specifics(DiskRefreshKind::default())
    }

    /// Creates a [`Disks`] with the disk list loaded and refreshed according to
    /// the given [`DiskRefreshKind`].
    pub fn new_with_refreshed_list_specifics(refreshes: DiskRefreshKind) -> Result<Self, Error> {
        let mut disks = Self::new()?;
        disks.refresh_specifics(false, refreshes);
        Ok(disks)
    }

    /// Refreshes the information of the listed disks.
    ///
    /// Equivalent to <code>[Disks::refresh_specifics]\([DiskRefreshKind::everything]\())</code>.
    pub fn refresh(&mut self, remove_not_listed_disks: bool) {
        self.inner
            .refresh_specifics(remove_not_listed_disks, DiskRefreshKind::everything());
    }

    /// Refreshes disk information according to the given [`DiskRefreshKind`].
    pub fn refresh_specifics(&mut self, remove_not_listed_disks: bool, refreshes: DiskRefreshKind) {
        self.inner
            .refresh_specifics(remove_not_listed_disks, refreshes);
    }
}

impl std::ops::Deref for Disks {
    type Target = [Disk];

    fn deref(&self) -> &Self::Target {
        self.inner.list()
    }
}

impl std::ops::DerefMut for Disks {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.inner.list_mut()
    }
}

impl From<Disks> for Vec<Disk> {
    fn from(disks: Disks) -> Self {
        disks.inner.into_vec()
    }
}
