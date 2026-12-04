// Take a look at the license at the top of the repository in the LICENSE file.

use crate::Gid;

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct GroupInner {
    pub(crate) id: Gid,
    pub(crate) name: String,
}

/// Information about a group.
///
/// Returned by [`User::groups`][crate::user::User::groups].
#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Group {
    pub(crate) inner: GroupInner,
}

impl Group {
    /// Returns the group ID.
    ///
    /// This information is not set on Windows.
    pub fn id(&self) -> &Gid {
        self.inner.id()
    }

    /// Returns the group name.
    pub fn name(&self) -> &str {
        self.inner.name()
    }
}
