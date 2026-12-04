// Take a look at the license at the top of the repository in the LICENSE file.

#[allow(unused_imports)]
use serde::{Serialize, Serializer, ser::SerializeStruct, ser::SerializeTupleVariant};

use super::{SerializeField, serialize_struct};

impl Serialize for crate::Disk {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut fields: Vec<Box<SerializeField<S>>> = vec![
            Box::new(|s| s.serialize_field("DiskKind", &self.kind())),
            Box::new(|s| s.serialize_field("file_system", &self.file_system().to_string_lossy())),
            Box::new(|s| s.serialize_field("mount_point", &self.mount_point())),
            Box::new(|s| s.serialize_field("total_space", &self.total_space())),
            Box::new(|s| s.serialize_field("available_space", &self.available_space())),
            Box::new(|s| s.serialize_field("is_removable", &self.is_removable())),
        ];
        if let Some(name) = self.name().to_str() {
            fields.push(Box::new(|s| s.serialize_field("name", name)));
        }
        serialize_struct::<S>("Disk", serializer, fields)
    }
}

#[cfg(feature = "disk")]
impl Serialize for crate::Disks {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.iter())
    }
}

#[cfg(feature = "disk")]
impl Serialize for crate::DiskKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let (index, variant, maybe_value) = match *self {
            Self::HDD => (0, "HDD", None),
            Self::SSD => (1, "SSD", None),
            Self::External => (2, "External", None),
            Self::Network => (3, "Network", None),
            Self::DiskImage => (4, "DiskImage", None),
            Self::Unknown(ref s) => (5, "Unknown", Some(s)),
        };

        if let Some(ref value) = maybe_value {
            serializer.serialize_newtype_variant("DiskKind", index, variant, value)
        } else {
            serializer.serialize_unit_variant("DiskKind", index, variant)
        }
    }
}
