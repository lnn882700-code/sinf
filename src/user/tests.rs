// Take a look at the license at the top of the repository in the LICENSE file.

use crate::*;

#[test]
fn check_list() {
    let mut users = check_unsupported!(Users::new());
    assert!(users.is_empty());
    users.refresh();
    assert!(users.len() >= MIN_USERS);
}

// Ensures that `Uid`, `Gid` and `Pid` implement the `TryFrom<usize>` and `FromStr` traits.
#[allow(clippy::unnecessary_fallible_conversions)]
#[test]
fn check_uid_gid_from_impls() {
    use std::convert::TryFrom;
    use std::str::FromStr;

    #[cfg(not(windows))]
    {
        assert!(crate::Uid::try_from(0usize).is_ok());
        assert!(crate::Uid::from_str("0").is_ok());
    }
    #[cfg(windows)]
    {
        assert!(crate::Uid::from_str("S-1-5-18").is_ok()); // SECURITY_LOCAL_SYSTEM_RID
        assert!(crate::Uid::from_str("0").is_err());
    }

    assert!(crate::Gid::try_from(0usize).is_ok());
    assert!(crate::Gid::from_str("0").is_ok());
}

#[test]
fn check_groups() {
    let groups = check_unsupported!(Groups::new_with_refreshed_list());
    assert!(!groups.is_empty());
}
