use jni::Env;

use crate::error::JniError;

pub trait FromJava<'env, From>: Sized + 'env {
    type Error;

    fn from_java(env: &mut Env<'env>, value: From) -> Result<Self, Self::Error>;
}
