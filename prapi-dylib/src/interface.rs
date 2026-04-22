use jni::{
    EnvUnowned,
    errors::{Result as JniResult, ThrowRuntimeExAndDefault},
    jni_mangle,
    objects::JObject,
    sys::jlong,
};

use crate::{
    init::{disable, enable},
    listener::{JEvent, LISTENER_MANAGER, ListenerDispatchError, ListenerId},
    plugin::JPlugin,
};

/// Called when the plugin is enabled.
#[jni_mangle("lgbt.purrson.prapi.Prapi", "onNativeEnable")]
pub fn on_enable<'local>(mut unowned_env: EnvUnowned<'local>, plugin: JObject<'local>) {
    unowned_env
        .with_env(|env| -> JniResult<_> {
            let jplugin = env.cast_local::<JPlugin>(plugin)?;
            enable(env, jplugin)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// Called when the plugin is disabled.
#[jni_mangle("lgbt.purrson.prapi.Prapi", "onNativeDisable")]
pub fn on_disable<'local>(mut unowned_env: EnvUnowned<'local>, plugin: JObject<'local>) {
    unowned_env
        .with_env(|env| -> JniResult<_> {
            let jplugin = env.cast_local::<JPlugin>(plugin)?;
            disable(env, jplugin)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

#[jni_mangle("lgbt.purrson.prapi.Prapi", "dispatchEvent")]
pub fn dispatch_event<'local>(
    mut unowned_env: EnvUnowned<'local>,
    plugin: JPlugin<'local>,
    native_callback_id: jlong,
    event: JEvent<'local>,
) {
    unowned_env
        .with_env(|env| -> JniResult<_> {
            let callback_id = ListenerId(native_callback_id);
            if let Err(error) = LISTENER_MANAGER.dispatch(env, &plugin, callback_id, event) {
                match error {
                    ListenerDispatchError::Jni(jni_error) => return Err(jni_error),
                    other_error => {
                        let logger = plugin.get_logger(env)?;
                        let msg =
                            env.new_string(format!("failed to dispatch event: {other_error}"))?;
                        logger.warning(env, msg)?;
                    }
                }
            }

            Ok(())
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}
