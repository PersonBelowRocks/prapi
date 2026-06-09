use std::sync::Arc;

use jni::{
    Env, bind_java_type,
    refs::{Global, Reference},
};
use prapi_core::error::{JniError, JniResult};

use crate::mc::NamespacedKey;

bind_java_type! {
    pub JRegistryKey => io.papermc.paper.registry.RegistryKey,

    fields = {
        // Built-in
        #[allow(non_snake_case)] static non_null GAME_EVENT: JRegistryKey,
        #[allow(non_snake_case)] static non_null STRUCTURE_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static non_null MOB_EFFECT: JRegistryKey,
        #[allow(non_snake_case)] static non_null BLOCK: JRegistryKey,
        #[allow(non_snake_case)] static non_null ITEM: JRegistryKey,
        #[allow(non_snake_case)] static non_null VILLAGER_PROFESSION: JRegistryKey,
        #[allow(non_snake_case)] static non_null VILLAGER_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static non_null MAP_DECORATION_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static non_null MENU: JRegistryKey,
        #[allow(non_snake_case)] static non_null ATTRIBUTE: JRegistryKey,
        #[allow(non_snake_case)] static non_null FLUID: JRegistryKey,
        #[allow(non_snake_case)] static non_null SOUND_EVENT: JRegistryKey,
        #[allow(non_snake_case)] static non_null DATA_COMPONENT_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static non_null GAME_RULE: JRegistryKey,

        // Data-driven
        #[allow(non_snake_case)] static non_null BIOME: JRegistryKey,
        #[allow(non_snake_case)] static non_null STRUCTURE: JRegistryKey,
        #[allow(non_snake_case)] static non_null TRIM_MATERIAL: JRegistryKey,
        #[allow(non_snake_case)] static non_null TRIM_PATTERN: JRegistryKey,
        #[allow(non_snake_case)] static non_null DAMAGE_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static non_null WOLF_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null WOLF_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null ENCHANTMENT: JRegistryKey,
        #[allow(non_snake_case)] static non_null JUKEBOX_SONG: JRegistryKey,
        #[allow(non_snake_case)] static non_null BANNER_PATTERN: JRegistryKey,
        #[allow(non_snake_case)] static non_null PAINTING_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null INSTRUMENT: JRegistryKey,
        #[allow(non_snake_case)] static non_null CAT_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null CAT_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null FROG_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null CHICKEN_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null CHICKEN_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null COW_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null COW_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null PIG_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null PIG_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null ZOMBIE_NAUTILUS_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static non_null DIALOG: JRegistryKey,

        // API-only
        #[allow(non_snake_case)] static non_null ENTITY_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static non_null PARTICLE_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static non_null POTION: JRegistryKey,
        #[allow(non_snake_case)] static non_null MEMORY_MODULE_TYPE: JRegistryKey,
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct CustomRegistryKey(pub(crate) NamespacedKey);

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RegistryKey {
    Custom(CustomRegistryKey),
    Default(DefaultRegistryKey),
}

impl From<DefaultRegistryKey> for RegistryKey {
    fn from(value: DefaultRegistryKey) -> Self {
        Self::Default(value)
    }
}

impl From<CustomRegistryKey> for RegistryKey {
    fn from(value: CustomRegistryKey) -> Self {
        Self::Custom(value)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, strum::VariantArray)]
pub enum DefaultRegistryKey {
    GameEvent = 0,
    StructureType,
    MobEffect,
    Block,
    Item,
    VillagerProfession,
    VillagerType,
    MapDecorationType,
    Menu,
    Attribute,
    Fluid,
    SoundEvent,
    DataComponentType,
    GameRule,
    Biome,
    Structure,
    TrimMaterial,
    TrimPattern,
    DamageType,
    WolfVariant,
    WolfSoundVariant,
    Enchantment,
    JukeboxSong,
    BannerPattern,
    PaintingVariant,
    Instrument,
    CatVariant,
    CatSoundVariant,
    FrogVariant,
    ChickenVariant,
    ChickenSoundVariant,
    CowVariant,
    CowSoundVariant,
    PigVariant,
    PigSoundVariant,
    ZombieNautilusVariant,
    Dialog,
    EntityType,
    ParticleType,
    Potion,
    MemoryModuleType,
}

impl DefaultRegistryKey {
    pub(crate) fn cache_index(self) -> usize {
        self as usize
    }

    /// Get the static [`JRegistryKey`] Java object for this registry key.
    /// Returns [`None`] if this key is custom ([`RegistryKey::Custom`]).
    pub(crate) fn get_static_jregistry_key<'local>(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<JRegistryKey<'local>> {
        let key = match self {
            Self::GameEvent => JRegistryKey::GAME_EVENT(env),
            Self::StructureType => JRegistryKey::STRUCTURE_TYPE(env),
            Self::MobEffect => JRegistryKey::MOB_EFFECT(env),
            Self::Block => JRegistryKey::BLOCK(env),
            Self::Item => JRegistryKey::ITEM(env),
            Self::VillagerProfession => JRegistryKey::VILLAGER_PROFESSION(env),
            Self::VillagerType => JRegistryKey::VILLAGER_TYPE(env),
            Self::MapDecorationType => JRegistryKey::MAP_DECORATION_TYPE(env),
            Self::Menu => JRegistryKey::MENU(env),
            Self::Attribute => JRegistryKey::ATTRIBUTE(env),
            Self::Fluid => JRegistryKey::FLUID(env),
            Self::SoundEvent => JRegistryKey::SOUND_EVENT(env),
            Self::DataComponentType => JRegistryKey::DATA_COMPONENT_TYPE(env),
            Self::GameRule => JRegistryKey::GAME_RULE(env),
            Self::Biome => JRegistryKey::BIOME(env),
            Self::Structure => JRegistryKey::STRUCTURE(env),
            Self::TrimMaterial => JRegistryKey::TRIM_MATERIAL(env),
            Self::TrimPattern => JRegistryKey::TRIM_PATTERN(env),
            Self::DamageType => JRegistryKey::DAMAGE_TYPE(env),
            Self::WolfVariant => JRegistryKey::WOLF_VARIANT(env),
            Self::WolfSoundVariant => JRegistryKey::WOLF_SOUND_VARIANT(env),
            Self::Enchantment => JRegistryKey::ENCHANTMENT(env),
            Self::JukeboxSong => JRegistryKey::JUKEBOX_SONG(env),
            Self::BannerPattern => JRegistryKey::BANNER_PATTERN(env),
            Self::PaintingVariant => JRegistryKey::PAINTING_VARIANT(env),
            Self::Instrument => JRegistryKey::INSTRUMENT(env),
            Self::CatVariant => JRegistryKey::CAT_VARIANT(env),
            Self::CatSoundVariant => JRegistryKey::CAT_SOUND_VARIANT(env),
            Self::FrogVariant => JRegistryKey::FROG_VARIANT(env),
            Self::ChickenVariant => JRegistryKey::CHICKEN_VARIANT(env),
            Self::ChickenSoundVariant => JRegistryKey::CHICKEN_SOUND_VARIANT(env),
            Self::CowVariant => JRegistryKey::COW_VARIANT(env),
            Self::CowSoundVariant => JRegistryKey::COW_SOUND_VARIANT(env),
            Self::PigVariant => JRegistryKey::PIG_VARIANT(env),
            Self::PigSoundVariant => JRegistryKey::PIG_SOUND_VARIANT(env),
            Self::ZombieNautilusVariant => JRegistryKey::ZOMBIE_NAUTILUS_VARIANT(env),
            Self::Dialog => JRegistryKey::DIALOG(env),
            Self::EntityType => JRegistryKey::ENTITY_TYPE(env),
            Self::ParticleType => JRegistryKey::PARTICLE_TYPE(env),
            Self::Potion => JRegistryKey::POTION(env),
            Self::MemoryModuleType => JRegistryKey::MEMORY_MODULE_TYPE(env),
        }?;

        if key.is_null() {
            return Err(JniError::NullPtr("expected non-null registry key"));
        }

        Ok(key)
    }
}
