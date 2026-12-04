// Take a look at the license at the top of the repository in the LICENSE file.

pub(crate) mod common;

cfg_select! {
    feature = "system" => {
        pub mod system_common;

        pub use self::system_common::*;
    }
    _ => {}
}
cfg_select! {
    feature = "network" => {
        pub mod network_common;

        pub(crate) use self::network_common::*;
    }
    _ => {}
}

// Kept visible so `rustfmt` can format all files.
#[cfg(any())]
mod common;
#[cfg(any())]
mod network_common;
#[cfg(any())]
mod system_common;
