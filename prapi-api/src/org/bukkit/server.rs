use jni::bind_java_type;

bind_java_type! {
    pub JServer => org.bukkit.Server,

    type_map = {
        super::plugin::JPluginManager => org.bukkit.plugin.PluginManager,
    },

    methods {
        non_null fn get_plugin_manager() -> super::plugin::JPluginManager
    }
}
