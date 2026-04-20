use jni::{Env, errors::Result as JniResult};

use crate::plugin::JPlugin;

#[inline]
pub fn enable<'local>(env: &mut Env<'local>, jplugin: JPlugin<'local>) -> JniResult<()> {
    let logger = jplugin.get_logger(env)?;

    let string = env.new_string("Hello from Rust!")?;
    logger.info(env, string)?;

    Ok(())
}

#[inline]
pub fn disable<'local>(env: &mut Env<'local>, jplugin: JPlugin<'local>) -> JniResult<()> {
    let logger = jplugin.get_logger(env)?;

    let string = env.new_string("Goodbye from Rust!")?;
    logger.info(env, string)?;

    Ok(())
}
