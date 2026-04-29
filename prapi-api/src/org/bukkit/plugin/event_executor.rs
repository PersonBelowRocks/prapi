use super::super::event::{JEvent, JListener};
use crate::java::JMethod;
use jni::bind_java_type;

bind_java_type! {
    pub JEventExecutor => org.bukkit.plugin.EventExecutor,

    type_map {
        JListener => org.bukkit.event.Listener,
        JEvent => org.bukkit.event.Event,
        JMethod => java.lang.reflect.Method,
    },

    methods = {
        fn execute(listener: JListener, event: JEvent),

        static fn create(method: JMethod, event_class: JClass) -> JEventExecutor
    }
}
