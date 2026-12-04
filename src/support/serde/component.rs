// Take a look at the license at the top of the repository in the LICENSE file.

#[allow(unused_imports)]
use serde::{Serialize, Serializer, ser::SerializeStruct, ser::SerializeTupleVariant};

use super::{SerializeField, serialize_struct};

#[cfg(feature = "component")]
impl Serialize for crate::Components {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.iter())
    }
}

#[cfg(feature = "component")]
impl Serialize for crate::Component {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let fields: Vec<Box<SerializeField<S>>> = vec![
            Box::new(|s| s.serialize_field("temperature", &self.temperature())),
            Box::new(|s| s.serialize_field("max", &self.max())),
            Box::new(|s| s.serialize_field("critical", &self.critical())),
            Box::new(|s| s.serialize_field("label", &self.label())),
        ];
        serialize_struct::<S>("Component", serializer, fields)
    }
}
