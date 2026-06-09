use jni::{Env, refs::Reference, vm::JavaVM};
use prapi_core::error::{JniError, JniResult};
use thiserror::Error;

use crate::mc::registry::CachedRegistryAccess;

pub struct Prapi {
    jvm: JavaVM,
}

impl Prapi {
    pub(crate) fn initialize<'local>(env: &mut Env<'local>) -> JniResult<Self> {
        Ok(Self {
            jvm: env.get_java_vm()?,
        })
    }

    pub fn run<T, E>(
        &self,
        f: impl for<'local> FnOnce(&mut Env<'local>) -> Result<T, E>,
    ) -> Result<T, PrapiRunErr<E>>
    where
        E: std::fmt::Debug + std::error::Error,
    {
        self.jvm
            .attach_current_thread(|env| f(env).map_err(PrapiRunErr::Callback))
    }
}

#[derive(Debug, Error)]
pub enum PrapiRunErr<E: std::fmt::Debug + std::error::Error> {
    #[error("callback error: {0}")]
    Callback(E),
    #[error("PRAPI JNI error: {0}")]
    PrapiJni(#[from] JniError),
}

pub struct Context<'ctx> {
    registry_access: &'ctx CachedRegistryAccess,
}

impl<'ctx> Context<'ctx> {
    pub fn registry_access(&self) -> &'ctx CachedRegistryAccess {
        &self.registry_access
    }
}
