use prapi_api::org::bukkit::event::{
    EventPriority,
    player::{JPlayerJoinEvent, JPlayerQuitEvent},
};

use crate::{
    interface::Prapi,
    listener::{LISTENER_MANAGER, ListenerDescriptor},
};

#[inline]
pub fn enable<'env, 'local>(prapi: Prapi<'env, 'local>) -> anyhow::Result<()> {
    prapi.init_logger()?;

    log::info!("Hello from Rust!");

    prapi.create_listener(ListenerDescriptor::<_, JPlayerJoinEvent> {
        listener_name: "TestingJoinListener",
        ignore_cancelled: false,
        priority: EventPriority::Normal,
        callback: Box::new(|ctx, event| {
            let player_name = event
                .as_player_event()
                .get_player(ctx.env)?
                .get_name(ctx.env)?
                .to_string();

            log::info!("{player_name} joined!");

            Ok(())
        }),
    })?;

    prapi.create_listener(ListenerDescriptor::<_, JPlayerQuitEvent> {
        listener_name: "TestingQuitListener",
        ignore_cancelled: false,
        priority: EventPriority::Normal,
        callback: Box::new(|ctx, event| {
            let player_name = event
                .as_player_event()
                .get_player(ctx.env)?
                .get_name(ctx.env)?
                .to_string();

            log::info!("{player_name} left!");

            Ok(())
        }),
    })?;

    prapi.register_listeners()?;

    Ok(())
}

#[inline]
pub fn disable<'env, 'local>(_prapi: Prapi<'env, 'local>) -> anyhow::Result<()> {
    LISTENER_MANAGER.unregister()?;

    log::info!("Goodbye from Rust!");

    Ok(())
}
