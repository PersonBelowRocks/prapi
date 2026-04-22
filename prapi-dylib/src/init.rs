use jni::{Env, bind_java_type, errors::Result as JniResult};

use crate::{
    listener::{EventPriority, LISTENER_MANAGER, ListenerDescriptor},
    plugin::JPlugin,
};

bind_java_type! {
    pub JPlayerJoinEvent => org.bukkit.event.player.PlayerJoinEvent,

    type_map = {
        crate::listener::JEvent => org.bukkit.event.Event,
    },

    is_instance_of = {
        bukkit_event: crate::listener::JEvent
    }
}

#[inline]
pub fn enable<'local>(env: &mut Env<'local>, jplugin: JPlugin<'local>) -> JniResult<()> {
    let logger = jplugin.get_logger(env)?;

    let string = env.new_string("Hello from Rust!")?;
    logger.info(env, string)?;

    if let Err(error) = LISTENER_MANAGER.create_listener(
        env,
        ListenerDescriptor::<&str, JPlayerJoinEvent> {
            listener_name: "TestingListener",
            ignore_cancelled: false,
            priority: EventPriority::Normal,
            callback: Box::new(|ctx, _event| {
                let logger = ctx.plugin.get_logger(ctx.env)?;
                let msg = ctx.env.new_string("hello")?;
                logger.warning(ctx.env, msg)?;

                Ok(())
            }),
        },
    ) {
        // FIXME: remove this temporary panic
        dbg!(&error);
        panic!("{error}");
    }

    if let Err(error) = LISTENER_MANAGER.register(env, &jplugin) {
        // FIXME: remove this temporary panic
        dbg!(&error);
        panic!("{error}");
    }

    Ok(())
}

#[inline]
pub fn disable<'local>(env: &mut Env<'local>, jplugin: JPlugin<'local>) -> JniResult<()> {
    let logger = jplugin.get_logger(env)?;

    let string = env.new_string("Goodbye from Rust!")?;
    logger.info(env, string)?;

    Ok(())
}
