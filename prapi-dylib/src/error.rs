use thiserror::Error;

pub type JniResult<T> = jni::errors::Result<T>;
pub type JniError = jni::errors::Error;

#[derive(Error, Debug, Clone)]
#[error("invalid timestamp: {0}")]
pub struct InvalidTimestampError(pub i64);
