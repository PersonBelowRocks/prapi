use jni::{Env, bind_java_type};
use prapi_core::error::JniResult;
use uuid::Uuid;

bind_java_type! {
    pub JUuid => java.util.UUID,

    methods {
        fn get_least_significant_bits() -> jlong,
        fn get_most_significant_bits() -> jlong,
    }
}

impl<'local> JUuid<'local> {
    #[inline]
    pub fn to_rust_uuid(&self, env: &Env) -> JniResult<Uuid> {
        let low = u64::from_ne_bytes(self.get_least_significant_bits(env)?.to_ne_bytes());
        let high = u64::from_ne_bytes(self.get_most_significant_bits(env)?.to_ne_bytes());

        Ok(Uuid::from_u64_pair(high, low))
    }
}

bind_java_type! {
    pub JLogger => java.util.logging.Logger,

    methods {
        fn severe(string: JString),
        fn warning(string: JString),
        fn info(string: JString),
    }
}

bind_java_type! { pub JMethod => java.lang.reflect.Method }

bind_java_type! {
    pub JEnum => java.lang.Enum,

    methods = {
        fn ordinal() -> jint,
        fn name() -> JString,
    }
}
