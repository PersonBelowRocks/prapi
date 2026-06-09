use crate::{
    java::JEnum,
    mc::{
        JBlockType, JItemType, JKeyed,
        registry::{JRegistry, Registered, RegistryKey},
    },
    nullable_getter,
};
use jni::{Env, bind_java_type, objects::JObject};
use prapi_core::{
    FromJava,
    error::{JniError, JniResult},
};
use terrors::OneOf;

bind_java_type! {
    pub JMaterial => org.bukkit.Material,

    type_map = {
        JEnum => java.lang.Enum,
        JBlockType => org.bukkit.block.BlockType,
        JItemType => org.bukkit.inventory.ItemType,
        JKeyed => net.kyori.adventure.key.Keyed,
    },

    is_instance_of = {
        java_enum: JEnum,
        keyed: JKeyed,
    },

    methods = {
        fn native_as_block_type {
            sig = () -> JBlockType,
            name = "asBlockType",
            non_null = false
        },
        fn native_as_item_type {
            sig = () -> JItemType,
            name = "asItemType",
            non_null = false
        }
    }
}

impl<'frame> JMaterial<'frame> {}

pub struct Material<'frame> {
    inner: JMaterial<'frame>,
}

impl<'frame> FromJava<'frame, JMaterial<'frame>> for Material<'frame> {
    type Error = JniError;

    fn from_java(env: &mut Env<'frame>, value: JMaterial<'frame>) -> Result<Self, Self::Error> {
        todo!()
    }
}

impl<'frame> Material<'frame> {}
