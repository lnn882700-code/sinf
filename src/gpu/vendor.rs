// Take a look at the license at the top of the repository in the LICENSE file.

#[cfg(all(
    not(feature = "unknown-ci"),
    any(
        windows,
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
    ),
))]
pub(crate) fn gpu_vendor_name(vendor_id: u32) -> Option<&'static str> {
    include!("pci_ids.rs")
}
