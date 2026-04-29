use thiserror::Error;

/// Type alias for [`jni::errors::Error`]
pub type JniError = jni::errors::Error;
/// Type alias for [`jni::errors::Result`]
pub type JniResult<T> = jni::errors::Result<T>;

#[derive(Error, Debug, Clone)]
#[error("invalid timestamp: {0}")]
pub struct InvalidTimestampError(pub i64);
