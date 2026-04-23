use std::{
    borrow::Cow,
    sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};

use jni::{
    Env, bind_java_type,
    errors::Result as JniResult,
    jni_sig_str,
    objects::JClass,
    refs::{LoaderContext, Reference},
    strings::JNIStr,
    sys::jlong,
};
use thiserror::Error;

use crate::{events::JEvent, plugin::JPlugin};

pub static LISTENER_INTERFACE: &'static str = jni_sig_str!(org.bukkit.event.Listener);
pub static EVENT_HANDLER_ANNOTATION: &'static str = jni_sig_str!(org.bukkit.event.EventHandler);
pub static JAVA_LANG_OBJECT: &'static str = jni_sig_str!(java.lang.Object);

bind_java_type! {
    pub JNativeListener => lgbt.purrson.prapi.Prapi::NativeListener,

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
bind_java_type! {
    pub JEventPriority => org.bukkit.event.EventPriority,

    fields {
        #[allow(non_snake_case)] pub static LOWEST: JEventPriority,
        #[allow(non_snake_case)] pub static LOW: JEventPriority,
        #[allow(non_snake_case)] pub static NORMAL: JEventPriority,
        #[allow(non_snake_case)] pub static HIGH: JEventPriority,
        #[allow(non_snake_case)] pub static HIGHEST: JEventPriority,
        #[allow(non_snake_case)] pub static MONITOR: JEventPriority
    },

    methods {
        fn get_slot() -> jint,
    }
}

bind_java_type! { pub JMethod => java.lang.reflect.Method }

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum EventPriority {
    Lowest = 0,
    Low = 1,
    #[default]
    Normal = 2,
    High = 3,
    Highest = 4,
    Monitor = 5,
}

impl<'local> JEventPriority<'local> {
    pub fn new(
        env: &mut Env<'local>,
        priority: EventPriority,
    ) -> JniResult<JEventPriority<'local>> {
        match priority {
            EventPriority::Lowest => Self::LOWEST(env),
            EventPriority::Low => Self::LOW(env),
            EventPriority::Normal => Self::NORMAL(env),
            EventPriority::High => Self::HIGH(env),
            EventPriority::Highest => Self::HIGHEST(env),
            EventPriority::Monitor => Self::MONITOR(env),
        }
    }
}

bind_java_type! {
    pub JEventExecutor => org.bukkit.plugin.EventExecutor,

    type_map {
        JListener => org.bukkit.event.Listener,
        crate::events::JEvent => org.bukkit.event.Event,
        JMethod => java.lang.reflect.Method,
    },

    methods = {
        fn execute(listener: JListener, event: crate::events::JEvent),

        static fn create(method: JMethod, event_class: JClass) -> JEventExecutor
    }
}

bind_java_type! {
    pub JNativeEventExecutor => lgbt.purrson.prapi.Prapi::NativeEventExecutor,

    type_map = {
        JEventExecutor => org.bukkit.plugin.EventExecutor,
    },

    is_instance_of = {
        event_executor: JEventExecutor,
    },

    constructors = {
        fn new(native_listener_id: jlong)
    },

    methods = {
        fn native_listener_id() -> jlong
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ListenerId(pub(crate) jlong);

#[derive(Error, Debug)]
pub enum ListenerDispatchError {
    #[error(transparent)]
    StorageLock(#[from] ListenerStorageLockError),
    #[error("invalid callback: {0:?}")]
    InvalidListenerId(ListenerId),
    #[error(transparent)]
    Jni(#[from] jni::errors::Error),
    #[error(transparent)]
    Call(#[from] ListenerCallError),
}

#[derive(Error, Debug)]
pub enum ListenerRegistrationError {
    #[error(transparent)]
    Jni(#[from] jni::errors::Error),
    #[error(transparent)]
    Storage(#[from] ListenerStorageError),
    #[error(transparent)]
    StorageLock(#[from] ListenerStorageLockError),
}

#[derive(Error, Debug, Clone)]
pub enum ListenerStorageError {
    #[error("too many listeners")]
    TooMany,
    #[error("listener {0:?} is already registered")]
    AlreadyRegistered(ListenerId),
}

pub(crate) struct ListenerStorage(Vec<Listener>);

impl ListenerStorage {
    pub const fn new() -> Self {
        Self(vec![])
    }

    #[inline]
    pub fn get(&self, listener_id: ListenerId) -> Option<&Listener> {
        let idx = usize::try_from(listener_id.0).ok()?;
        self.0.get(idx)
    }

    #[inline]
    pub fn add(&mut self, listener: Listener) -> Result<(), ListenerStorageError> {
        if self.0.len() > i64::MAX as usize {
            return Err(ListenerStorageError::TooMany);
        }

        if let ListenerRegistration::Registered(id) = listener.registration {
            return Err(ListenerStorageError::AlreadyRegistered(id));
        }

        self.0.push(listener);
        Ok(())
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Listener> {
        self.0.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Listener> {
        self.0.iter_mut()
    }

    pub fn register_ids(&mut self) -> Result<(), ListenerStorageError> {
        // verify that no listeners are registered
        for listener in self.iter() {
            let id = match listener.registration {
                ListenerRegistration::Registered(id) => id,
                _ => continue,
            };

            return Err(ListenerStorageError::AlreadyRegistered(id));
        }

        // set and verify IDs
        let failure = 'id_check: {
            for (idx, listener) in self.iter_mut().enumerate() {
                let Ok(id) = jlong::try_from(idx).map(ListenerId) else {
                    break 'id_check true;
                };

                listener.registration = ListenerRegistration::Registered(id);
            }

            false
        };

        // if we failed to set IDs we need to clean up
        if failure {
            for listener in self.iter_mut() {
                listener.registration = ListenerRegistration::Unregistered;
            }

            return Err(ListenerStorageError::TooMany);
        }

        Ok(())
    }
}

pub struct ListenerManager {
    listeners: RwLock<ListenerStorage>,
}

pub static LISTENER_MANAGER: ListenerManager = ListenerManager {
    listeners: RwLock::new(ListenerStorage::new()),
};

impl ListenerManager {
    fn read_listeners(
        &self,
    ) -> Result<RwLockReadGuard<'_, ListenerStorage>, ListenerStorageLockError> {
        self.listeners.read().map_err(|_| ListenerStorageLockError)
    }

    fn write_listeners(
        &self,
    ) -> Result<RwLockWriteGuard<'_, ListenerStorage>, ListenerStorageLockError> {
        self.listeners.write().map_err(|_| ListenerStorageLockError)
    }

    pub fn dispatch<'local>(
        &self,
        env: &mut Env<'local>,
        plugin: &JPlugin<'local>,
        listener_id: ListenerId,
        obj: JEvent<'local>,
    ) -> Result<(), ListenerDispatchError> {
        let listeners = self.read_listeners()?;
        let Some(listener) = listeners.get(listener_id) else {
            return Err(ListenerDispatchError::InvalidListenerId(listener_id));
        };

        let ctx = ListenerContext {
            env,
            plugin: &plugin,
            id: listener_id,
        };

        (listener.callback)(ctx, obj)?;

        Ok(())
    }

    pub fn register<'local>(
        &self,
        env: &mut Env<'local>,
        plugin: &JPlugin<'local>,
    ) -> Result<(), ListenerRegistrationError> {
        let plugin_manager = plugin.get_server(env)?.get_plugin_manager(env)?;

        let mut listeners = self.write_listeners()?;
        listeners.register_ids()?;

        for listener in listeners.iter() {
            let ListenerRegistration::Registered(id) = listener.registration else {
                unreachable!();
            };

            let Some(event_class) = (listener.get_event)(env)? else {
                let msg = env.new_string(format!(
                    "can't get event class for listener '{}'",
                    &listener.name
                ))?;
                plugin.get_logger(env)?.warning(env, msg)?;
                continue;
            };

            let java_listener_name = env.new_string(&listener.name)?;
            let bukkit_listener = JNativeListener::with_name(env, java_listener_name)?;
            let bukkit_priority = JEventPriority::new(env, listener.priority)?;
            let native_executor = JNativeEventExecutor::new(env, id.0)?;

            plugin_manager.register_event(
                env,
                event_class,
                bukkit_listener,
                bukkit_priority,
                native_executor,
                &plugin,
                listener.ignore_cancelled,
            )?;
        }

        Ok(())
    }

    pub fn unregister(&self) -> Result<(), ListenerRegistrationError> {
        let mut listeners = self.write_listeners()?;
        listeners.clear();
        Ok(())
    }

    pub fn create_listener<'local, Name: AsRef<str>, Event: Reference + 'static>(
        &self,
        env: &mut Env<'local>,
        descriptor: ListenerDescriptor<Name, Event>,
    ) -> Result<(), ListenerCreationError> {
        let listener = Listener::create(env, descriptor)?;

        let mut listeners = self.write_listeners()?;
        listeners.add(listener)?;

        Ok(())
    }
}

#[derive(Error, Debug, Copy, Clone)]
#[error("error getting listener storage lock")]
pub struct ListenerStorageLockError;

#[derive(Error, Debug)]
pub enum ListenerCreationError {
    #[error("failed to look up event class '{name}': {error}", name = .class_name.as_ref() )]
    EventClassLookup {
        class_name: Cow<'static, JNIStr>,
        error: jni::errors::Error,
    },
    #[error("event '{name}' is not a bukkit event ('{bukkit_event}')", name = .0.as_ref(), bukkit_event = JEvent::class_name().as_ref())]
    InvalidEventType(Cow<'static, JNIStr>),
    #[error(transparent)]
    Jni(#[from] jni::errors::Error),
    #[error(transparent)]
    StorageLock(#[from] ListenerStorageLockError),
    #[error(transparent)]
    Storage(#[from] ListenerStorageError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ListenerRegistration {
    Unregistered,
    Registered(ListenerId),
}

pub type EventClassGetter = dyn for<'local> Fn(&mut Env<'local>) -> JniResult<Option<JClass<'local>>>
    + Send
    + Sync
    + 'static;

pub type ErasedListenerCallback = dyn for<'ctx, 'local> Fn(
        ListenerContext<'ctx, 'local>,
        JEvent<'local>,
    ) -> Result<(), ListenerCallError>
    + Sync
    + Send
    + 'static;

pub struct Listener {
    name: String,
    priority: EventPriority,
    ignore_cancelled: bool,
    /// Gets the event class that this listener is listening for.
    /// Returns [`None`] if the class object has been garbage collected, this should not happen under normal circumstances.
    /// This getter is a bit expensive since it creates a weak reference, and should be called sparingly.
    get_event: Box<EventClassGetter>,
    callback: Box<ErasedListenerCallback>,
    registration: ListenerRegistration,
}

impl Listener {
    fn create<'local, Name: AsRef<str>, Event: Reference + 'static>(
        env: &mut Env<'local>,
        descriptor: ListenerDescriptor<Name, Event>,
    ) -> Result<Self, ListenerCreationError> {
        let event_class = Event::lookup_class(env, &LoaderContext::None).map_err(|err| {
            ListenerCreationError::EventClassLookup {
                class_name: Event::class_name(),
                error: err,
            }
        })?;

        let bukkit_event_class = JEvent::lookup_class(env, &LoaderContext::None)?;

        if !env.is_assignable_from::<_, _>(&*event_class, &*bukkit_event_class)? {
            return Err(ListenerCreationError::InvalidEventType(Event::class_name()));
        }

        Ok(Self {
            name: descriptor.listener_name.as_ref().to_string(),
            priority: descriptor.priority,
            ignore_cancelled: descriptor.ignore_cancelled,
            get_event: Box::new(|env: &mut Env| {
                let cls = Event::lookup_class(env, &LoaderContext::None)?;
                let weak_ref = env.new_weak_ref(&*cls)?;
                weak_ref.upgrade_local(env)
            }),
            callback: Box::new(move |ctx, obj| {
                let event = ctx
                    .env
                    .cast_local::<Event>(obj)
                    .map_err(ListenerCallError::EventCast)?;
                (descriptor.callback)(ctx, event).map_err(ListenerCallError::Callback)
            }),
            registration: ListenerRegistration::Unregistered,
        })
    }
}

pub struct ListenerContext<'a, 'local> {
    pub env: &'a mut Env<'local>,
    pub plugin: &'a JPlugin<'local>,
    pub id: ListenerId,
}

pub type ListenerCallback<E> = dyn for<'ctx, 'local> Fn(
        ListenerContext<'ctx, 'local>,
        <E as Reference>::Kind<'local>,
    ) -> Result<(), anyhow::Error>
    + Send
    + Sync
    + 'static;

#[derive(derive_more::Debug)]
pub struct ListenerDescriptor<Name: AsRef<str>, Event: Reference + 'static> {
    pub listener_name: Name,
    pub priority: EventPriority,
    pub ignore_cancelled: bool,
    pub callback: Box<ListenerCallback<Event>>,
}

#[derive(Debug, Error)]
pub enum ListenerCallError {
    #[error(transparent)]
    Jni(#[from] jni::errors::Error),
    #[error("failed to cast object to expected event type: {0}")]
    EventCast(jni::errors::Error),
    #[error("callback error: {0}")]
    Callback(anyhow::Error),
}
