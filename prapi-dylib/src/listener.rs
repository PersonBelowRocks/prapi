use std::{mem::transmute, ops::Deref, os::raw::c_void, sync::{Arc, Mutex, RwLock, atomic::AtomicBool}};

use jni::{
    Env, EnvUnowned, NativeMethod, bind_java_type, errors::{Error as JError, Result as JniResult, ThrowRuntimeExAndDefault}, jni_sig, jni_sig_str, jni_str, objects::{JClass, JObject}, refs::{Global, Reference}, signature::{FieldSignature, RuntimeFieldSignature, RuntimeMethodSignature}, strings::{JNIStr, JNIString}, sys::{jint, jlong}
};
use noak::{
    AccessFlags, Version,
    error::EncodeError,
    writer::ClassWriter,
};
use thiserror::Error;

use crate::plugin::JPlugin;

pub static LISTENER_INTERFACE: &'static str = jni_sig_str!(org.bukkit.event.Listener);
pub static EVENT_HANDLER_ANNOTATION: &'static str = jni_sig_str!(org.bukkit.event.EventHandler);
pub static JAVA_LANG_OBJECT: &'static str = jni_sig_str!(java.lang.Object);

bind_java_type! {
    pub JNativeListener => lgbt.purrson.prapi.NativeListener,

    type_map = {
        JListener => org.bukkit.event.Listener,
    },

    is_instance_of = {
        listener: JListener
    },

    constructors {
        fn with_name(name: JString)
    },

    methods {
        fn name() -> JString
    }
}
bind_java_type! { pub JListener => org.bukkit.event.Listener }
bind_java_type! { pub JEvent => org.bukkit.event.Event }
bind_java_type! {
    pub JEventPriority => org.bukkit.event.EventPriority,

    constructors {
        fn custom(slot: jint),
    },

    methods {
        fn get_slot() -> jint,
    }
}

bind_java_type! { pub JMethod => java.lang.reflect.Method }

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum EventPriority {
    Lowest = 0,
    Low = 1,
    Normal = 2,
    High = 3,
    Highest = 4,
    Monitor = 5
}

impl<'local> JEventPriority<'local> {
    pub fn new(env: &mut Env<'local>, priority: EventPriority) -> JniResult<JEventPriority<'local>> {
        JEventPriority::custom(env, priority as _)
    }
}

bind_java_type! { 
    pub JEventExecutor => org.bukkit.plugin.EventExecutor,

    type_map {
        JListener => org.bukkit.event.Listener,
        JEvent => org.bukkit.event.Event,
        JMethod => java.lang.reflect.Method,
    },

    methods = {
        fn execute(listener: JListener, event: JEvent),

        static fn create(method: JMethod, event_class: JClass) -> JEventExecutor
    }
}

bind_java_type! {
    pub JNativeEventExecutor => lgbt.purrson.prapi.NativeEventExecutor,

    type_map = {
        JEventExecutor => org.bukkit.plugin.EventExecutor,
    },

    is_instance_of = {
        event_executor: JEventExecutor,
    },

    constructors = {
        fn new(class: JClass, method_name: JString)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ListenerId(jlong);

pub struct ListenerManager {
    listener_callbacks: RwLock<Vec<Arc<dyn Fn() + Sync + Send + 'static>>>,
    listeners: Mutex<Vec<Listener>>,
}

pub static LISTENER_MANAGER: ListenerManager = ListenerManager {
    listener_callbacks: RwLock::new(vec![]),
    listeners: Mutex::new(vec![])
};

fn dispatch_event<'local>(mut unowned_env: EnvUnowned<'local>, class: JClass<'local>, event: JObject<'local>, id: jlong) {
    unowned_env.with_env(|env| -> JniResult<()> {
        let guard = LISTENER_MANAGER.listener_callbacks.read().unwrap();
        let idx = usize::try_from(id).unwrap();
        let callback = guard.get(idx).unwrap();
        callback();
        Ok(())
    }).resolve::<ThrowRuntimeExAndDefault>()
}

pub struct Listener {
    listener: Global<JNativeListener<'static>>,
    native_executor_class: Global<JClass<'static>>,
    executor_wrapper: Global<JNativeEventExecutor<'static>>,
    priority: EventPriority,
    event: Global<JClass<'static>>,
    id: ListenerId,
    callback: Arc<dyn Fn() + Sync + Send + 'static>,
    is_registered: AtomicBool
}

impl Listener {
    pub fn create<'local>(env: &mut Env<'local>, plugin: &JPlugin<'local>, id: ListenerId, descriptor: ListenerDescriptor) -> Result<Self, ListenerError> {
        let event_class = env.load_class(JNIString::new(descriptor.event))?;
        let slashed_event_class_name = descriptor.event.replace('.', "/");
        let runtime_native_method_sig = RuntimeMethodSignature::from_str(&format!("(L{};)V", slashed_event_class_name))?;
        let native_method_sig = runtime_native_method_sig.method_signature();

        let executor_class_name = format!("lgbt/purrson/prapi/executor/{}_Executor", descriptor.listener_name);
        let class_data = create_raw_executor_class_data(&executor_class_name, &native_method_sig.sig().to_string())?;
        let native_executor_class = define_executor_class(env, plugin, &class_data)?;

        let native_method = unsafe {
            // SAFETY: probably unsound! this is just here while im testing
            let mut fn_ptr = dispatch_event as fn(_, _, _, _);
            NativeMethod::from_raw_parts(
                jni_str!("execute"),
                native_method_sig.sig(),
                transmute::<_, *mut c_void>(&mut fn_ptr as *mut _)
            )
        };

        unsafe {
            // SAFETY: probably unsound! this is just here while im testing
            env.register_native_methods(&native_executor_class, &[native_method])?;
        }

        let execute_method_name = env.new_string("execute")?;
        let executor_wrapper = JNativeEventExecutor::new(env, &native_executor_class, execute_method_name)?;

        let listener_name = env.new_string(descriptor.listener_name)?;
        let listener = JNativeListener::with_name(env, listener_name)?;

        Ok(Self {
            listener: env.new_global_ref(listener)?,
            native_executor_class: env.new_global_ref(native_executor_class)?,
            executor_wrapper: env.new_global_ref(executor_wrapper)?,
            priority: descriptor.priority,
            id,
            event: env.new_global_ref(event_class)?,
            callback: Arc::from(descriptor.callback),
            is_registered: AtomicBool::new(false)
        })
    }

    pub fn register<'local>(&self, env: &mut Env<'local>, plugin: &JPlugin<'local>) -> Result<(), ListenerError> {
        let plugin_manager = plugin.get_server(env)?.get_plugin_manager(env)?;
        let priority = JEventPriority::new(env, self.priority)?;

        plugin_manager.register_event(
            env,
            &self.event,
            self.listener.as_listener(),
            priority,
            self.executor_wrapper.as_event_executor(),
            plugin,
            false
        )?;

        Ok(())
    }
}

fn define_executor_class<'local>(env: &mut Env<'local>, plugin: &JPlugin<'local>, class_data: &[u8]) -> Result<JClass<'local>, ListenerError> {
    let loader = env.get_object_class(plugin)?.get_class_loader(env)?;
    env.define_class::<&JNIStr, _>(None, loader, &class_data)
        .map_err(ListenerError::from)
}

fn create_raw_executor_class_data<'local>(class_name: &str, native_method_sig: &str) -> Result<Vec<u8>, EncodeError> {
    ClassWriter::new()
        .version(Version::latest())?
        .access_flags(AccessFlags::PUBLIC)?
        .this_class(class_name)?
        .super_class("java/lang/Object")?
        .interfaces(|_| Ok(()))?
        .fields(|_| Ok(()))?
        .methods(|methods| {
            methods.begin(|method| {
                method
                    .access_flags(AccessFlags::PUBLIC | AccessFlags::NATIVE | AccessFlags::STATIC)?
                    .name("execute")?
                    .descriptor(native_method_sig)?
                    .attributes(|_| Ok(()))
            })?;

            Ok(())
        })?
        .attributes(|_| Ok(()))?
        .into_bytes()
    }

pub struct ListenerDescriptor<'a> {
    listener_name: &'a str,
    event: &'a str,
    priority: EventPriority,
    callback: Box<dyn Fn() + Send + Sync + 'static>,
}

#[derive(Debug, Error)]
pub enum ListenerError {
    #[error(transparent)]
    Jni(#[from] jni::errors::Error),
    #[error(transparent)]
    ClassEncoding(#[from] EncodeError),
}