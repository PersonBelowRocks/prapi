use jni::bind_java_type;

use super::{JRegistry, JRegistryKey};

bind_java_type! {
    pub JRegistryAccess => io.papermc.paper.registry.RegistryAccess,

    type_map = {
        JRegistryKey => io.papermc.paper.registry.RegistryKey,
        JRegistry => io.papermc.paper.registry.Registry
    },

    methods = {
        static fn registry_access() -> JRegistryAccess,
        fn get_registry(key: JRegistryKey) -> JRegistry
    }
}
