// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{InterfaceOperationalState, IpNetwork, MacAddr, NetworkDataInner};

/// Reports received and transmitted byte and packet volumes.
pub struct NetworkData {
    pub(crate) inner: NetworkDataInner,
}

impl NetworkData {
    /// Returns the number of bytes received since the last refresh.
    ///
    /// For the total number of bytes received, see
    /// [`total_received`](NetworkData::total_received).
    pub fn received(&self) -> u64 {
        self.inner.received()
    }

    /// Returns the total number of bytes received.
    ///
    /// For the bytes received since the last refresh, see
    /// [`received`](NetworkData::received).
    pub fn total_received(&self) -> u64 {
        self.inner.total_received()
    }

    /// Returns the number of bytes transmitted since the last refresh.
    ///
    /// For the total number of bytes transmitted, see
    /// [`total_transmitted`](NetworkData::total_transmitted).
    pub fn transmitted(&self) -> u64 {
        self.inner.transmitted()
    }

    /// Returns the total number of bytes transmitted.
    ///
    /// For the bytes transmitted since the last refresh, see
    /// [`transmitted`](NetworkData::transmitted).
    pub fn total_transmitted(&self) -> u64 {
        self.inner.total_transmitted()
    }

    /// Returns the number of incoming packets since the last refresh.
    ///
    /// For the total number of packets received, see
    /// [`total_packets_received`](NetworkData::total_packets_received).
    pub fn packets_received(&self) -> u64 {
        self.inner.packets_received()
    }

    /// Returns the total number of incoming packets.
    ///
    /// For the packets received since the last refresh, see
    /// [`packets_received`](NetworkData::packets_received).
    pub fn total_packets_received(&self) -> u64 {
        self.inner.total_packets_received()
    }

    /// Returns the number of outgoing packets since the last refresh.
    ///
    /// For the total number of packets transmitted, see
    /// [`total_packets_transmitted`](NetworkData::total_packets_transmitted).
    pub fn packets_transmitted(&self) -> u64 {
        self.inner.packets_transmitted()
    }

    /// Returns the total number of outgoing packets.
    ///
    /// For the packets transmitted since the last refresh, see
    /// [`packets_transmitted`](NetworkData::packets_transmitted).
    pub fn total_packets_transmitted(&self) -> u64 {
        self.inner.total_packets_transmitted()
    }

    /// Returns the number of incoming errors since the last refresh.
    ///
    /// For the total number of errors on received packets, see
    /// [`total_errors_on_received`](NetworkData::total_errors_on_received).
    pub fn errors_on_received(&self) -> u64 {
        self.inner.errors_on_received()
    }

    /// Returns the total number of incoming errors.
    ///
    /// For the errors on received packets since the last refresh, see
    /// [`errors_on_received`](NetworkData::errors_on_received).
    pub fn total_errors_on_received(&self) -> u64 {
        self.inner.total_errors_on_received()
    }

    /// Returns the number of outgoing errors since the last refresh.
    ///
    /// For the total number of errors on transmitted packets, see
    /// [`total_errors_on_transmitted`](NetworkData::total_errors_on_transmitted).
    pub fn errors_on_transmitted(&self) -> u64 {
        self.inner.errors_on_transmitted()
    }

    /// Returns the total number of outgoing errors.
    ///
    /// For the errors on transmitted packets since the last refresh, see
    /// [`errors_on_transmitted`](NetworkData::errors_on_transmitted).
    pub fn total_errors_on_transmitted(&self) -> u64 {
        self.inner.total_errors_on_transmitted()
    }

    /// Returns the MAC address of the interface.
    pub fn mac_address(&self) -> MacAddr {
        self.inner.mac_address()
    }

    /// Returns the IP networks associated with the interface.
    pub fn ip_networks(&self) -> &[IpNetwork] {
        self.inner.ip_networks()
    }

    /// Returns the interface's Maximum Transfer Unit (MTU).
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
    pub fn receive_link_speed(&self) -> Option<u64> {
        self.inner.receive_link_speed()
    }

    /// Returns the operational state of the interface.
    ///
    /// The state indicates whether the interface can pass packets.
    /// For the individual states, see [`InterfaceOperationalState`] and its variants.
    pub fn operational_state(&self) -> InterfaceOperationalState {
        self.inner.operational_state()
    }
}
