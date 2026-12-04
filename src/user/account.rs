// Take a look at the license at the top of the repository in the LICENSE file.

use std::cmp::Ordering;

use crate::{Gid, Uid, UserInner};

use super::Group;

/// Information about a user.
///
/// Returned by [`Users`][crate::user::Users].
pub struct User {
    pub(crate) inner: UserInner,
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
            && self.group_id() == other.group_id()
            && self.name() == other.name()
    }
}

impl Eq for User {}

impl PartialOrd for User {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for User {
    fn cmp(&self, other: &Self) -> Ordering {
        self.name().cmp(other.name())
    }
}

impl User {
    /// Returns the user ID.
    pub fn id(&self) -> &Uid {
        self.inner.id()
    }

    /// Returns the group ID of the user.
    ///
    /// This information is not set on Windows. Windows does not assign a `username`-specific
    /// group to a user. It does define unique
    /// [Security Identifiers](https://docs.microsoft.com/en-us/windows/win32/secauthz/security-identifiers)
    /// made up of various [Components](https://docs.microsoft.com/en-us/windows/win32/secauthz/sid-components).
    /// A piece of the SID may be a candidate for this field, but it does not map well to a
    /// single group ID.
    pub fn group_id(&self) -> Gid {
        self.inner.group_id()
    }

    /// Returns the user name.
    pub fn name(&self) -> &str {
        self.inner.name()
    }

    /// Returns the groups the user belongs to.
    ///
    /// The value is computed on each call.
    pub fn groups(&self) -> Vec<Group> {
        self.inner.groups()
    }
}
