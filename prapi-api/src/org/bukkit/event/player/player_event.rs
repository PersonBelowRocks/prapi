use jni::bind_java_type;

use crate::org::bukkit::{JPlayer, event::JEvent};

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
