use jni::bind_java_type;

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
