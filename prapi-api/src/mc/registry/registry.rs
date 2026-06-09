use std::{marker::PhantomData, sync::Arc};

use crate::mc::{JKey, NamespacedKey, registry::RegistryKey};
use jni::{
    Env, bind_java_type,
    objects::JObject,
    refs::{Global, Reference},
};
use prapi_core::{
    FromJava, IntoJava,
    error::{JniError, JniResult},
};
use terrors::OneOf;
use thiserror::Error;

bind_java_type! {
    pub JRegistry => io.papermc.paper.registry.Registry,

    type_map = {
        JKey => net.kyori.adventure.key.Key,
    },

    fields = {
        #[allow(non_snake_case)] static non_null MATERIAL: JRegistry,
        #[allow(non_snake_case)] static non_null BLOCK: JRegistry,
        #[allow(non_snake_case)] static non_null ITEM: JRegistry,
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

#[derive(Copy, Clone, Debug, Error, PartialEq, Eq, Hash)]
#[error("error converting from java registry entry")]
pub struct RegistryItemConversionErr;

pub trait Registered<'frame>
where
    Self: Sized + FromJava<'frame, <Self::JavaType as Reference>::Kind<'frame>>,
{
    type JavaType: Reference + 'frame;

    fn registry_key<'local>(env: &Env<'local>) -> JniResult<RegistryKey>;
}

pub struct Registry<'frame, T: Registered<'frame>> {
    pub(super) inner: Arc<Global<JRegistry<'static>>>,
    pub(super) _t: PhantomData<Box<fn() -> &'frame T>>,
}

impl<'frame, T: Registered<'frame>> Registry<'frame, T> {
    pub fn get<O, E>(
        &self,
        env: &mut Env<'frame>,
        key: &NamespacedKey,
    ) -> Result<Option<O>, OneOf<(JniError, E)>>
    where
        E: 'static + std::error::Error,
        O: FromJava<'frame, <T::JavaType as Reference>::Kind<'frame>, Error = E>,
    {
        let Some(object) = self.inner.get(env, key).map_err(OneOf::new)? else {
            return Ok(None);
        };

        let java_type = env.cast_local::<T::JavaType>(object).map_err(OneOf::new)?;
        let converted = O::from_java(env, java_type).map_err(OneOf::new)?;

        Ok(Some(converted))
    }
}
