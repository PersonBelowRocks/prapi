use std::{
    marker::PhantomData,
    sync::{Arc, RwLock},
};

use indexmap::IndexMap;
use jni::{Env, bind_java_type, refs::Global};
use prapi_core::error::JniError;
use terrors::OneOf;
use thiserror::Error;

use crate::mc::registry::{CustomRegistryKey, Registered, Registry, RegistryKey};

use super::{JRegistry, JRegistryKey};

bind_java_type! {
    pub JRegistryAccess => io.papermc.paper.registry.RegistryAccess,

    type_map = {
        JRegistryKey => io.papermc.paper.registry.RegistryKey,
        JRegistry => io.papermc.paper.registry.Registry
    },

    methods = {
        static fn registry_access() -> JRegistryAccess,
        fn get_registry(key: JRegistryKey) -> JRegistry
    }
}

pub struct CachedRegistryAccess {
    pub(crate) registries: RwLock<IndexMap<RegistryKey, Arc<Global<JRegistry<'static>>>>>,
    pub(crate) java_access: Global<JRegistryAccess<'static>>,
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
#[error("no known registry with key {0:?}")]
pub struct UnrecognizedRegistryKeyErr(CustomRegistryKey);

impl CachedRegistryAccess {
    pub fn get_registry<'local, T: Registered<'local>>(
        &self,
        env: &Env<'local>,
    ) -> Result<Registry<'local, T>, OneOf<(JniError, UnrecognizedRegistryKeyErr)>> {
        let registry_key = T::registry_key(env).map_err(OneOf::new)?;
        let guard = self.registries.read().unwrap();
        let cached_registry = guard.get(&registry_key);

        let java_registry = match (registry_key.clone(), cached_registry) {
            (_, Some(java_registry)) => java_registry.clone(),
            // only default registries can be constructed
            (RegistryKey::Default(key), None) => {
                let java_registry = env
                    .with_local_frame(1, |env| {
                        let jregistry_key = key.get_static_jregistry_key(env)?;
                        let java_registry = self.java_access.get_registry(env, jregistry_key)?;
                        env.new_global_ref(java_registry).map(Arc::new)
                    })
                    .map_err(OneOf::new)?;

                self.registries
                    .write()
                    .unwrap()
                    .insert(registry_key, java_registry.clone());

                java_registry
            }
            (RegistryKey::Custom(key), None) => {
                return Err(OneOf::new(UnrecognizedRegistryKeyErr(key)));
            }
        };

        Ok(Registry {
            inner: java_registry,
            _t: PhantomData,
        })
    }
}
