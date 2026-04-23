use chrono::{DateTime, Utc};
use jni::{Env, bind_java_type};
use terrors::OneOf;
use uuid::Uuid;

use crate::{
    conversion::FromJava,
    error::{InvalidTimestampError, JniError, JniResult},
};

macro_rules! nullable_string_getter {
    ($java_getter:ident, $rust_getter:ident) => {
        pub fn $rust_getter(&self, env: &mut jni::Env) -> crate::error::JniResult<Option<String>> {
            let name = self.$java_getter(env)?;
            if name.is_null() {
                return Ok(None);
            } else {
                return Ok(Some(name.to_string()));
            }
        }
    };
}

macro_rules! uuid_getter {
    ($java_getter:ident, $rust_getter:ident) => {
        pub fn $rust_getter(&self, env: &mut jni::Env) -> crate::error::JniResult<Uuid> {
            let java_uuid: JUuid = self.$java_getter(env)?;
            java_uuid.to_rust_uuid(env)
        }
    };
}

macro_rules! impl_nullable_getter {
    ($t:ident, $out:ident, $java_getter:ident, $rust_getter:ident) => {
        impl<'local> $t<'local> {
            pub fn $rust_getter(
                &self,
                env: &mut jni::Env<'local>,
            ) -> crate::error::JniResult<Option<$out<'local>>> {
                let obj: $out = self.$java_getter(env)?;
                if obj.is_null() {
                    return Ok(None);
                } else {
                    return Ok(Some(obj));
                }
            }
        }
    };
}

macro_rules! nullable_getter {
    ($out:ident, $java_getter:ident, $rust_getter:ident) => {
        pub fn $rust_getter(
            &self,
            env: &mut jni::Env<'local>,
        ) -> crate::error::JniResult<Option<$out<'local>>> {
            let obj: $out = self.$java_getter(env)?;
            if obj.is_null() {
                return Ok(None);
            } else {
                return Ok(Some(obj));
            }
        }
    };
}

/// Implement a getter that converts a millisecond timestamp from Java to a Rust UTC [`DateTime`], or [`None`] if the timestamp from Java is 0.
/// This is seemingly a common pattern in the Bukkit API, so this helper macro should let us reduce our boilerplate footprint.
macro_rules! ms_timestamp_or_zero_getter {
    ($java_getter:ident, $rust_getter:ident) => {
        pub fn $rust_getter(
            &self,
            env: &mut jni::Env<'local>,
        ) -> Result<
            Option<chrono::DateTime<Utc>>,
            terrors::OneOf<(crate::error::JniError, crate::error::InvalidTimestampError)>,
        > {
            let millis = self.$java_getter(env).map_err(terrors::OneOf::new)?;
            // A lot of the timestamp stuff in the Bukkit API has the following behaviour:
            // "If the player has never played before, this will return 0. Otherwise,
            // it will be the amount of milliseconds since midnight, January 1, 1970 UTC."
            // (taken from `OfflinePlayer#getFirstPlayed` javadocs)
            //
            // Therefore we return None if this is 0, since that's more correct than returning just 0.
            if millis == 0 {
                return Ok(None);
            }

            let datetime = chrono::DateTime::from_timestamp_millis(millis)
                .ok_or_else(|| terrors::OneOf::new(crate::error::InvalidTimestampError(millis)))?;
            Ok(Some(datetime))
        }
    };
}

bind_java_type! {
    pub JUuid => java.util.UUID,

    methods {
        fn get_least_significant_bits() -> jlong,
        fn get_most_significant_bits() -> jlong,
    }
}

impl<'local> JUuid<'local> {
    #[inline]
    pub fn to_rust_uuid(&self, env: &Env) -> JniResult<Uuid> {
        let low = u64::from_ne_bytes(self.get_least_significant_bits(env)?.to_ne_bytes());
        let high = u64::from_ne_bytes(self.get_most_significant_bits(env)?.to_ne_bytes());

        Ok(Uuid::from_u64_pair(high, low))
    }
}

bind_java_type! {
    pub JWorld => org.bukkit.World
}

bind_java_type! {
    pub JLocation => org.bukkit.Location,

    type_map = {
        JWorld => org.bukkit.World,
    },

    methods = {
        priv fn native_get_world {
            sig = () -> JWorld,
            name = "getWorld",
            non_null = false,
        },
        fn get_x() -> jdouble,
        fn get_y() -> jdouble,
        fn get_z() -> jdouble,
        fn get_pitch() -> jfloat,
        fn get_yaw() -> jfloat,
    }
}

impl_nullable_getter!(JLocation, JWorld, native_get_world, get_world);

impl<'local> FromJava<'local, JLocation<'local>> for Location<'local> {
    type Error = JniError;

    fn from_java(env: &mut Env<'local>, value: JLocation<'local>) -> Result<Self, Self::Error> {
        let pos = na::vector![value.get_x(env)?, value.get_y(env)?, value.get_z(env)?,];

        Ok(Location {
            world: value.get_world(env)?,
            pos,
            pitch: value.get_pitch(env)?,
            yaw: value.get_yaw(env)?,
        })
    }
}

/// A Rust-friendly version of `org.bukkit.Location`.
pub struct Location<'local> {
    pub world: Option<JWorld<'local>>,
    pub pos: na::Vector3<f64>,
    pub pitch: f32,
    pub yaw: f32,
}

bind_java_type! {
    pub JOfflinePlayer => org.bukkit.OfflinePlayer,

    type_map = {
        JUuid => java.util.UUID,
        JPlayer => org.bukkit.entity.Player,
        JLocation => org.bukkit.Location,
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
        priv fn native_get_unique_id {
            sig = () -> JUuid,
            name = "getUniqueId",
            non_null = true
        },
        priv fn native_get_player {
            sig = () -> JPlayer,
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
            sig = (load_and_validate: jboolean) -> JLocation,
            name = "getRespawnLocation",
            non_null = false
        }

        // TODO: statistics
    }
}

impl<'local> JOfflinePlayer<'local> {
    nullable_string_getter!(native_get_name, get_name);
    uuid_getter!(native_get_unique_id, get_uuid);
    nullable_getter!(JPlayer, native_get_player, get_online_player);

    ms_timestamp_or_zero_getter!(native_get_first_played, first_played);
    ms_timestamp_or_zero_getter!(native_get_last_login, last_login);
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

// special handling for when the player was last seen so we can better indicate that they're currently online
impl<'local> JOfflinePlayer<'local> {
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

bind_java_type! {
    pub JPlayer => org.bukkit.entity.Player,

    type_map = {
        JOfflinePlayer => org.bukkit.OfflinePlayer,
    },

    is_instance_of = {
        offline_player: JOfflinePlayer
    },

    methods = {
        fn get_name() -> JString
    }
}
