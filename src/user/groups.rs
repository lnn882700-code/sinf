// Take a look at the license at the top of the repository in the LICENSE file.

use crate::Error;

use super::Group;

/// A collection of groups.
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
    /// Creates an empty [`Groups`].
    ///
    /// To load the group list immediately, use [`Groups::new_with_refreshed_list`].
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            groups: crate::sys::new_groups()?,
        })
    }

    /// Creates a [`Groups`] with the group list loaded.
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        let mut groups = Self::new()?;
        groups.refresh();
        Ok(groups)
    }

    /// Empties the group list, then recomputes it completely.
    pub fn refresh(&mut self) {
        crate::sys::get_groups(&mut self.groups);
    }
}
