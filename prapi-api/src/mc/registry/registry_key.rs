use std::sync::Arc;

use jni::{Env, bind_java_type, refs::Global};
use prapi_core::error::JniResult;

bind_java_type! {
    pub JRegistryKey => io.papermc.paper.registry.RegistryKey,

    fields = {
        // Built-in
        #[allow(non_snake_case)] static GAME_EVENT: JRegistryKey,
        #[allow(non_snake_case)] static STRUCTURE_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static MOB_EFFECT: JRegistryKey,
        #[allow(non_snake_case)] static BLOCK: JRegistryKey,
        #[allow(non_snake_case)] static ITEM: JRegistryKey,
        #[allow(non_snake_case)] static VILLAGER_PROFESSION: JRegistryKey,
        #[allow(non_snake_case)] static VILLAGER_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static MAP_DECORATION_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static MENU: JRegistryKey,
        #[allow(non_snake_case)] static ATTRIBUTE: JRegistryKey,
        #[allow(non_snake_case)] static FLUID: JRegistryKey,
        #[allow(non_snake_case)] static SOUND_EVENT: JRegistryKey,
        #[allow(non_snake_case)] static DATA_COMPONENT_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static GAME_RULE: JRegistryKey,

        // Data-driven
        #[allow(non_snake_case)] static BIOME: JRegistryKey,
        #[allow(non_snake_case)] static STRUCTURE: JRegistryKey,
        #[allow(non_snake_case)] static TRIM_MATERIAL: JRegistryKey,
        #[allow(non_snake_case)] static TRIM_PATTERN: JRegistryKey,
        #[allow(non_snake_case)] static DAMAGE_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static WOLF_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static WOLF_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static ENCHANTMENT: JRegistryKey,
        #[allow(non_snake_case)] static JUKEBOX_SONG: JRegistryKey,
        #[allow(non_snake_case)] static BANNER_PATTERN: JRegistryKey,
        #[allow(non_snake_case)] static PAINTING_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static INSTRUMENT: JRegistryKey,
        #[allow(non_snake_case)] static CAT_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static CAT_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static FROG_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static CHICKEN_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static CHICKEN_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static COW_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static COW_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static PIG_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static PIG_SOUND_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static ZOMBIE_NAUTILUS_VARIANT: JRegistryKey,
        #[allow(non_snake_case)] static DIALOG: JRegistryKey,

        // API-only
        #[allow(non_snake_case)] static ENTITY_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static PARTICLE_TYPE: JRegistryKey,
        #[allow(non_snake_case)] static POTION: JRegistryKey,
        #[allow(non_snake_case)] static MEMORY_MODULE_TYPE: JRegistryKey,
    }
}

#[derive(Debug, Clone)]
pub struct CustomRegistryKey(Arc<Global<JRegistryKey<'static>>>);

#[non_exhaustive]
#[derive(Clone, strum::EnumDiscriminants, Debug)]
#[strum_discriminants(name(RegistryKeyType))]
#[strum_discriminants(derive(strum::VariantArray))]
pub enum RegistryKey {
    Custom(CustomRegistryKey),
    GameEvent,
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

impl RegistryKeyType {
    pub(crate) fn cache_index(self) -> Option<usize> {
        match self {
            Self::Custom => None,
            def => Some((def as usize) - 1),
        }
    }

    /// Get the static [`JRegistryKey`] Java object for this registry key.
    /// Returns [`None`] if this key is custom ([`RegistryKey::Custom`]).
    pub(crate) fn get_static_jregistry_key<'local>(
        self,
        env: &mut Env<'local>,
    ) -> JniResult<Option<JRegistryKey<'local>>> {
        let key = match self {
            Self::Custom => return Ok(None),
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

        Ok(Some(key))
    }
}
