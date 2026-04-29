use jni::bind_java_type;

use crate::org::bukkit::event::JEvent;

bind_java_type! {
    pub JPlayerQuitEvent => org.bukkit.event.player.PlayerQuitEvent,

    type_map = {
        JEvent => org.bukkit.event.Event,
        super::JPlayerEvent => org.bukkit.event.player.PlayerEvent
    },

    is_instance_of = {
        bukkit_event: JEvent,
        player_event: super::JPlayerEvent,
    }
}
