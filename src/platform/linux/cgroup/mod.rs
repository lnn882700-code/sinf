// Take a look at the license at the top of the repository in the LICENSE file.

mod limits;
mod parse;
mod types;

#[cfg(test)]
mod tests;

pub(crate) use self::limits::{limits_for_process, limits_for_system};

#[cfg(test)]
use self::limits::*;
#[cfg(test)]
use self::parse::*;
#[cfg(test)]
use self::types::*;
