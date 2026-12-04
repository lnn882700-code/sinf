// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{Error, Uid};

use super::User;

/// A collection of users.
#[doc = include_str!("../../docs/snippets/user.md")]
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
    /// Creates an empty [`Users`].
    ///
    /// To load the user list immediately, use [`Users::new_with_refreshed_list`].
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            users: crate::sys::new_users()?,
        })
    }

    /// Creates a [`Users`] with the user list loaded.
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        let mut users = Self::new()?;
        users.refresh();
        Ok(users)
    }

    /// Empties the user list, then recomputes it completely.
    pub fn refresh(&mut self) {
        crate::sys::get_users(&mut self.users);
    }

    /// Returns the [`User`] with the given `user_id`.
    ///
    /// **Important**: The user list must be filled before calling this method; otherwise it
    /// always returns `None` (through the `refresh_*` methods).
    pub fn get_user_by_id(&self, user_id: &Uid) -> Option<&User> {
        self.users.iter().find(|user| user.id() == user_id)
    }
}
