// Take a look at the license at the top of the repository in the LICENSE file.

use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

/// A MAC address for a network interface.
///
/// Returned by [`NetworkData::mac_address`][crate::NetworkData::mac_address].
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct MacAddr(pub [u8; 6]);

impl MacAddr {
    /// A `MacAddr` whose bytes are all `0`.
    pub const UNSPECIFIED: Self = MacAddr([0; 6]);

    /// Checks whether every byte of this `MacAddr` is `0`.
    pub fn is_unspecified(&self) -> bool {
        self == &MacAddr::UNSPECIFIED
    }
}

impl fmt::Display for MacAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let data = &self.0;
        write!(
            f,
            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            data[0], data[1], data[2], data[3], data[4], data[5],
        )
    }
}

/// Error returned by the `MacAddr::from_str` implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacAddrFromStrError {
    /// A component is not in hexadecimal format.
    IntError(ParseIntError),
    /// The input does not match `{02X}:{02X}:{02X}:{02X}:{02X}:{02X}`.
    InvalidAddrFormat,
}

impl FromStr for MacAddr {
    type Err = MacAddrFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s
            .split(':')
            .map(|s| u8::from_str_radix(s, 16).map_err(MacAddrFromStrError::IntError));

        let Some(data0) = parts.next() else {
            return Err(MacAddrFromStrError::InvalidAddrFormat);
        };
        let Some(data1) = parts.next() else {
            return Err(MacAddrFromStrError::InvalidAddrFormat);
        };
        let Some(data2) = parts.next() else {
            return Err(MacAddrFromStrError::InvalidAddrFormat);
        };
        let Some(data3) = parts.next() else {
            return Err(MacAddrFromStrError::InvalidAddrFormat);
        };
        let Some(data4) = parts.next() else {
            return Err(MacAddrFromStrError::InvalidAddrFormat);
        };
        let Some(data5) = parts.next() else {
            return Err(MacAddrFromStrError::InvalidAddrFormat);
        };

        if parts.next().is_some() {
            return Err(MacAddrFromStrError::InvalidAddrFormat);
        }

        Ok(MacAddr([data0?, data1?, data2?, data3?, data4?, data5?]))
    }
}

impl core::fmt::Display for MacAddrFromStrError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::IntError(error) => write!(f, "a number is not in hexadecimal format: {error}"),
            Self::InvalidAddrFormat => f.write_str("invalid address format"),
        }
    }
}

impl core::error::Error for MacAddrFromStrError {}
