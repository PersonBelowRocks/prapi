use jni::bind_java_type;

bind_java_type! {
    pub JRegistryAccess => io.papermc.paper.registry.RegistryAccess,

    methods = {
        static fn registry_access() -> JRegistryAccess
    }
}
