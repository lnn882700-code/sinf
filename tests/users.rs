// Take a look at the license at the top of the repository in the LICENSE file.

#![cfg(feature = "user")]

use sinf::{Error, user::Groups, user::Users};

// This test verifies that users are not loaded by default.
//
// Calling users.groups() multiple times does not return the same output:
// https://github.com/rscluster/sinf/issues/1233
//
// Example:
// ---- test_users 1 stdout ----
// user: Administrator group:[Group { inner: GroupInner { id: Gid(0), name: "Administrators" } }]
// ---- test_users 2 stdout ----
// user: Administrator group:[]
#[test]
fn test_users() {
    let mut users = match Users::new() {
        Ok(u) => u,
        Err(error) => {
            if !matches!(error, crate::Error::Unsupported) {
                panic!("Expected `Error::Unsupported`, found {error:?}");
            }
            return;
        }
    };
    assert_eq!(users.iter().count(), 0);
    users.refresh();
    assert!(users.iter().count() > 0);
    let count = users.first().unwrap().groups().iter().len();
    for _ in 1..10 {
        assert!(users.first().unwrap().groups().iter().len() == count)
    }
}

// This test verifies that groups are listed, in particular on Windows.
#[test]
fn test_groups() {
    let mut groups = match Groups::new() {
        Ok(g) => g,
        Err(error) => {
            if !matches!(error, crate::Error::Unsupported) {
                panic!("Expected `Error::Unsupported`, found {error:?}");
            }
            return;
        }
    };
    groups.refresh();
    assert!(groups.len() > 1);
}
