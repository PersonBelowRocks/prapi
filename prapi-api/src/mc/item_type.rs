use std::num::NonZeroU32;

use crate::{
    mc::{
        BlockType,
        registry::{DefaultRegistryKey, Registered, RegistryKey},
    },
    native_utils::JNativeUtils,
};

use super::{JBlockType, JKeyed};
use bitflags::bitflags;
use jni::{Env, bind_java_type, refs::Reference};
use prapi_core::{
    FromJava,
    error::{JniError, JniResult},
};

bind_java_type! {
    pub JItemType => org.bukkit.inventory.ItemType,

    type_map = {
        JKeyed => net.kyori.adventure.key.Keyed,
        JBlockType => org.bukkit.block.BlockType,
    },

    is_instance_of = {
        keyed: JKeyed
    },

    methods = {
        fn native_get_block_type {
            sig = () -> JBlockType,
            name = "getBlockType",
            non_null = true
        },

        fn native_has_block_type {
            sig = () -> jboolean,
            name = "hasBlockType",
        }
    }
}

bitflags! {
    #[derive(Copy, Clone, Debug)]
    pub struct ItemTypeFlags: u8 {
        // bitshifts must match java side
        const EDIBLE = 1;
        const RECORD = 1 << 1;
        const FUEL = 1 << 2;
        const COMPOSTABLE = 1 << 3;
        const BLOCK_TYPE = 1 << 4;
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, strum::FromRepr)]
pub enum ItemRarity {
    Common = 0,
    Uncommon = 1,
    Rare = 2,
    Epic = 3,
    Unknown = 4,
}

pub struct ItemType<'frame> {
    object: JItemType<'frame>,
    pub flags: ItemTypeFlags,
    pub max_stack_size: u32,
    pub max_durability: u16,
    pub burn_duration: Option<NonZeroU32>,
    pub compost_chance: Option<f32>,
    pub rarity: Option<ItemRarity>,
}

impl<'frame> ItemType<'frame> {
    pub fn block_type(&self, env: &mut Env<'frame>) -> JniResult<Option<BlockType<'frame>>> {
        if !self.object.native_has_block_type(env)? {
            return Ok(None);
        }

        let java_block_type = self.object.native_get_block_type(env)?;
        BlockType::from_java(env, java_block_type).map(Some)
    }
}

impl<'frame> FromJava<'frame, JItemType<'frame>> for ItemType<'frame> {
    type Error = JniError;

    fn from_java(env: &mut Env<'frame>, item_type: JItemType<'frame>) -> Result<Self, Self::Error> {
        env.with_local_frame(1, |env| {
            let mut values = [0; 7];
            let src_values = JNativeUtils::item_type_values(env, &item_type)?;
            src_values.get_region(env, 0, &mut values)?;
            // ensure order matches java side
            let [
                max_stack_size,
                max_durability,
                burn_duration,
                is_compostable,
                compost_chance_bits,
                rarity_number,
                flags,
            ] = values;

            let burn_duration = u32::try_from(burn_duration).ok().and_then(NonZeroU32::new);

            let compost_chance = if is_compostable != 0 {
                Some(f32::from_bits(compost_chance_bits as u32))
            } else {
                None
            };

            let rarity = match rarity_number {
                n @ 0..=3 => Some(
                    ItemRarity::from_repr(n as usize)
                        .expect("discriminants in range 0..=3 are valid"),
                ),
                -1 => None::<ItemRarity>,
                -2 => Some(ItemRarity::Unknown),
                _ => return Err(JniError::IndexOutOfBounds),
            };

            Ok(Self {
                object: item_type,
                flags: ItemTypeFlags::from_bits_truncate(flags as _),
                max_stack_size: max_stack_size as _,
                max_durability: max_durability as _,
                burn_duration,
                compost_chance,
                rarity,
            })
        })
    }
}

impl<'frame> Registered<'frame> for ItemType<'frame> {
    type JavaType = JItemType<'frame>;

    fn registry_key<'local>(_env: &Env<'local>) -> JniResult<RegistryKey> {
        Ok(DefaultRegistryKey::Item.into())
    }
}
