// Take a look at the license at the top of the repository in the LICENSE file.

#[allow(unused_imports)]
use serde::{Serialize, Serializer, ser::SerializeStruct, ser::SerializeTupleVariant};

use super::{SerializeField, serialize_struct};

#[cfg(feature = "network")]
impl Serialize for crate::Networks {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.iter())
    }
}

#[cfg(feature = "network")]
impl Serialize for crate::NetworkData {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let fields: Vec<Box<SerializeField<S>>> = vec![
            Box::new(|s| s.serialize_field("received", &self.received())),
            Box::new(|s| s.serialize_field("total_received", &self.total_received())),
            Box::new(|s| s.serialize_field("transmitted", &self.transmitted())),
            Box::new(|s| s.serialize_field("total_transmitted", &self.total_transmitted())),
            Box::new(|s| s.serialize_field("packets_received", &self.packets_received())),
            Box::new(|s| {
                s.serialize_field("total_packets_received", &self.total_packets_received())
            }),
            Box::new(|s| s.serialize_field("packets_transmitted", &self.packets_transmitted())),
            Box::new(|s| {
                s.serialize_field(
                    "total_packets_transmitted",
                    &self.total_packets_transmitted(),
                )
            }),
            Box::new(|s| s.serialize_field("errors_on_received", &self.errors_on_received())),
            Box::new(|s| {
                s.serialize_field("total_errors_on_received", &self.total_errors_on_received())
            }),
            Box::new(|s| s.serialize_field("errors_on_transmitted", &self.errors_on_transmitted())),
            Box::new(|s| {
                s.serialize_field(
                    "total_errors_on_transmitted",
                    &self.total_errors_on_transmitted(),
                )
            }),
            Box::new(|s| s.serialize_field("mac_address", &self.mac_address())),
            Box::new(|s| s.serialize_field("ip_networks", &self.ip_networks())),
            Box::new(|s| s.serialize_field("mtu", &self.mtu())),
        ];
        serialize_struct::<S>("NetworkData", serializer, fields)
    }
}

#[cfg(feature = "network")]
impl Serialize for crate::MacAddr {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_newtype_struct("MacAddr", &self.to_string())
    }
}

#[cfg(feature = "network")]
impl<'de> serde::Deserialize<'de> for crate::MacAddr {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct MacAddrVisitor;

        impl<'de> serde::de::Visitor<'de> for MacAddrVisitor {
            type Value = crate::MacAddr;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a MAC address string like `12:34:56:78:9a:bc`")
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                value.parse().map_err(E::custom)
            }

            // `Serialize` writes a newtype struct wrapping the string, so formats that preserve
            // the wrapper (unlike JSON) call this.
            fn visit_newtype_struct<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                deserializer.deserialize_str(self)
            }
        }

        deserializer.deserialize_newtype_struct("MacAddr", MacAddrVisitor)
    }
}

#[cfg(feature = "network")]
impl Serialize for crate::IpNetwork {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let fields: Vec<Box<SerializeField<S>>> = vec![
            Box::new(|s| s.serialize_field("addr", &self.addr)),
            Box::new(|s| s.serialize_field("prefix", &self.prefix)),
        ];
        serialize_struct::<S>("IpNetwork", serializer, fields)
    }
}
