use jni::bind_java_type;

bind_java_type! {
    pub JPlugin => org.bukkit.plugin.Plugin,

    type_map = {
        crate::logger::JLogger => java.util.logging.Logger,
        JServer => org.bukkit.Server,
    },

    methods {
        non_null fn get_logger() -> crate::logger::JLogger,
        non_null fn get_server() -> JServer
    }
}

bind_java_type! {
    pub JServer => org.bukkit.Server,

    type_map = {
        JPluginManager => org.bukkit.plugin.PluginManager,
    },

    methods {
        non_null fn get_plugin_manager() -> JPluginManager
    }
}

bind_java_type! {
    pub JPluginManager => org.bukkit.plugin.PluginManager,

    type_map = {
        crate::listener::JListener => org.bukkit.event.Listener,
        crate::listener::JEventPriority => org.bukkit.event.EventPriority,
        crate::listener::JEventExecutor => org.bukkit.plugin.EventExecutor,
        JPlugin => org.bukkit.plugin.Plugin,
    },

    methods {
        fn register_event(
            event: JClass,
            listener: crate::listener::JListener,
            priority: crate::listener::JEventPriority,
            executor: crate::listener::JEventExecutor,
            plugin: JPlugin,
            ignore_cancelled: jboolean
        )
    }
}
