use std::marker::PhantomData;

use crate::mc::{JKey, NamespacedKey, registry::RegistryKey};
use jni::{Env, bind_java_type, objects::JObject};
use prapi_core::{IntoJava, error::JniResult};

bind_java_type! {
    pub JRegistry => io.papermc.paper.registry.Registry,

    type_map = {
        JKey => net.kyori.adventure.key.Key,
    },

    methods = {
        priv fn native_get {
            name = "get",
            sig = (key: JKey) -> JObject,
            non_null = false
        }
    }
}

impl<'env> JRegistry<'env> {
    pub fn get(
        &self,
        env: &mut Env<'env>,
        key: &NamespacedKey,
    ) -> JniResult<Option<JObject<'env>>> {
        let jkey = key.clone().into_java(env)?;

        Ok(match self.native_get(env, jkey)? {
            obj if obj.is_null() => None,
            obj => Some(obj),
        })
    }
}

pub trait Registered {
    fn registry_key() -> RegistryKey;
}

pub struct Registry<'frame, T: Registered> {
    inner: JRegistry<'frame>,
    _type: PhantomData<fn() -> T>,
}

impl<'frame, T: Registered> Registry<'frame, T> {
    pub fn get<'local>(&self, env: &mut Env<'local>) -> JniResult<Option<T>> {
        todo!()
    }
}
