use std::sync::atomic::{AtomicBool, Ordering};

use jni::{Env, bind_java_type, errors::Result as JniResult, refs::Global, vm::JavaVM};
use log::{Level, LevelFilter, Record, SetLoggerError};
use thiserror::Error;

use crate::plugin::JPlugin;

bind_java_type! {
    pub JLogger => java.util.logging.Logger,

    methods {
        fn severe(string: JString),
        fn warning(string: JString),
        fn info(string: JString),
    }
}

pub(crate) struct PrapiLogger {
    pub jvm: JavaVM,
    pub jlogger: Global<JLogger<'static>>,
}

#[derive(Error, Debug)]
pub(crate) enum LoggerInitError {
    #[error(transparent)]
    Jni(#[from] jni::errors::Error),
    #[error(transparent)]
    SetLogger(#[from] SetLoggerError),
}

pub(crate) fn init_logger<'local>(
    env: &mut Env<'local>,
    plugin: &JPlugin<'local>,
) -> Result<(), LoggerInitError> {
    let jlogger = plugin.get_logger(env)?;
    let logger = PrapiLogger {
        jvm: env.get_java_vm()?,
        jlogger: env.new_global_ref(jlogger)?,
    };

    log::set_boxed_logger(Box::new(logger)).map(|()| log::set_max_level(LevelFilter::Info))?;

    Ok(())
}

thread_local! {
    static COMPLAINED_ABOUT_LOGGER_ERROR_BEFORE: AtomicBool = AtomicBool::new(false);
}

impl log::Log for PrapiLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= Level::Info
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let msg = format!("[{}] {}", record.target(), record.args());

        let result = self.jvm.attach_current_thread(|env| -> JniResult<()> {
            let jstring = env.new_string(&msg)?;

            match record.level() {
                Level::Error => self.jlogger.severe(env, jstring)?,
                Level::Warn => self.jlogger.warning(env, jstring)?,
                Level::Info => self.jlogger.info(env, jstring)?,
                _ => {}
            }

            Ok(())
        });

        if let Err(error) = result {
            // discard this result since any error handling would just be complaining about not being able to complain, which is simply too silly for me
            #[allow(unused_must_use)]
            COMPLAINED_ABOUT_LOGGER_ERROR_BEFORE.try_with(|value| {
                let has_complained = value.load(Ordering::Relaxed);
                if !has_complained {
                    let thread = std::thread::current();

                    let thread_name = match thread.name() {
                        Some(name) => format!("{} ({:?})", name, thread.id()),
                        None => format!("{:?}", thread.id()),
                    };

                    println!("Thread {thread_name} failed to use Java logger: {error}");
                    value.store(true, Ordering::Relaxed);
                }
            });

            println!("[NATIVE FALLBACK] [{}] {msg}", record.level())
        }
    }

    fn flush(&self) {}
}
