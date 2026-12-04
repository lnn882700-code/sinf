// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{Gpu, GpusInner};

/// Information about a GPU.
///
/// Returned by [`Gpus`][crate::Gpus].
///
/// Currently supported on Linux, Windows and macOS.
#[doc = include_str!("../../docs/snippets/gpu.md")]
pub struct Gpus {
    pub(crate) inner: GpusInner,
}

impl Gpus {
    /// Creates an empty [`Gpus`][crate::Gpus].
    ///
    /// To load the GPU list immediately, use [`Gpus::new_with_refreshed_list`].
    pub fn new() -> Result<Self, crate::Error> {
        Ok(Self {
            inner: GpusInner::new()?,
        })
    }

    /// Creates a [`Gpus`][crate::Gpus] with the GPU list loaded.
    pub fn new_with_refreshed_list() -> Result<Self, crate::Error> {
        let mut gpus = Self::new()?;
        gpus.refresh(false);
        Ok(gpus)
    }

    /// Refreshes the GPU list.
    pub fn refresh(&mut self, remove_not_listed_gpus: bool) {
        self.inner.refresh();
        if remove_not_listed_gpus {
            self.inner.gpus.retain_mut(|c| {
                if !c.inner.updated {
                    return false;
                }
                c.inner.updated = false;
                true
            });
        } else {
            for gpu in &mut self.inner.gpus {
                gpu.inner.updated = false;
            }
        }
    }
}

impl std::ops::Deref for Gpus {
    type Target = [Gpu];

    fn deref(&self) -> &Self::Target {
        &self.inner.gpus
    }
}

impl<'a> IntoIterator for &'a Gpus {
    type Item = &'a Gpu;
    type IntoIter = std::slice::Iter<'a, Gpu>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.gpus.iter()
    }
}

impl From<Gpus> for Vec<Gpu> {
    fn from(mut gpus: Gpus) -> Self {
        // Required because `Gpus` implements `Drop` on Windows.
        std::mem::take(&mut gpus.inner.gpus)
    }
}
