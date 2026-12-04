// Take a look at the license at the top of the repository in the LICENSE file.

use std::ffi::OsStr;
use std::fmt;
use std::path::Path;

use crate::common::impl_get_set::impl_get_set;
use crate::{DiskUsage, Error};

/// Information about a single disk.
///
/// ```no_run
/// use sinf::Disks;
///
/// if let Ok(disks) = Disks::new_with_refreshed_list() {
///     for disk in &disks {
///         println!("{:?}: {:?}", disk.name(), disk.kind());
///     }
/// }
/// ```
pub struct Disk {
    pub(crate) inner: crate::DiskInner,
}

impl Disk {
    /// Returns the disk kind.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("[{:?}] {:?}", disk.name(), disk.kind());
    ///     }
    /// }
    /// ```
    pub fn kind(&self) -> DiskKind {
        self.inner.kind()
    }

    /// On Unix, returns the device ID.
    ///
    /// On Windows, returns the Volume Serial Number.
    ///
    /// Returns `None` when the device ID or Volume Serial Number cannot be read.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("[{:?}] {:?}", disk.name(), disk.id());
    ///     }
    /// }
    /// ```
    pub fn id(&self) -> Option<u64> {
        self.inner.id()
    }

    /// Returns the name of the disk.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("{:?}", disk.name());
    ///     }
    /// }
    /// ```
    pub fn name(&self) -> &OsStr {
        self.inner.name()
    }

    /// Returns the file system used on the disk, for example `EXT4` or `NTFS`.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("[{:?}] {:?}", disk.name(), disk.file_system());
    ///     }
    /// }
    /// ```
    pub fn file_system(&self) -> &OsStr {
        self.inner.file_system()
    }

    /// Returns the mount point of the disk, for example `/`.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("[{:?}] {:?}", disk.name(), disk.mount_point());
    ///     }
    /// }
    /// ```
    pub fn mount_point(&self) -> &Path {
        self.inner.mount_point()
    }

    /// Returns the total size of the disk in bytes.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("[{:?}] {}B", disk.name(), disk.total_space());
    ///     }
    /// }
    /// ```
    pub fn total_space(&self) -> u64 {
        self.inner.total_space()
    }

    /// Returns the available size of the disk in bytes.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("[{:?}] {}B", disk.name(), disk.available_space());
    ///     }
    /// }
    /// ```
    pub fn available_space(&self) -> u64 {
        self.inner.available_space()
    }

    /// Returns `true` if the disk is removable.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("[{:?}] {}", disk.name(), disk.is_removable());
    ///     }
    /// }
    /// ```
    pub fn is_removable(&self) -> bool {
        self.inner.is_removable()
    }

    /// Returns `true` if the disk is read-only.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("[{:?}] is read-only: {}", disk.name(), disk.is_read_only());
    ///     }
    /// }
    /// ```
    pub fn is_read_only(&self) -> bool {
        self.inner.is_read_only()
    }

    /// Updates all disk information.
    ///
    /// Equivalent to <code>[Disk::refresh_specifics]\([DiskRefreshKind::everything]\())</code>.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(mut disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &mut disks {
    ///         disk.refresh();
    ///     }
    /// }
    /// ```
    pub fn refresh(&mut self) -> bool {
        self.refresh_specifics(DiskRefreshKind::everything())
    }

    /// Updates the disk information selected by the given [`DiskRefreshKind`].
    ///
    /// ```no_run
    /// use sinf::{Disks, DiskRefreshKind};
    ///
    /// if let Ok(mut disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &mut disks {
    ///         disk.refresh_specifics(DiskRefreshKind::nothing());
    ///     }
    /// }
    /// ```
    pub fn refresh_specifics(&mut self, refreshes: DiskRefreshKind) -> bool {
        self.inner.refresh_specifics(refreshes)
    }

    /// Returns the number of bytes read from and written to the disk.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("[{:?}] disk usage: {:?}", disk.name(), disk.usage());
    ///     }
    /// }
    /// ```
    pub fn usage(&self) -> DiskUsage {
        self.inner.usage()
    }
}

/// A collection of disks.
///
/// ```no_run
/// use sinf::Disks;
///
/// if let Ok(disks) = Disks::new_with_refreshed_list() {
///     for disk in &disks {
///         println!("{disk:?}");
///     }
/// }
/// ```
///
/// tmpfs mounts are excluded by default on Linux. Enable the `linux-tmpfs` feature to
/// include tmpfs mount points.
///
/// Network devices are excluded by default. Enable the [`DiskRefreshKind::with_network`]
/// refresh option to include mount points using the CIFS and NFS protocols. However, sinf
/// may hang under certain circumstances on Linux. For example, a CIFS or NFS share mounted
/// with the _hard_ option may hang when the connection fails, such as when the share server
/// stops.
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
    /// Creates an empty [`Disks`][crate::Disks].
    ///
    /// To load the disk list immediately, use [`Disks::new_with_refreshed_list`].
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(mut disks) = Disks::new() {
    ///     disks.refresh(false);
    ///     for disk in &disks {
    ///         println!("{disk:?}");
    ///     }
    /// }
    /// ```
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            inner: crate::DisksInner::new()?,
        })
    }

    /// Creates a [`Disks`][crate::Disks] with the disk list loaded.
    ///
    /// Equivalent to <code>[Disks::new_with_refreshed_list_specifics]\([DiskRefreshKind::everything]\().without_network\())</code>.
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(mut disks) = Disks::new_with_refreshed_list() {
    ///     for disk in &disks {
    ///         println!("{disk:?}");
    ///     }
    /// }
    /// ```
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        Self::new_with_refreshed_list_specifics(DiskRefreshKind::default())
    }

    /// Creates a [`Disks`][crate::Disks] with the disk list loaded and refreshed according to
    /// the given [`DiskRefreshKind`].
    ///
    /// ```no_run
    /// use sinf::{Disks, DiskRefreshKind};
    ///
    /// if let Ok(mut disks) = Disks::new_with_refreshed_list_specifics(DiskRefreshKind::nothing()) {
    ///     for disk in &disks {
    ///         println!("{disk:?}");
    ///     }
    /// }
    /// ```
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
    ///
    /// ```no_run
    /// use sinf::Disks;
    ///
    /// if let Ok(mut disks) = Disks::new_with_refreshed_list() {
    ///     // We wait some time...?
    ///     disks.refresh(true);
    /// }
    /// ```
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

/// The supported kinds of disks.
///
/// Returned by [`Disk::kind`](`crate::Disk::kind`).
///
/// ```no_run
/// use sinf::Disks;
///
/// if let Ok(disks) = Disks::new_with_refreshed_list() {
///     for disk in &disks {
///         println!("{:?}: {:?}", disk.name(), disk.kind());
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub enum DiskKind {
    /// An HDD.
    HDD,
    /// An SSD.
    SSD,
    /// An external disk, such as USB or SD.
    External,
    /// A network disk.
    Network,
    /// A virtual disk image, such as an ISO or an Apple Disk Image (.dmg).
    DiskImage,
    /// An unknown disk type.
    Unknown(isize),
}

impl fmt::Display for DiskKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match *self {
            DiskKind::HDD => "HDD",
            DiskKind::SSD => "SSD",
            DiskKind::External => "External",
            DiskKind::Network => "Network",
            DiskKind::DiskImage => "Disk Image",
            _ => "Unknown",
        })
    }
}

/// Selects which [`Disk`] fields to refresh.
///
/// * `kind` refreshes the [`Disk::kind`] information.
/// * `storage` refreshes [`Disk::available_space`] and [`Disk::total_space`].
/// * `io_usage` refreshes the [`Disk::usage`] information.
/// * `network` refreshes remote storage information. It is `false` by default.
///
/// `sinf` may hang under certain circumstances on Linux when `network` is `true`.
/// See [`Disks`][crate::Disks] for details.
///
/// ```no_run
/// use sinf::{Disks, DiskRefreshKind};
///
/// if let Ok(disks) = Disks::new_with_refreshed_list_specifics(DiskRefreshKind::everything()) {
///     for disk in &disks {
///         assert!(disk.total_space() != 0);
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct DiskRefreshKind {
    kind: bool,
    storage: bool,
    io_usage: bool,
    network: bool,
}

impl Default for DiskRefreshKind {
    /// Creates a `DiskRefreshKind` with these defaults:
    ///
    /// - `kind`: `true`
    /// - `storage`: `true`
    /// - `io_usage`: `true`
    /// - `network`: `false`
    ///
    /// ```no_run
    /// use sinf::DiskRefreshKind;
    ///
    /// let r = DiskRefreshKind::default();
    ///
    /// assert_eq!(r.kind(), true);
    /// assert_eq!(r.storage(), true);
    /// assert_eq!(r.io_usage(), true);
    /// assert_eq!(r.network(), false);
    /// ```
    fn default() -> Self {
        Self {
            kind: true,
            storage: true,
            io_usage: true,
            network: false,
        }
    }
}

impl DiskRefreshKind {
    /// Creates a `DiskRefreshKind` with every option disabled.
    ///
    /// ```
    /// use sinf::DiskRefreshKind;
    ///
    /// let r = DiskRefreshKind::nothing();
    ///
    /// assert_eq!(r.kind(), false);
    /// assert_eq!(r.storage(), false);
    /// assert_eq!(r.io_usage(), false);
    /// assert_eq!(r.network(), false);
    /// ```
    pub fn nothing() -> Self {
        Self {
            kind: false,
            storage: false,
            io_usage: false,
            network: false,
        }
    }

    /// Creates a `DiskRefreshKind` with every option enabled.
    ///
    /// ```
    /// use sinf::DiskRefreshKind;
    ///
    /// let r = DiskRefreshKind::everything();
    ///
    /// assert_eq!(r.kind(), true);
    /// assert_eq!(r.storage(), true);
    /// assert_eq!(r.io_usage(), true);
    /// assert_eq!(r.network(), true);
    /// ```
    pub fn everything() -> Self {
        Self {
            kind: true,
            storage: true,
            io_usage: true,
            network: true,
        }
    }

    impl_get_set!(DiskRefreshKind, kind, with_kind, without_kind);
    impl_get_set!(DiskRefreshKind, storage, with_storage, without_storage);
    impl_get_set!(DiskRefreshKind, io_usage, with_io_usage, without_io_usage);
    impl_get_set!(DiskRefreshKind, network, with_network, without_network);
}

#[cfg(test)]
mod tests {
    /// Verifies that a new `Disks` can be created.
    ///
    /// ```
    /// let x = sinf::Disks::new();
    /// ```
    ///
    /// Verifies that `Disks` does not implement `Clone`.
    ///
    /// ```compile_fail
    /// let x = sinf::Disks::new();
    /// x.clone();
    /// ```
    #[test]
    fn check_if_disks_is_send() {
        fn is_send<T: Send>(_: &T) {}

        let disks = crate::Disks::new();
        is_send(&disks);
    }

    #[test]
    fn check_disk_refresh_kind() {
        let r = crate::DiskRefreshKind::default();

        assert!(r.kind());
        assert!(r.storage());
        assert!(r.io_usage());
        assert!(!r.network());

        let r = crate::DiskRefreshKind::nothing();

        assert!(!r.kind());
        assert!(!r.storage());
        assert!(!r.io_usage());
        assert!(!r.network());

        let r = crate::DiskRefreshKind::everything();

        assert!(r.kind());
        assert!(r.storage());
        assert!(r.io_usage());
        assert!(r.network());
    }
}
