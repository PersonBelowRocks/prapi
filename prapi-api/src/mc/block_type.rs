use crate::{
    mc::{
        ItemType,
        registry::{DefaultRegistryKey, Registered, RegistryKey},
    },
    native_utils::JNativeUtils,
};

use super::{JItemType, JKeyed};
use bitflags::bitflags;
use jni::{Env, bind_java_type};
use prapi_core::{
    FromJava,
    error::{JniError, JniResult},
};

bind_java_type! {
    pub JBlockType => org.bukkit.block.BlockType,

    type_map = {
        JKeyed => net.kyori.adventure.key.Keyed,
        JItemType => org.bukkit.inventory.ItemType,
    },

    is_instance_of = {
        keyed: JKeyed
    },

    methods = {
        fn native_get_item_type {
            sig = () -> JItemType,
            name = "getItemType",
            non_null = true
        },

        fn native_has_item_type {
            sig = () -> jboolean,
            name = "hasItemType",
        }
    }
}

bitflags! {
    #[derive(Copy, Clone, Debug)]
    pub struct BlockTypeFlags: u8 {
        // bitshifts must match java side
        const SOLID = 1;
        const FLAMMABLE = 1 << 1;
        const BURNABLE = 1 << 2;
        const OCCLUDING = 1 << 3;
        const GRAVITY = 1 << 4;
        const COLLIDABLE = 1 << 5;
        const AIR = 1 << 6;
    }
}

pub struct BlockType<'frame> {
    object: JBlockType<'frame>,
    pub flags: BlockTypeFlags,
    pub hardness: f32,
    pub blast_resistance: f32,
    pub slipperiness: f32,
}

impl<'frame> BlockType<'frame> {
    pub fn item_type(&self, env: &mut Env<'frame>) -> JniResult<Option<ItemType<'frame>>> {
        if !self.object.native_has_item_type(env)? {
            return Ok(None);
        }

        let java_item_type = self.object.native_get_item_type(env)?;
        ItemType::from_java(env, java_item_type).map(Some)
    }
}

impl<'frame> FromJava<'frame, JBlockType<'frame>> for BlockType<'frame> {
    type Error = JniError;

    fn from_java(
        env: &mut Env<'frame>,
        block_type: JBlockType<'frame>,
    ) -> Result<Self, Self::Error> {
        env.with_local_frame::<_, _, JniError>(1, |env| {
            let mut values = [0; 4];
            let src_values = JNativeUtils::block_type_values(env, &block_type)?;
            src_values.get_region(env, 0, &mut values)?;
            // order must match java side
            let [hardness, blast_resistance, slipperiness, flags] = values;

            Ok(Self {
                object: block_type,
                flags: BlockTypeFlags::from_bits_truncate(flags as _),
                hardness: f32::from_bits(hardness as _),
                blast_resistance: f32::from_bits(blast_resistance as _),
                slipperiness: f32::from_bits(slipperiness as _),
            })
        })
    }
}

impl<'frame> Registered<'frame> for BlockType<'frame> {
    type JavaType = JBlockType<'frame>;

    fn registry_key<'local>(_env: &Env<'local>) -> JniResult<RegistryKey> {
        Ok(DefaultRegistryKey::Block.into())
    }
}
