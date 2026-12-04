// Take a look at the license at the top of the repository in the LICENSE file.

#[macro_use]
mod macros;

mod debug;
pub(crate) mod errors;
#[cfg(any(feature = "system", feature = "disk"))]
pub(crate) mod impl_get_set;
#[cfg(feature = "serde")]
mod serde;
pub(crate) mod utils;
