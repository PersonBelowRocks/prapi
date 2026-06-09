use crate::java::JEnum;
use jni::{Env, bind_java_type};
use prapi_core::{FromJava, IntoJava, error::JniError};
use strum::VariantArray;
use terrors::OneOf;
use thiserror::Error;

bind_java_type! {
    pub JStatisticType => org.bukkit.Statistic::Type,

    type_map = {
        JEnum => java.lang.Enum,
    },

    is_instance_of = {
        java_enum: JEnum,
    },

    fields = {
        #[allow(non_snake_case)] static UNTYPED: JStatisticType,
        #[allow(non_snake_case)] static ITEM: JStatisticType,
        #[allow(non_snake_case)] static BLOCK: JStatisticType,
        #[allow(non_snake_case)] static ENTITY: JStatisticType,
    }
}

bind_java_type! {
    pub JStatistic => org.bukkit.Statistic,

    type_map = {
        JEnum => java.lang.Enum,
    },

    is_instance_of = {
        java_enum: JEnum,
    },

    fields = {
        // untyped
        #[allow(non_snake_case)] static ANIMALS_BRED: JStatistic,
        #[allow(non_snake_case)] static AVIATE_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static BELL_RING: JStatistic,
        #[allow(non_snake_case)] static BOAT_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static ARMOR_CLEANED: JStatistic,
        #[allow(non_snake_case)] static BANNER_CLEANED: JStatistic,
        #[allow(non_snake_case)] static CLEAN_SHULKER_BOX: JStatistic,
        #[allow(non_snake_case)] static CLIMB_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static CROUCH_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static DAMAGE_ABSORBED: JStatistic,
        #[allow(non_snake_case)] static DAMAGE_BLOCKED_BY_SHIELD: JStatistic,
        #[allow(non_snake_case)] static DAMAGE_DEALT: JStatistic,
        #[allow(non_snake_case)] static DAMAGE_DEALT_ABSORBED: JStatistic,
        #[allow(non_snake_case)] static DAMAGE_DEALT_RESISTED: JStatistic,
        #[allow(non_snake_case)] static DAMAGE_RESISTED: JStatistic,
        #[allow(non_snake_case)] static DAMAGE_TAKEN: JStatistic,
        #[allow(non_snake_case)] static DEATHS: JStatistic,
        #[allow(non_snake_case)] static DROP_COUNT: JStatistic,
        #[allow(non_snake_case)] static CAKE_SLICES_EATEN: JStatistic,
        #[allow(non_snake_case)] static ITEM_ENCHANTED: JStatistic,
        #[allow(non_snake_case)] static FALL_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static CAULDRON_FILLED: JStatistic,
        #[allow(non_snake_case)] static FISH_CAUGHT: JStatistic,
        #[allow(non_snake_case)] static FLY_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static HAPPY_GHAST_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static HORSE_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static DISPENSER_INSPECTED: JStatistic,
        #[allow(non_snake_case)] static DROPPER_INSPECTED: JStatistic,
        #[allow(non_snake_case)] static HOPPER_INSPECTED: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_ANVIL: JStatistic,
        #[allow(non_snake_case)] static BEACON_INTERACTION: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_BLAST_FURNACE: JStatistic,
        #[allow(non_snake_case)] static BREWINGSTAND_INTERACTION: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_CAMPFIRE: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_CARTOGRAPHY_TABLE: JStatistic,
        #[allow(non_snake_case)] static CRAFTING_TABLE_INTERACTION: JStatistic,
        #[allow(non_snake_case)] static FURNACE_INTERACTION: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_GRINDSTONE: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_LECTERN: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_LOOM: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_SMITHING_TABLE: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_SMOKER: JStatistic,
        #[allow(non_snake_case)] static INTERACT_WITH_STONECUTTER: JStatistic,
        #[allow(non_snake_case)] static JUMP: JStatistic,
        #[allow(non_snake_case)] static LEAVE_GAME: JStatistic,
        #[allow(non_snake_case)] static MINECART_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static MOB_KILLS: JStatistic,
        #[allow(non_snake_case)] static NAUTILUS_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static OPEN_BARREL: JStatistic,
        #[allow(non_snake_case)] static CHEST_OPENED: JStatistic,
        #[allow(non_snake_case)] static ENDERCHEST_OPENED: JStatistic,
        #[allow(non_snake_case)] static SHULKER_BOX_OPENED: JStatistic,
        #[allow(non_snake_case)] static PIG_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static NOTEBLOCK_PLAYED: JStatistic,
        #[allow(non_snake_case)] static RECORD_PLAYED: JStatistic,
        #[allow(non_snake_case)] static PLAY_ONE_MINUTE: JStatistic,
        #[allow(non_snake_case)] static PLAYER_KILLS: JStatistic,
        #[allow(non_snake_case)] static FLOWER_POTTED: JStatistic,
        #[allow(non_snake_case)] static RAID_TRIGGER: JStatistic,
        #[allow(non_snake_case)] static RAID_WIN: JStatistic,
        #[allow(non_snake_case)] static SLEEP_IN_BED: JStatistic,
        #[allow(non_snake_case)] static SNEAK_TIME: JStatistic,
        #[allow(non_snake_case)] static SPRINT_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static STRIDER_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static SWIM_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static TALKED_TO_VILLAGER: JStatistic,
        #[allow(non_snake_case)] static TARGET_HIT: JStatistic,
        #[allow(non_snake_case)] static TIME_SINCE_DEATH: JStatistic,
        #[allow(non_snake_case)] static TIME_SINCE_REST: JStatistic,
        #[allow(non_snake_case)] static TOTAL_WORLD_TIME: JStatistic,
        #[allow(non_snake_case)] static TRADED_WITH_VILLAGER: JStatistic,
        #[allow(non_snake_case)] static TRAPPED_CHEST_TRIGGERED: JStatistic,
        #[allow(non_snake_case)] static NOTEBLOCK_TUNED: JStatistic,
        #[allow(non_snake_case)] static CAULDRON_USED: JStatistic,
        #[allow(non_snake_case)] static WALK_ON_WATER_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static WALK_ONE_CM: JStatistic,
        #[allow(non_snake_case)] static WALK_UNDER_WATER_ONE_CM: JStatistic,
        // typed
        #[allow(non_snake_case)] static BREAK_ITEM: JStatistic,
        #[allow(non_snake_case)] static CRAFT_ITEM: JStatistic,
        #[allow(non_snake_case)] static DROP: JStatistic,
        #[allow(non_snake_case)] static KILL_ENTITY: JStatistic,
        #[allow(non_snake_case)] static ENTITY_KILLED_BY: JStatistic,
        #[allow(non_snake_case)] static MINE_BLOCK: JStatistic,
        #[allow(non_snake_case)] static PICKUP: JStatistic,
        #[allow(non_snake_case)] static USE_ITEM: JStatistic
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, strum::FromRepr, strum::VariantArray)]
pub enum StatisticType {
    Untyped = 0,
    Item = 1,
    Block = 2,
    Entity = 3,
}

#[derive(Error, Debug, Clone)]
#[error("invalid java enum ordinal {0} is not one of {types:?}", types = StatisticType::VARIANTS)]
pub struct InvalidStatisticType(pub i32);

impl<'frame> FromJava<'frame, JStatisticType<'frame>> for StatisticType {
    type Error = OneOf<(JniError, InvalidStatisticType)>;

    fn from_java(
        env: &mut Env<'frame>,
        value: JStatisticType<'frame>,
    ) -> Result<Self, Self::Error> {
        let int_ordinal = value.as_java_enum().ordinal(env).map_err(OneOf::new)?;

        let ordinal = usize::try_from(int_ordinal)
            .map_err(|_| InvalidStatisticType(int_ordinal))
            .map_err(OneOf::new)?;

        Self::from_repr(ordinal)
            .ok_or(InvalidStatisticType(int_ordinal))
            .map_err(OneOf::new)
    }
}

impl<'frame> IntoJava<'frame, JStatisticType<'frame>> for StatisticType {
    type Error = JniError;

    fn into_java(self, env: &mut Env<'frame>) -> Result<JStatisticType<'frame>, Self::Error> {
        Ok(match self {
            Self::Untyped => JStatisticType::UNTYPED(env)?,
            Self::Item => JStatisticType::ITEM(env)?,
            Self::Block => JStatisticType::BLOCK(env)?,
            Self::Entity => JStatisticType::ENTITY(env)?,
        })
    }
}
