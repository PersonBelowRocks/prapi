use chrono::{DateTime, Utc};
use jni::{Env, bind_java_type};
use prapi_core::{
    FromJava,
    error::{InvalidTimestampError, JniError, JniResult},
};
use terrors::OneOf;

use crate::{
    ms_timestamp_or_zero_getter, nullable_getter, nullable_string_getter, org::bukkit::Location,
    uuid_getter,
};

bind_java_type! {
    pub JOfflinePlayer => org.bukkit.OfflinePlayer,

    type_map = {
        crate::java::JUuid => java.util.UUID,
        super::JPlayer => org.bukkit.entity.Player,
        super::JLocation => org.bukkit.Location,
    },

    methods {
        fn is_online() -> jboolean,
        fn is_connected() -> jboolean,
        fn is_banned() -> jboolean,
        fn is_whitelisted() -> jboolean,
        fn set_whitelisted(value: jboolean),
        fn has_played_before() -> jboolean,

        priv fn native_get_name {
            sig = () -> JString,
            name = "getName",
            non_null = false
        },
        priv fn native_get_uuid {
            sig = () -> crate::java::JUuid,
            name = "getUniqueId",
            non_null = true
        },
        priv fn native_get_online_player {
            sig = () -> super::JPlayer,
            name = "getPlayer",
            non_null = false
        },
        priv fn native_get_first_played {
            sig = () -> jlong,
            name = "getFirstPlayed",
        },
        priv fn native_get_last_login {
            sig = () -> jlong,
            name = "getLastLogin",
        },
        priv fn native_get_last_seen {
            sig = () -> jlong,
            name = "getLastSeen",
        },
        priv fn native_get_respawn_location {
            sig = (load_and_validate: jboolean) -> super::JLocation,
            name = "getRespawnLocation",
            non_null = false
        }

        // TODO: statistics
    }
}

impl<'local> JOfflinePlayer<'local> {
    nullable_string_getter!(get_name);
    uuid_getter!(get_uuid);
    nullable_getter!('local, super::JPlayer<'local>, get_online_player);

    ms_timestamp_or_zero_getter!(get_first_played);
    ms_timestamp_or_zero_getter!(get_last_login);

    pub fn last_seen(
        &self,
        env: &mut Env<'local>,
    ) -> Result<Option<LastSeen>, OneOf<(JniError, InvalidTimestampError)>> {
        let millis = self.native_get_last_seen(env).map_err(OneOf::new)?;

        if millis == 0 {
            return Ok(None);
        }

        let datetime = DateTime::from_timestamp_millis(millis)
            .ok_or_else(|| OneOf::new(InvalidTimestampError(millis)))?;

        let last_seen = if self.is_online(env).map_err(OneOf::new)? {
            LastSeen::CurrentlyOnline(datetime)
        } else {
            LastSeen::At(datetime)
        };

        Ok(Some(last_seen))
    }

    fn respawn_location_or_none(
        &self,
        env: &mut Env<'local>,
        load_and_validate: bool,
    ) -> JniResult<Option<Location<'local>>> {
        let jlocation = self.native_get_respawn_location(env, load_and_validate)?;
        if jlocation.is_null() {
            return Ok(None);
        }

        Ok(Some(Location::from_java(env, jlocation)?))
    }

    pub fn get_respawn_location(
        &self,
        env: &mut Env<'local>,
    ) -> JniResult<Option<Location<'local>>> {
        self.respawn_location_or_none(env, false)
    }

    pub fn get_and_validate_respawn_location(
        &self,
        env: &mut Env<'local>,
    ) -> JniResult<Option<Location<'local>>> {
        self.respawn_location_or_none(env, true)
    }
}

/// When a player was seen online.
#[derive(Debug, Copy, Clone)]
pub enum LastSeen {
    /// The player is currently online, the included [`DateTime`] is the time the check was performed.
    CurrentlyOnline(DateTime<Utc>),
    /// The player is not currently online, and the included [`DateTime`] is the time they were last seen.
    At(DateTime<Utc>),
}

impl LastSeen {
    pub fn at_or_current(self) -> DateTime<Utc> {
        match self {
            Self::CurrentlyOnline(dt) => dt,
            Self::At(dt) => dt,
        }
    }
}
