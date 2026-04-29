use std::cell::RefCell;

use jni::{
    Env, EnvUnowned,
    errors::{Error as JniError, Result as JniResult, ThrowRuntimeExAndDefault},
    jni_mangle, jni_str,
    refs::Reference,
    strings::JNIString,
    sys::jlong,
};
use prapi_api::org::bukkit::{event::JEvent, plugin::JPlugin};

use crate::{
    init::{disable, enable},
    listener::{
        LISTENER_MANAGER, ListenerCreationError, ListenerDescriptor, ListenerDispatchError,
        ListenerId, ListenerRegistrationError,
    },
    logger::{LoggerInitError, init_logger},
};

pub struct Prapi<'env, 'local> {
    env: RefCell<&'env mut Env<'local>>,
    plugin: JPlugin<'local>,
}

impl<'env, 'local> Prapi<'env, 'local> {
    fn from_env_and_plugin(env: &'env mut Env<'local>, plugin: JPlugin<'local>) -> JniResult<Self> {
        Ok(Prapi {
            env: RefCell::new(env),
            plugin: plugin,
        })
    }

    pub(crate) fn init_logger(&self) -> Result<(), LoggerInitError> {
        let mut env = self.env.borrow_mut();
        init_logger(*env, &self.plugin)
    }

    pub fn create_listener<N: AsRef<str>, E: Reference + 'static>(
        &self,
        descriptor: ListenerDescriptor<N, E>,
    ) -> Result<(), ListenerCreationError> {
        let mut env = self.env.borrow_mut();
        LISTENER_MANAGER.create_listener(*env, descriptor)
    }

    pub fn register_listeners(&self) -> Result<(), ListenerRegistrationError> {
        let mut env = self.env.borrow_mut();
        LISTENER_MANAGER.register(*env, &self.plugin)
    }
}

/// Called when the plugin is enabled.
#[jni_mangle("lgbt.purrson.prapi.Prapi", "onNativeEnable")]
pub fn on_enable<'local>(mut unowned_env: EnvUnowned<'local>, plugin: JPlugin<'local>) {
    unowned_env
        .with_env(|env| -> JniResult<_> {
            let plugin_copy = env.new_local_ref(&plugin)?;
            let prapi = Prapi::from_env_and_plugin(env, plugin_copy)?;

            if let Err(error) = enable(prapi) {
                let msg = JNIString::new(format!("error enabling native plugin: {error}"));
                env.throw_new(jni_str!("java/lang/RuntimeException"), msg)?;
                return Err(JniError::JavaException);
            }

            Ok(())
        })
        .resolve::<ThrowRuntimeExAndDefault>()
}

/// Called when the plugin is disabled.
#[jni_mangle("lgbt.purrson.prapi.Prapi", "onNativeDisable")]
pub fn on_disable<'local>(mut unowned_env: EnvUnowned<'local>, plugin: JPlugin<'local>) {
    unowned_env
        .with_env(|env| -> JniResult<_> {
            let plugin_copy = env.new_local_ref(&plugin)?;
            let prapi = Prapi::from_env_and_plugin(env, plugin_copy)?;

            if let Err(error) = disable(prapi) {
                let msg = JNIString::new(format!("error disabling native plugin: {error}"));
                env.throw_new(jni_str!("java/lang/RuntimeException"), msg)?;
                return Err(JniError::JavaException);
            }

            Ok(())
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
