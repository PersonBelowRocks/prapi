use jni::{Env, bind_java_type};
use prapi_core::{FromJava, error::JniError};

use crate::nullable_getter;

bind_java_type! {
    pub JLocation => org.bukkit.Location,

    type_map = {
        super::JWorld => org.bukkit.World,
    },

    methods = {
        priv fn native_get_world {
            sig = () -> super::JWorld,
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

impl<'frame> JLocation<'frame> {
    nullable_getter!('frame, crate::mc::JWorld<'frame>, get_world);
}

impl<'frame> FromJava<'frame, JLocation<'frame>> for Location<'frame> {
    type Error = JniError;

    fn from_java(env: &mut Env<'frame>, value: JLocation<'frame>) -> Result<Self, Self::Error> {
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
    pub world: Option<super::JWorld<'local>>,
    pub pos: na::Vector3<f64>,
    pub pitch: f32,
    pub yaw: f32,
}
