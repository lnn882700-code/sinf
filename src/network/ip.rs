// Take a look at the license at the top of the repository in the LICENSE file.

use std::fmt;
use std::net::{AddrParseError, IpAddr};
use std::num::ParseIntError;
use std::str::FromStr;

/// An IP network address for a network interface.
///
/// Returned by [`NetworkData::ip_networks`][crate::NetworkData::ip_networks].
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct IpNetwork {
    /// The IP address of the network interface.
    pub addr: IpAddr,
    /// The netmask prefix of the IP address.
    pub prefix: u8,
}

impl fmt::Display for IpNetwork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.addr, self.prefix)
    }
}

/// Error produced by the `MacAddr::from_str` implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpNetworkFromStrError {
    /// The prefix is not an integer.
    PrefixError(ParseIntError),
    /// The IP address could not be parsed.
    AddrParseError(AddrParseError),
    /// The input does not match `[IP address]/[number]`.
    InvalidAddrFormat,
}

impl FromStr for IpNetwork {
    type Err = IpNetworkFromStrError;

    #[allow(clippy::from_str_radix_10)]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split('/');

        let Some(addr) = parts.next() else {
            return Err(IpNetworkFromStrError::InvalidAddrFormat);
        };
        let Some(prefix) = parts.next() else {
            return Err(IpNetworkFromStrError::InvalidAddrFormat);
        };
        if parts.next().is_some() {
            return Err(IpNetworkFromStrError::InvalidAddrFormat);
        }

        Ok(IpNetwork {
            addr: IpAddr::from_str(addr).map_err(IpNetworkFromStrError::AddrParseError)?,
            prefix: u8::from_str_radix(prefix, 10).map_err(IpNetworkFromStrError::PrefixError)?,
        })
    }
}

impl core::fmt::Display for IpNetworkFromStrError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::PrefixError(error) => write!(f, "prefix is not an integer: {error}"),
            Self::AddrParseError(error) => write!(f, "failed to parse IP address: {error}"),
            Self::InvalidAddrFormat => {
                f.write_str("invalid address format, should `[IP address]/[number]`")
            }
        }
    }
}

impl core::error::Error for IpNetworkFromStrError {}
