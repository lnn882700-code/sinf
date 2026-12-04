// Take a look at the license at the top of the repository in the LICENSE file.

mod data;
#[cfg(not(feature = "unknown-ci"))]
mod helper;
mod ip;
mod mac;
mod networks;
mod state;

pub use self::data::NetworkData;
#[cfg(not(feature = "unknown-ci"))]
#[allow(unused_imports)]
pub(crate) use self::helper::refresh_networks_addresses;
pub use self::ip::{IpNetwork, IpNetworkFromStrError};
pub use self::mac::{MacAddr, MacAddrFromStrError};
pub use self::networks::Networks;
pub use self::state::InterfaceOperationalState;
