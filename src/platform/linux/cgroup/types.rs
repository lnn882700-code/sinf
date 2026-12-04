// Take a look at the license at the top of the repository in the LICENSE file.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub(super) struct CGroupLimitsContext {
    pub(super) mem_total: u64,
    pub(super) swap_total: u64,
    pub(super) swap_free: u64,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct CGroupPath {
    pub(super) v2: Option<PathBuf>,
    pub(super) v1_memory: Option<PathBuf>,
}

impl CGroupPath {
    pub(super) fn is_empty(&self) -> bool {
        self.v2.is_none() && self.v1_memory.is_none()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct CGroupBase {
    pub(super) base: PathBuf,
    pub(super) root: PathBuf,
}

impl CGroupBase {
    pub(super) fn new(base: PathBuf, root: PathBuf) -> Self {
        Self { base, root }
    }

    pub(super) fn root(root: &Path) -> Self {
        Self::new(root.to_path_buf(), root.to_path_buf())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct CGroupMount {
    pub(super) root: PathBuf,
    pub(super) mount_point: PathBuf,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct CGroupMounts {
    pub(super) v2: Vec<CGroupMount>,
    pub(super) v1_memory: Vec<CGroupMount>,
}
