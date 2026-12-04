// Take a look at the license at the top of the repository in the LICENSE file.

#[allow(unused_imports)]
use serde::{Serialize, Serializer, ser::SerializeStruct, ser::SerializeTupleVariant};

use super::{SerializeField, serialize_struct};

#[cfg(feature = "gpu")]
impl Serialize for crate::Gpus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.iter())
    }
}

#[cfg(feature = "gpu")]
impl Serialize for crate::Gpu {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let fields: Vec<Box<SerializeField<S>>> = vec![
            Box::new(|s| s.serialize_field("pci", &self.pci())),
            Box::new(|s| s.serialize_field("vendor", &self.vendor())),
            Box::new(|s| s.serialize_field("model", &self.model())),
            Box::new(|s| s.serialize_field("usage", &self.usage())),
            Box::new(|s| s.serialize_field("total_memory", &self.total_memory())),
            Box::new(|s| s.serialize_field("used_memory", &self.used_memory())),
        ];
        serialize_struct::<S>("Gpu", serializer, fields)
    }
}
