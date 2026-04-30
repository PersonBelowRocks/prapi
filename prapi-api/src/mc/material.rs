use crate::{java::JEnum, mc::strip_namespace_prefix};
use jni::{Env, bind_java_type};
use prapi_core::error::JniResult;

bind_java_type! {
    pub JMaterial => org.bukkit.Material,

    type_map = {
        JEnum => java.lang.Enum
    },

    is_instance_of = {
        java_enum: JEnum
    },

    methods = {
        priv static fn native_get_material {
            name = "getMaterial",
            sig = (name: JString) -> JMaterial,
            non_null = false
        }
    }
}

impl<'env> JMaterial<'env> {
    /// Get a material with the given [name], stripping the name of the `minecraft:` namespace prefix if it exists.
    /// The name is case insensitive, lookups with always be performed with an uppercase name.
    #[inline]
    pub fn get_material(env: &mut Env<'env>, name: impl AsRef<str>) -> JniResult<Option<Self>> {
        let raw_name: &str = name.as_ref();
        let uppercase_name = strip_namespace_prefix(raw_name).to_ascii_uppercase();
        let java_name = env.new_string(uppercase_name)?;

        let material = Self::native_get_material(env, java_name)?;
        Ok(if material.is_null() {
            None
        } else {
            Some(material)
        })
    }
}
