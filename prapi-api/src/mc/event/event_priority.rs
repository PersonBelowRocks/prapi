use jni::{Env, bind_java_type};
use prapi_core::{
    FromJava, IntoJava,
    error::{JniError, JniResult},
};
use terrors::OneOf;
use thiserror::Error;

bind_java_type! {
    pub JEventPriority => org.bukkit.event.EventPriority,

    fields {
        #[allow(non_snake_case)] pub static LOWEST: JEventPriority,
        #[allow(non_snake_case)] pub static LOW: JEventPriority,
        #[allow(non_snake_case)] pub static NORMAL: JEventPriority,
        #[allow(non_snake_case)] pub static HIGH: JEventPriority,
        #[allow(non_snake_case)] pub static HIGHEST: JEventPriority,
        #[allow(non_snake_case)] pub static MONITOR: JEventPriority
    },

    methods {
        fn get_slot() -> jint,
    }
}

/// A Rust-friendly version of `org.bukkit.event.EventPriority`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum EventPriority {
    Lowest = 0,
    Low = 1,
    #[default]
    Normal = 2,
    High = 3,
    Highest = 4,
    Monitor = 5,
}

impl<'frame> IntoJava<'frame, JEventPriority<'frame>> for EventPriority {
    type Error = JniError;

    fn into_java(self, env: &mut Env<'frame>) -> Result<JEventPriority<'frame>, Self::Error> {
        match self {
            EventPriority::Lowest => JEventPriority::LOWEST(env),
            EventPriority::Low => JEventPriority::LOW(env),
            EventPriority::Normal => JEventPriority::NORMAL(env),
            EventPriority::High => JEventPriority::HIGH(env),
            EventPriority::Highest => JEventPriority::HIGHEST(env),
            EventPriority::Monitor => JEventPriority::MONITOR(env),
        }
    }
}

#[derive(Error, Debug, Clone)]
#[error("invalid event priority slot: {0}")]
pub struct InvalidEventPrioritySlot(pub i32);

impl<'frame> FromJava<'frame, JEventPriority<'frame>> for EventPriority {
    type Error = OneOf<(JniError, InvalidEventPrioritySlot)>;

    fn from_java(
        env: &mut Env<'frame>,
        value: JEventPriority<'frame>,
    ) -> Result<Self, Self::Error> {
        Ok(match value.get_slot(env).map_err(OneOf::new)? {
            0 => Self::Lowest,
            1 => Self::Low,
            2 => Self::Normal,
            3 => Self::High,
            4 => Self::Highest,
            5 => Self::Monitor,
            invalid => return Err(OneOf::new(InvalidEventPrioritySlot(invalid))),
        })
    }
}

impl<'local> JEventPriority<'local> {
    pub fn new(
        env: &mut Env<'local>,
        priority: EventPriority,
    ) -> JniResult<JEventPriority<'local>> {
        match priority {
            EventPriority::Lowest => Self::LOWEST(env),
            EventPriority::Low => Self::LOW(env),
            EventPriority::Normal => Self::NORMAL(env),
            EventPriority::High => Self::HIGH(env),
            EventPriority::Highest => Self::HIGHEST(env),
            EventPriority::Monitor => Self::MONITOR(env),
        }
    }
}
