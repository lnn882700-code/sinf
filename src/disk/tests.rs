// Take a look at the license at the top of the repository in the LICENSE file.

/// Verifies that a new `Disks` can be created.
///
/// Verifies that `Disks` does not implement `Clone`.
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
