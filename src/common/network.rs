// Take a look at the license at the top of the repository in the LICENSE file.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt;
use std::net::{AddrParseError, IpAddr};
use std::num::ParseIntError;
use std::str::FromStr;

use crate::{Error, NetworkDataInner, NetworksInner};

/// Provides access to network interface information.
///
/// ```no_run
/// use sinf::Networks;
///
/// if let Ok(networks) = Networks::new_with_refreshed_list() {
///     for (interface_name, network) in &networks {
///         println!("[{}]: {network:?}", interface_name.display());
///     }
/// }
/// ```
pub struct Networks {
    pub(crate) inner: NetworksInner,
}

impl<'a> IntoIterator for &'a Networks {
    type Item = (&'a OsString, &'a NetworkData);
    type IntoIter = std::collections::hash_map::Iter<'a, OsString, NetworkData>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Networks {
    /// Creates an empty [`Networks`][crate::Networks].
    ///
    /// To load the interface list immediately, use [`Networks::new_with_refreshed_list`].
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(mut networks) = Networks::new() {
    ///     networks.refresh(true);
    ///     for (interface_name, network) in &networks {
    ///         println!("[{}]: {network:?}", interface_name.display());
    ///     }
    /// }
    /// ```
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            inner: NetworksInner::new()?,
        })
    }

    /// Creates a [`Networks`][crate::Networks] with the interface list loaded.
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(networks) = Networks::new_with_refreshed_list() {
    ///     for network in &networks {
    ///         println!("{network:?}");
    ///     }
    /// }
    /// ```
    pub fn new_with_refreshed_list() -> Result<Self, Error> {
        let mut networks = Self::new()?;
        networks.refresh(false);
        Ok(networks)
    }

    /// Refreshes network interface data.
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     // Wait some time...? Then refresh the data of each network.
    ///     networks.refresh(true);
    /// }
    /// ```
    pub fn refresh(&mut self, remove_not_listed_interfaces: bool) {
        // Most supported systems first list all interfaces, then `retain` only the refreshed
        // ones, then read each interface. Cleanup therefore cannot happen here.
        self.inner.refresh(remove_not_listed_interfaces);
    }
}

impl std::ops::Deref for Networks {
    type Target = HashMap<OsString, NetworkData>;

    fn deref(&self) -> &Self::Target {
        self.inner.list()
    }
}

/// Reports received and transmitted byte and packet volumes.
///
/// ```no_run
/// use sinf::Networks;
///
/// if let Ok(networks) = Networks::new_with_refreshed_list() {
///     for (interface_name, network) in &networks {
///         println!("[{}] {network:?}", interface_name.display());
///     }
/// }
/// ```
pub struct NetworkData {
    pub(crate) inner: NetworkDataInner,
}

impl NetworkData {
    /// Returns the number of bytes received since the last refresh.
    ///
    /// For the total number of bytes received, see
    /// [`total_received`](NetworkData::total_received).
    ///
    /// ```no_run
    /// use sinf::Networks;
    /// use std::{thread, time};
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     // Waiting a bit to get data from network...
    ///     thread::sleep(time::Duration::from_millis(10));
    ///     // Refreshing again to generate diff.
    ///     networks.refresh(true);
    ///
    ///     for (interface_name, network) in &networks {
    ///         println!("in: {} B", network.received());
    ///     }
    /// }
    /// ```
    pub fn received(&self) -> u64 {
        self.inner.received()
    }

    /// Returns the total number of bytes received.
    ///
    /// For the bytes received since the last refresh, see
    /// [`received`](NetworkData::received).
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("in: {} B", network.total_received());
    ///     }
    /// }
    /// ```
    pub fn total_received(&self) -> u64 {
        self.inner.total_received()
    }

    /// Returns the number of bytes transmitted since the last refresh.
    ///
    /// For the total number of bytes transmitted, see
    /// [`total_transmitted`](NetworkData::total_transmitted).
    ///
    /// ```no_run
    /// use sinf::Networks;
    /// use std::{thread, time};
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     // Waiting a bit to get data from network...
    ///     thread::sleep(time::Duration::from_millis(10));
    ///     // Refreshing again to generate diff.
    ///     networks.refresh(true);
    ///
    ///     for (interface_name, network) in &networks {
    ///         println!("out: {} B", network.transmitted());
    ///     }
    /// }
    /// ```
    pub fn transmitted(&self) -> u64 {
        self.inner.transmitted()
    }

    /// Returns the total number of bytes transmitted.
    ///
    /// For the bytes transmitted since the last refresh, see
    /// [`transmitted`](NetworkData::transmitted).
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("out: {} B", network.total_transmitted());
    ///     }
    /// }
    /// ```
    pub fn total_transmitted(&self) -> u64 {
        self.inner.total_transmitted()
    }

    /// Returns the number of incoming packets since the last refresh.
    ///
    /// For the total number of packets received, see
    /// [`total_packets_received`](NetworkData::total_packets_received).
    ///
    /// ```no_run
    /// use sinf::Networks;
    /// use std::{thread, time};
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     // Waiting a bit to get data from network...
    ///     thread::sleep(time::Duration::from_millis(10));
    ///     // Refreshing again to generate diff.
    ///     networks.refresh(true);
    ///
    ///     for (interface_name, network) in &networks {
    ///         println!("in: {}", network.packets_received());
    ///     }
    /// }
    /// ```
    pub fn packets_received(&self) -> u64 {
        self.inner.packets_received()
    }

    /// Returns the total number of incoming packets.
    ///
    /// For the packets received since the last refresh, see
    /// [`packets_received`](NetworkData::packets_received).
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("in: {}", network.total_packets_received());
    ///     }
    /// }
    /// ```
    pub fn total_packets_received(&self) -> u64 {
        self.inner.total_packets_received()
    }

    /// Returns the number of outgoing packets since the last refresh.
    ///
    /// For the total number of packets transmitted, see
    /// [`total_packets_transmitted`](NetworkData::total_packets_transmitted).
    ///
    /// ```no_run
    /// use sinf::Networks;
    /// use std::{thread, time};
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     // Waiting a bit to get data from network...
    ///     thread::sleep(time::Duration::from_millis(10));
    ///     // Refreshing again to generate diff.
    ///     networks.refresh(true);
    ///
    ///     for (interface_name, network) in &networks {
    ///         println!("out: {}", network.packets_transmitted());
    ///     }
    /// }
    /// ```
    pub fn packets_transmitted(&self) -> u64 {
        self.inner.packets_transmitted()
    }

    /// Returns the total number of outgoing packets.
    ///
    /// For the packets transmitted since the last refresh, see
    /// [`packets_transmitted`](NetworkData::packets_transmitted).
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("out: {}", network.total_packets_transmitted());
    ///     }
    /// }
    /// ```
    pub fn total_packets_transmitted(&self) -> u64 {
        self.inner.total_packets_transmitted()
    }

    /// Returns the number of incoming errors since the last refresh.
    ///
    /// For the total number of errors on received packets, see
    /// [`total_errors_on_received`](NetworkData::total_errors_on_received).
    ///
    /// ```no_run
    /// use sinf::Networks;
    /// use std::{thread, time};
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     // Waiting a bit to get data from network...
    ///     thread::sleep(time::Duration::from_millis(10));
    ///     // Refreshing again to generate diff.
    ///     networks.refresh(true);
    ///
    ///     for (interface_name, network) in &networks {
    ///         println!("in: {}", network.errors_on_received());
    ///     }
    /// }
    /// ```
    pub fn errors_on_received(&self) -> u64 {
        self.inner.errors_on_received()
    }

    /// Returns the total number of incoming errors.
    ///
    /// For the errors on received packets since the last refresh, see
    /// [`errors_on_received`](NetworkData::errors_on_received).
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("in: {}", network.total_errors_on_received());
    ///     }
    /// }
    /// ```
    pub fn total_errors_on_received(&self) -> u64 {
        self.inner.total_errors_on_received()
    }

    /// Returns the number of outgoing errors since the last refresh.
    ///
    /// For the total number of errors on transmitted packets, see
    /// [`total_errors_on_transmitted`](NetworkData::total_errors_on_transmitted).
    ///
    /// ```no_run
    /// use sinf::Networks;
    /// use std::{thread, time};
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     // Waiting a bit to get data from network...
    ///     thread::sleep(time::Duration::from_millis(10));
    ///     // Refreshing again to generate diff.
    ///     networks.refresh(true);
    ///
    ///     for (interface_name, network) in &networks {
    ///         println!("out: {}", network.errors_on_transmitted());
    ///     }
    /// }
    /// ```
    pub fn errors_on_transmitted(&self) -> u64 {
        self.inner.errors_on_transmitted()
    }

    /// Returns the total number of outgoing errors.
    ///
    /// For the errors on transmitted packets since the last refresh, see
    /// [`errors_on_transmitted`](NetworkData::errors_on_transmitted).
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("out: {}", network.total_errors_on_transmitted());
    ///     }
    /// }
    /// ```
    pub fn total_errors_on_transmitted(&self) -> u64 {
        self.inner.total_errors_on_transmitted()
    }

    /// Returns the MAC address of the interface.
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("MAC address: {}", network.mac_address());
    ///     }
    /// }
    /// ```
    pub fn mac_address(&self) -> MacAddr {
        self.inner.mac_address()
    }

    /// Returns the IP networks associated with the interface.
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("Ip Networks: {:?}", network.ip_networks());
    ///     }
    /// }
    /// ```
    pub fn ip_networks(&self) -> &[IpNetwork] {
        self.inner.ip_networks()
    }

    /// Returns the interface's Maximum Transfer Unit (MTU).
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("mtu: {}", network.mtu());
    ///     }
    /// }
    /// ```
    pub fn mtu(&self) -> u64 {
        self.inner.mtu()
    }

    /// Returns the transmit link speed of the interface in bits per second.
    ///
    /// For Ethernet interfaces, this is the negotiated link speed.
    ///
    /// For Wi-Fi interfaces, this is the link speed reported by the OS.
    ///
    /// On Unix systems, returns the same value as [Self::receive_link_speed].
    ///
    /// Returns `None` when the link speed is unavailable, for example when the interface is
    /// down or when the driver does not report a link speed.
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("transmit link speed: {:?}", network.transmit_link_speed());
    ///     }
    /// }
    /// ```
    pub fn transmit_link_speed(&self) -> Option<u64> {
        self.inner.transmit_link_speed()
    }

    /// Returns the receive link speed of the interface in bits per second.
    ///
    /// For Ethernet interfaces, this is the negotiated link speed.
    ///
    /// For Wi-Fi interfaces, this is the link speed reported by the OS.
    ///
    /// On Unix systems, returns the same value as [Self::transmit_link_speed].
    ///
    /// Returns `None` when the link speed is unavailable, for example when the interface is
    /// down or when the driver does not report a link speed.
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("receive link speed: {:?}", network.receive_link_speed());
    ///     }
    /// }
    /// ```
    pub fn receive_link_speed(&self) -> Option<u64> {
        self.inner.receive_link_speed()
    }

    /// Returns the operational state of the interface.
    ///
    /// The state indicates whether the interface can pass packets.
    /// For the individual states, see [`InterfaceOperationalState`] and its variants.
    ///
    /// ```no_run
    /// use sinf::Networks;
    ///
    /// if let Ok(mut networks) = Networks::new_with_refreshed_list() {
    ///     for (interface_name, network) in &networks {
    ///         println!("operational state: {}", network.operational_state());
    ///     }
    /// }
    /// ```
    pub fn operational_state(&self) -> InterfaceOperationalState {
        self.inner.operational_state()
    }
}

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

/// The operational state of an interface, based on `IfOperStatus` from [RFC2863].
///
/// Not every system supports every state.
///
/// To distinguish only between potentially operational and non-operational states:
/// - treat [`Up`][Self::Up], [`Dormant`][Self::Dormant] and [`Unknown`][Self::Unknown]
///   as potentially operational
/// - treat [`Down`][Self::Down], [`Testing`][Self::Testing], [`NotPresent`][Self::NotPresent]
///   and [`LowerLayerDown`][Self::LowerLayerDown] as not operational
///
/// [RFC2863]: https://datatracker.ietf.org/doc/html/rfc2863#section-3.1.12
///
// windows: https://learn.microsoft.com/en-us/dotnet/api/system.net.networkinformation.operationalstatus?view=net-10.0
// linux: https://docs.kernel.org/networking/operstates.html#tlv-ifla-operstate
// Discriminants are based on Windows.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceOperationalState {
    #[doc(hidden)]
    #[non_exhaustive]
    /// The interface state is unsupported or holds an unrecognized value.
    Other,
    /// The interface can pass packets.
    Up = 1,
    /// The interface cannot pass packets.
    ///
    /// ## Examples
    /// - an error condition has occurred
    /// - the interface is disabled
    Down = 2,
    /// The interface cannot pass packets.
    /// The interface is running tests.
    /// It presumably moves to another appropriate state once testing completes.
    ///
    /// ## Examples
    /// - driver self-test
    /// - media (e.g. cable) test
    Testing = 3,
    /// The interface state is unknown.
    /// The interface may or may not be usable.
    ///
    /// ## Examples
    /// - on Linux the loopback interface (localhost, 127.0.0.1/8, ::1/128) typically reports
    ///   this state
    Unknown = 4,
    /// The interface cannot pass packets.
    /// It is in a "pending state", waiting for an external event.
    /// When the event occurs, the interface presumably changes into the `Up`` state.
    ///
    /// ## Examples
    /// - an "on-demand" interface might be waiting for a package in the transmit queue to
    ///   establish a connection.
    /// - an interface might be waiting for the remote system to establish a connection
    /// - waiting for 802.1X protocol to establish a connection
    Dormant = 5,
    /// The interface cannot pass packets.
    /// A hardware component is not present.
    ///
    /// This refines `Down`.
    ///
    /// ## Examples
    /// - hot-swap module is currently not installed
    /// - pre-configured interface is not yet installed
    /// - an interface has been removed but is still configured
    NotPresent = 6,
    /// The interface cannot pass packets.
    /// The interface depends on one or more interfaces, and at least one of them prevents it
    /// from being `Up`.
    ///
    /// This refines `Down`.
    ///
    /// ## Examples
    /// - a VPN interface depends on any physical interface being up, but the physical interface
    ///   is testing the cable to determine the available speed
    /// - a single virtual interface that aggregates multiple physical interfaces, but all
    ///   physical interfaces are down
    LowerLayerDown = 7,
}

impl fmt::Display for InterfaceOperationalState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // see /sys/class/net/<iface>/operstate section at https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-class-net
        f.write_str(match self {
            InterfaceOperationalState::Other => "other",
            InterfaceOperationalState::Up => "up",
            InterfaceOperationalState::Down => "down",
            InterfaceOperationalState::Testing => "testing",
            InterfaceOperationalState::Unknown => "unknown",
            InterfaceOperationalState::Dormant => "dormant",
            InterfaceOperationalState::NotPresent => "notpresent",
            InterfaceOperationalState::LowerLayerDown => "lowerlayerdown",
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::*;
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
    use std::str::FromStr;

    // Verifies that `MacAddr` implements the `Display` and `Debug` traits.
    #[test]
    fn check_display_impl_mac_address() {
        println!(
            "{} {:?}",
            MacAddr([0x1, 0x2, 0x3, 0x4, 0x5, 0x6]),
            MacAddr([0xa, 0xb, 0xc, 0xd, 0xe, 0xf])
        );
    }

    #[test]
    fn check_mac_address_is_unspecified_true() {
        assert!(MacAddr::UNSPECIFIED.is_unspecified());
        assert!(MacAddr([0; 6]).is_unspecified());
    }

    #[test]
    fn check_mac_address_is_unspecified_false() {
        assert!(!MacAddr([1, 2, 3, 4, 5, 6]).is_unspecified());
    }

    #[test]
    fn check_mac_address_conversions() {
        let mac = MacAddr([0xa, 0xb, 0xc, 0xd, 0xe, 0xf]);

        let mac_s = mac.to_string();
        assert_eq!("0a:0b:0c:0d:0e:0f", mac_s);
        assert_eq!(Ok(mac), MacAddr::from_str(&mac_s));

        assert_eq!(
            MacAddr::from_str("0a:0b:0c:0d:0e:0f:01"),
            Err(MacAddrFromStrError::InvalidAddrFormat)
        );
        assert_eq!(
            MacAddr::from_str("0a:0b:0c:0d:0e"),
            Err(MacAddrFromStrError::InvalidAddrFormat)
        );
    }

    // Verifies that `IpNetwork` implements the `Display` and `Debug` traits.
    #[test]
    fn check_display_impl_ip_network_ipv4() {
        println!(
            "{} {:?}",
            IpNetwork {
                addr: IpAddr::from(Ipv4Addr::new(1, 2, 3, 4)),
                prefix: 3
            },
            IpNetwork {
                addr: IpAddr::from(Ipv4Addr::new(255, 255, 255, 0)),
                prefix: 21
            }
        );
    }

    #[test]
    fn check_display_impl_ip_network_ipv6() {
        println!(
            "{} {:?}",
            IpNetwork {
                addr: IpAddr::from(Ipv6Addr::new(0xffff, 0xaabb, 00, 0, 0, 0x000c, 11, 21)),
                prefix: 127
            },
            IpNetwork {
                addr: IpAddr::from(Ipv6Addr::new(0xffcc, 0, 0, 0xffcc, 0, 0xffff, 0, 0xccaa)),
                prefix: 120
            }
        )
    }

    #[test]
    fn check_ip_networks() {
        let networks = check_unsupported!(Networks::new_with_refreshed_list());
        if networks.iter().any(|(_, n)| !n.ip_networks().is_empty()) {
            return;
        }
        panic!("Networks should have at least one IP network ");
    }

    #[test]
    fn check_ip_network_conversions() {
        let addr = IpNetwork {
            addr: IpAddr::from(Ipv6Addr::new(0xff, 0xa, 0x8, 0x12, 0x7, 0xc, 0xa, 0xb)),
            prefix: 12,
        };

        let addr_s = addr.to_string();
        assert_eq!("ff:a:8:12:7:c:a:b/12", addr_s);
        assert_eq!(Ok(addr), IpNetwork::from_str(&addr_s));

        let addr = IpNetwork {
            addr: IpAddr::from(Ipv4Addr::new(255, 255, 255, 0)),
            prefix: 21,
        };

        let addr_s = addr.to_string();
        assert_eq!("255.255.255.0/21", addr_s);
        assert_eq!(Ok(addr), IpNetwork::from_str(&addr_s));

        assert_eq!(
            IpNetwork::from_str("ff:a:8:12:7:c:a:b"),
            Err(IpNetworkFromStrError::InvalidAddrFormat)
        );
        assert_eq!(
            IpNetwork::from_str("ff:a:8:12:7:c:a:b/12/12"),
            Err(IpNetworkFromStrError::InvalidAddrFormat)
        );
        match IpNetwork::from_str("0a:0b:0c:0d:0e/12") {
            Err(IpNetworkFromStrError::AddrParseError(_)) => {}
            x => panic!("expected `IpNetworkFromStrError::AddrParseError`, found {x:?}"),
        }
    }
}
