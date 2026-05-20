extern crate derive_more as dm;
extern crate nalgebra as na;

pub(crate) mod internal_utils;
pub mod java;
pub mod mc;
use std::{ops::Deref, sync::Arc};

pub(crate) use internal_utils::*;
use jni::{Env, refs::Global};
use prapi_core::error::JniResult;
use strum::VariantArray;

use crate::mc::registry::{JRegistryKey, RegistryKeyType};

/// Caches various static objects in the Paper API.
pub struct StaticCache {
    default_regkeys: Vec<(RegistryKeyType, Arc<Global<JRegistryKey<'static>>>)>,
}

impl StaticCache {
    pub(crate) fn init_default_regkeys<'local>(&mut self, env: &mut Env<'local>) -> JniResult<()> {
        for regkey_type in RegistryKeyType::VARIANTS {
            if matches!(regkey_type, RegistryKeyType::Custom) {
                // the custom registry key type can be anything and thus can't be cached like this
                continue;
            }
            let jregkey = regkey_type.get_static_jregistry_key(env)?
                .expect("only the custom registry key type should return `None` here, and we skipped the custom type earlier");
            let global_jregkey = env.new_global_ref(jregkey)?;

            // the enum is included here so we can ensure the indexing logic works below
            self.default_regkeys
                .push((*regkey_type, Arc::new(global_jregkey)))
        }

        // non-custom registry key types correspond to an index in this cache array, we sort the array to ensure the indexes are in order
        self.default_regkeys
            .sort_unstable_by_key(|(regkey_type, _jregkey)| regkey_type.cache_index());

        // panicky sanity check to avoid propagating issues caused by broken invariants
        self.assert_default_regkey_cache_valid(env);

        Ok(())
    }

    pub(crate) fn get_cached_jregkey(
        &self,
        regkey_type: RegistryKeyType,
    ) -> Option<&Arc<Global<JRegistryKey<'static>>>> {
        let index = regkey_type.cache_index()?;
        self.default_regkeys.get(index).map(|(_, jregkey)| jregkey)
    }

    pub(crate) fn assert_default_regkey_cache_valid<'local>(&self, env: &mut Env<'local>) {
        for &regkey_type in RegistryKeyType::VARIANTS {
            if matches!(regkey_type, RegistryKeyType::Custom) {
                // irrelevant, skip
                continue;
            }

            let Some(cached) = self.get_cached_jregkey(regkey_type) else {
                panic!("registry key '{regkey_type:?}' is not cached");
            };

            match regkey_type.get_static_jregistry_key(env) {
                Ok(expected) => {
                    assert!(
                        env.is_same_object(
                            cached.deref(),
                            expected.expect("we checked earlier that this isnt a custom key")
                        )
                        .unwrap()
                    )
                }
                Err(error) => {
                    panic!("error getting static JRegistryKey for {regkey_type:?}: {error}")
                }
            }
        }
    }
}
