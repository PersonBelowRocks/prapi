use jni::bind_java_type;

bind_java_type! {
    pub JPlayer => org.bukkit.entity.Player,

    type_map = {
        super::JOfflinePlayer => org.bukkit.OfflinePlayer,
    },

    is_instance_of = {
        offline_player: super::JOfflinePlayer
    },

    methods = {
        fn get_name() -> JString
    }
}
