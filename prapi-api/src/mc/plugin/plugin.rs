use jni::bind_java_type;

bind_java_type! {
    pub JPlugin => org.bukkit.plugin.Plugin,

    type_map = {
        crate::java::JLogger => java.util.logging.Logger,
        super::super::JServer => org.bukkit.Server,
    },

    methods {
        non_null fn get_logger() -> crate::java::JLogger,
        non_null fn get_server() -> super::super::JServer
    }
}
