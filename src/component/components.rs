// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{ComponentsInner, Error};

use super::Component;

/// A collection of components.
///
/// Not implemented on NetBSD.
#[doc = include_str!("../../docs/snippets/component.md")]
pub struct Components {
    pub(crate) inner: ComponentsInner,
}

impl std::ops::Deref for Components {
    type Target = [Component];

    fn deref(&self) -> &Self::Target {
        self.inner.list()
    }
}

impl std::ops::DerefMut for Components {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.inner.list_mut()
    }
}

impl<'a> IntoIterator for &'a Components {
    type Item = &'a Component;
    type IntoIter = std::slice::Iter<'a, Component>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.list().iter()
    }
}

impl<'a> IntoIterator for &'a mut Components {
    type Item = &'a mut Component;
    type IntoIter = std::slice::IterMut<'a, Component>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.list_mut().iter_mut()
    }
}

impl Components {
    /// Creates an empty [`Components`].
    ///
    /// To load the component list immediately, use
    /// [`Components::new_with_refreshed_list`].
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            inner: ComponentsInner::new()?,
        })
    }

    /// Creates a [`Components`] with the component list loaded.
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        let mut components = Self::new()?;
        components.refresh(true);
        Ok(components)
    }

    /// Refreshes the component list.
    pub fn refresh(&mut self, remove_not_listed_components: bool) {
        self.inner.refresh();
        if remove_not_listed_components {
            // Remove components that are no longer present.
            self.inner.components.retain_mut(|c| {
                if !c.inner.updated {
                    return false;
                }
                c.inner.updated = false;
                true
            });
        } else {
            for c in self.inner.components.iter_mut() {
                c.inner.updated = false;
            }
        }
    }
}
