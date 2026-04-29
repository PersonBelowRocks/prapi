use jni::bind_java_type;

use super::super::event::{JEventPriority, JListener};

use super::{JEventExecutor, JPlugin};

bind_java_type! {
    pub JPluginManager => org.bukkit.plugin.PluginManager,

    type_map = {
        JListener => org.bukkit.event.Listener,
        JEventPriority => org.bukkit.event.EventPriority,
        JEventExecutor => org.bukkit.plugin.EventExecutor,
        JPlugin => org.bukkit.plugin.Plugin,
    },

    methods {
        fn register_event(
            event: JClass,
            listener: JListener,
            priority: JEventPriority,
            executor: JEventExecutor,
            plugin: JPlugin,
            ignore_cancelled: jboolean
        )
    }
}
