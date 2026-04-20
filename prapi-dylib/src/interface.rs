use jni::{
    EnvUnowned, errors::Result as JniResult, errors::ThrowRuntimeExAndDefault, jni_mangle,
    objects::JObject,
};

use crate::{
    init::{disable, enable},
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
