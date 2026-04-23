use crate::player::JPlayer;
use jni::bind_java_type;

bind_java_type! { pub JEvent => org.bukkit.event.Event }
bind_java_type! {
    pub JPlayerEvent => org.bukkit.event.player.PlayerEvent,
    type_map = {
        JEvent => org.bukkit.event.Event,
        JPlayer => org.bukkit.entity.Player,
    },

    is_instance_of = {
        bukkit_event: JEvent
    },

    methods = {
        fn get_player() -> JPlayer
    }
}

bind_java_type! {
    pub JPlayerJoinEvent => org.bukkit.event.player.PlayerJoinEvent,

    type_map = {
        JEvent => org.bukkit.event.Event,
        JPlayerEvent => org.bukkit.event.player.PlayerEvent
    },

    is_instance_of = {
        bukkit_event: JEvent,
        player_event: JPlayerEvent,
    }
}

bind_java_type! {
    pub JPlayerQuitEvent => org.bukkit.event.player.PlayerQuitEvent,

    type_map = {
        JEvent => org.bukkit.event.Event,
        JPlayerEvent => org.bukkit.event.player.PlayerEvent
    },

    is_instance_of = {
        bukkit_event: JEvent,
        player_event: JPlayerEvent,
    }
}
