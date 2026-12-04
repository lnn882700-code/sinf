// Take a look at the license at the top of the repository in the LICENSE file.

#[cfg(feature = "component")]
mod component;
#[cfg(feature = "disk")]
mod disk;
mod error;
#[cfg(feature = "gpu")]
mod gpu;
#[cfg(feature = "network")]
mod network;
#[cfg(feature = "system")]
mod system;
#[cfg(test)]
mod tests;
#[cfg(feature = "user")]
mod user;

#[allow(unused_imports)]
use serde::{Serialize, Serializer, ser::SerializeStruct, ser::SerializeTupleVariant};

#[allow(dead_code)]
#[rustfmt::skip]
type SerializeField<'a, S> = dyn FnOnce(
    &mut <S as Serializer>::SerializeStruct
) -> Result<(), <S as Serializer>::Error> + 'a;

#[allow(dead_code)]
fn serialize_struct<'a, S: Serializer>(
    struct_name: &'static str,
    serializer: S,
    fields: Vec<Box<SerializeField<'a, S>>>,
) -> Result<S::Ok, S::Error> {
    let mut state = serializer.serialize_struct(struct_name, fields.len())?;

    for call in fields {
        call(&mut state)?;
    }

    state.end()
}
