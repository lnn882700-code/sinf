// Take a look at the license at the top of the repository in the LICENSE file.

use std::cmp::Ordering;

use crate::{Error, Gid, Uid, UserInner};

/// Information about a user.
///
/// Returned by [`Users`][crate::Users].
///
/// ```no_run
/// use sinf::Users;
///
/// if let Ok(users) = Users::new_with_refreshed_list() {
///     for user in &users {
///         println!("{:?}", user);
///     }
/// }
/// ```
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
    ///
    /// ```no_run
    /// use sinf::Users;
    ///
    /// if let Ok(users) = Users::new_with_refreshed_list() {
    ///     for user in &users {
    ///         println!("{:?}", *user.id());
    ///     }
    /// }
    /// ```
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
    ///
    /// ```no_run
    /// use sinf::Users;
    ///
    /// if let Ok(users) = Users::new_with_refreshed_list() {
    ///     for user in &users {
    ///         println!("{}", *user.group_id());
    ///     }
    /// }
    /// ```
    pub fn group_id(&self) -> Gid {
        self.inner.group_id()
    }

    /// Returns the user name.
    ///
    /// ```no_run
    /// use sinf::Users;
    ///
    /// if let Ok(users) = Users::new_with_refreshed_list() {
    ///     for user in &users {
    ///         println!("{}", user.name());
    ///     }
    /// }
    /// ```
    pub fn name(&self) -> &str {
        self.inner.name()
    }

    /// Returns the groups the user belongs to.
    ///
    /// The value is computed on each call.
    ///
    /// ```no_run
    /// use sinf::Users;
    ///
    /// if let Ok(users) = Users::new_with_refreshed_list() {
    ///     for user in &users {
    ///         println!("{} is in {:?}", user.name(), user.groups());
    ///     }
    /// }
    /// ```
    pub fn groups(&self) -> Vec<Group> {
        self.inner.groups()
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct GroupInner {
    pub(crate) id: Gid,
    pub(crate) name: String,
}

/// Information about a group.
///
/// Returned by [`User::groups`].
///
/// ```no_run
/// use sinf::Users;
///
/// if let Ok(users) = Users::new_with_refreshed_list() {
///     for user in &users {
///         println!(
///             "user: (ID: {:?}, group ID: {:?}, name: {:?})",
///             user.id(),
///             user.group_id(),
///             user.name(),
///         );
///         for group in user.groups() {
///             println!("group: (ID: {:?}, name: {:?})", group.id(), group.name());
///         }
///     }
/// }
/// ```
#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Group {
    pub(crate) inner: GroupInner,
}

impl Group {
    /// Returns the group ID.
    ///
    /// This information is not set on Windows.
    ///
    /// ```no_run
    /// use sinf::Users;
    ///
    /// if let Ok(users) = Users::new_with_refreshed_list() {
    ///     for user in &users {
    ///         for group in user.groups() {
    ///             println!("{:?}", group.id());
    ///         }
    ///     }
    /// }
    /// ```
    pub fn id(&self) -> &Gid {
        self.inner.id()
    }

    /// Returns the group name.
    ///
    /// ```no_run
    /// use sinf::Users;
    ///
    /// if let Ok(users) = Users::new_with_refreshed_list() {
    ///     for user in &users {
    ///         for group in user.groups() {
    ///             println!("{}", group.name());
    ///         }
    ///     }
    /// }
    /// ```
    pub fn name(&self) -> &str {
        self.inner.name()
    }
}

/// A collection of users.
///
/// ```no_run
/// use sinf::Users;
///
/// if let Ok(users) = Users::new_with_refreshed_list() {
///     for user in &users {
///         println!("{} is in {} groups", user.name(), user.groups().len());
///     }
/// }
/// ```
pub struct Users {
    users: Vec<User>,
}

impl std::ops::Deref for Users {
    type Target = [User];

    fn deref(&self) -> &Self::Target {
        &self.users
    }
}

impl std::ops::DerefMut for Users {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.users
    }
}

impl<'a> IntoIterator for &'a Users {
    type Item = &'a User;
    type IntoIter = std::slice::Iter<'a, User>;

    fn into_iter(self) -> Self::IntoIter {
        self.users.iter()
    }
}

impl<'a> IntoIterator for &'a mut Users {
    type Item = &'a mut User;
    type IntoIter = std::slice::IterMut<'a, User>;

    fn into_iter(self) -> Self::IntoIter {
        self.users.iter_mut()
    }
}

impl From<Users> for Vec<User> {
    fn from(users: Users) -> Self {
        users.users
    }
}

impl Users {
    /// Creates an empty [`Users`][crate::Users].
    ///
    /// To load the user list immediately, use [`Users::new_with_refreshed_list`].
    ///
    /// ```no_run
    /// use sinf::Users;
    ///
    /// if let Ok(mut users) = Users::new() {
    ///     users.refresh();
    ///     for user in &users {
    ///         println!("{user:?}");
    ///     }
    /// }
    /// ```
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            users: crate::sys::new_users()?,
        })
    }

    /// Creates a [`Users`][crate::Users] with the user list loaded.
    ///
    /// ```no_run
    /// use sinf::Users;
    ///
    /// if let Ok(users) = Users::new_with_refreshed_list() {
    ///     for user in &users {
    ///         println!("{user:?}");
    ///     }
    /// }
    /// ```
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        let mut users = Self::new()?;
        users.refresh();
        Ok(users)
    }

    /// Empties the user list, then recomputes it completely.
    ///
    /// ```no_run
    /// use sinf::Users;
    ///
    /// if let Ok(mut users) = Users::new() {
    ///     users.refresh();
    /// }
    /// ```
    pub fn refresh(&mut self) {
        crate::sys::get_users(&mut self.users);
    }

    /// Returns the [`User`] with the given `user_id`.
    ///
    /// **Important**: The user list must be filled before calling this method; otherwise it
    /// always returns `None` (through the `refresh_*` methods).
    ///
    /// Equivalent to:
    ///
    /// ```ignore
    /// # use sinf::Users;
    /// if let Ok(users) = Users::new_with_refreshed_list() {
    ///     users.find(|user| user.id() == user_id);
    /// }
    /// ```
    ///
    /// Complete example:
    ///
    #[cfg_attr(feature = "system", doc = "```no_run")]
    #[cfg_attr(not(feature = "system"), doc = "```ignore")]
    /// use sinf::{Pid, System, Users};
    ///
    /// if let Ok(mut s) = System::new_all()
    ///     && let Ok(users) = Users::new_with_refreshed_list()
    ///     && let Some(process) = s.process(Pid::from(1337))
    ///     && let Some(user_id) = process.user_id()
    /// {
    ///     println!("User for process 1337: {:?}", users.get_user_by_id(user_id));
    /// }
    /// ```
    pub fn get_user_by_id(&self, user_id: &Uid) -> Option<&User> {
        self.users.iter().find(|user| user.id() == user_id)
    }
}

/// A collection of groups.
///
/// ```no_run
/// use sinf::Groups;
///
/// if let Ok(groups) = Groups::new_with_refreshed_list() {
///     for group in &groups {
///         println!("{}", group.name());
///     }
/// }
/// ```
pub struct Groups {
    groups: Vec<Group>,
}

impl std::ops::Deref for Groups {
    type Target = [Group];

    fn deref(&self) -> &Self::Target {
        &self.groups
    }
}

impl std::ops::DerefMut for Groups {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.groups
    }
}

impl<'a> IntoIterator for &'a Groups {
    type Item = &'a Group;
    type IntoIter = std::slice::Iter<'a, Group>;

    fn into_iter(self) -> Self::IntoIter {
        self.groups.iter()
    }
}

impl<'a> IntoIterator for &'a mut Groups {
    type Item = &'a mut Group;
    type IntoIter = std::slice::IterMut<'a, Group>;

    fn into_iter(self) -> Self::IntoIter {
        self.groups.iter_mut()
    }
}

impl From<Groups> for Vec<Group> {
    fn from(groups: Groups) -> Self {
        groups.groups
    }
}

impl Groups {
    /// Creates an empty [`Groups`][crate::Groups].
    ///
    /// To load the group list immediately, use [`Groups::new_with_refreshed_list`].
    ///
    /// ```no_run
    /// use sinf::Groups;
    ///
    /// if let Ok(mut groups) = Groups::new() {
    ///     groups.refresh();
    ///     for group in &groups {
    ///         println!("{group:?}");
    ///     }
    /// }
    /// ```
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            groups: crate::sys::new_groups()?,
        })
    }

    /// Creates a [`Groups`][crate::Groups] with the group list loaded.
    ///
    /// ```no_run
    /// use sinf::Groups;
    ///
    /// if let Ok(groups) = Groups::new_with_refreshed_list() {
    ///     for group in &groups {
    ///         println!("{group:?}");
    ///     }
    /// }
    /// ```
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        let mut groups = Self::new()?;
        groups.refresh();
        Ok(groups)
    }

    /// Empties the group list, then recomputes it completely.
    ///
    /// ```no_run
    /// use sinf::Groups;
    ///
    /// if let Ok(mut groups) = Groups::new() {
    ///     groups.refresh();
    /// }
    /// ```
    pub fn refresh(&mut self) {
        crate::sys::get_groups(&mut self.groups);
    }
}

#[cfg(test)]
mod tests {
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
}
