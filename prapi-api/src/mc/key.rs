use std::str::FromStr;

use ascii::{AsciiStr, AsciiString};
use const_format::ascii_str;
use jni::{Env, bind_java_type};
use prapi_core::{FromJava, IntoJava, error::JniError};
use terrors::OneOf;
use thiserror::Error;

use crate::const_ascii_to_ascii;

bind_java_type! {
    pub JKeyed => net.kyori.adventure.key.Keyed,

    type_map = {
        JKey => net.kyori.adventure.key.Key,
    },

    methods = {
        non_null fn key() -> JKey,
    }
}

bind_java_type! {
    pub JKey => net.kyori.adventure.key.Key,

    type_map = {
        JKeyed => net.kyori.adventure.key.Keyed,
    },

    is_instance_of = {
        keyed: JKeyed,
    },

    fields = {
        #[allow(non_snake_case)] static MINERAFT_NAMESPACE: JString,
    },

    methods = {
        priv static fn native_key_factory_method {
            name = "key",
            sig = (namespace: JString, value: JString) -> JKey,
            non_null = true
        },

        priv non_null fn namespace() -> JString,
        priv non_null fn value() -> JString,
    }
}

pub static MINECRAFT_NAMESPACE: const_format::AsciiStr<'static> = ascii_str!("minecraft");

/// A namespace, i.e. the part before the `:` in some item/block/whatever ID.
/// As an example, `minecraft:stone` has the namespace `minecraft`.
///
/// The enum is split into two variants so that allocations and copies of the `minecraft` namespace (by far the most used one) can be avoided..
#[derive(Clone, dm::Debug, PartialEq, Eq, Hash, dm::Display)]
pub enum Namespace {
    /// The `minecraft` namespace.
    #[display("minecraft")]
    #[debug("minecraft")]
    Minecraft,
    /// A custom namespace.
    #[display("{_0}")]
    #[debug("{_0}")]
    Custom(CustomNamespace),
}

/// A custom namespace.
/// This type corresponds to string arguments annotated with `net.kyori.adventure.key.KeyPattern.Namespace`, as seen in the Paper/Adventure APIs.
#[derive(Clone, Debug, PartialEq, Eq, Hash, dm::Display, dm::AsRef)]
#[as_ref(forward)]
pub struct CustomNamespace(AsciiString);

pub(crate) fn is_valid_namespace_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '.'
}

pub(crate) fn starts_with_minecraft_namespace(s: impl AsRef<str>) -> bool {
    s.as_ref()
        .as_bytes()
        .split_at_checked(MINECRAFT_NAMESPACE.len() + 1)
        .is_some_and(|(first, _)| {
            first[..MINECRAFT_NAMESPACE.len()].eq_ignore_ascii_case(MINECRAFT_NAMESPACE.as_bytes())
                && first[MINECRAFT_NAMESPACE.len()] == ascii_str!(":").as_bytes()[0]
        })
}

pub(crate) fn strip_namespace_prefix(s: &str) -> &str {
    if starts_with_minecraft_namespace(s) {
        // this is fine if the starts_with_minecraft_namespace function returns true
        &s[MINECRAFT_NAMESPACE.len()..]
    } else {
        &s
    }
}

/// Error produced by operations that create a [`Namespace`].
#[derive(Error, Debug, Clone)]
#[error("invalid namespace")]
pub struct InvalidNamespaceError;

impl FromStr for Namespace {
    type Err = InvalidNamespaceError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() || value.contains(|ch: char| !is_valid_namespace_char(ch)) {
            return Err(InvalidNamespaceError);
        }

        let ascii = AsciiStr::from_ascii(value).map_err(|_| InvalidNamespaceError)?;
        if ascii.eq_ignore_ascii_case(const_ascii_to_ascii(MINECRAFT_NAMESPACE)) {
            // avoid copying and allocating if the namespace is the minecraft namespace
            return Ok(Self::Minecraft);
        }

        let ascii_string = ascii.to_ascii_lowercase();
        Ok(Self::Custom(CustomNamespace(ascii_string)))
    }
}

impl AsRef<AsciiStr> for Namespace {
    fn as_ref(&self) -> &AsciiStr {
        match self {
            Self::Minecraft => const_ascii_to_ascii(MINECRAFT_NAMESPACE),
            Self::Custom(ns) => ns.as_ref(),
        }
    }
}

impl AsRef<str> for Namespace {
    fn as_ref(&self) -> &str {
        match self {
            Self::Minecraft => const_ascii_to_ascii(MINECRAFT_NAMESPACE).as_str(),
            Self::Custom(ns) => ns.as_ref(),
        }
    }
}

/// A key without a namespace.
/// This type corresponds to string arguments annotated with `net.kyori.adventure.key.KeyPattern.Value`, as seen in the Paper/Adventure APIs.
#[derive(Clone, Debug, PartialEq, Eq, Hash, dm::Display, dm::AsRef)]
#[as_ref(forward)]
pub struct Key(AsciiString);

pub(crate) fn is_valid_key_name_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '/' || ch == '.'
}

/// Error produced by operations that create a [`KeyName`].
#[derive(Error, Debug, Clone)]
#[error("invalid namespace")]
pub struct InvalidKeyError;

impl FromStr for Key {
    type Err = InvalidKeyError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() || value.contains(|ch: char| !is_valid_key_name_char(ch)) {
            return Err(InvalidKeyError);
        }

        let mut ascii_string = value.parse::<AsciiString>().map_err(|_| InvalidKeyError)?;
        ascii_string.make_ascii_lowercase();

        Ok(Self(ascii_string))
    }
}

/// A namespaced key, i.e. a namespace + a key.
/// Namespaced keys look like `minecraft:stone`, `something:some_strange_item`, etc.
/// The part before the `:` is the namespace, and the part after is the key, as shown below:
/// ```txt
/// this is the namespace: "minecraft"
/// vvvvvvvvv
/// minecraft:stone
///           ^^^^^
///           this is the key: "stone"
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, derive_more::Display)]
#[display("{namespace}:{key}")]
pub struct NamespacedKey {
    namespace: Namespace,
    key: Key,
}

impl NamespacedKey {
    /// Create a namespaced key from the given namespace and key.
    ///
    /// You can also convert a tuple of a namespace and a key to a namespaced key, using [`NamespacedKey::from`].
    pub fn new(namespace: Namespace, key: Key) -> Self {
        Self { namespace, key }
    }

    /// Get the namespace part of this namespaced key.
    ///
    /// ```txt
    /// minecraft:stone
    /// ^^^^^^^^^
    /// this part is the namespace
    /// ```
    pub fn namespace(&self) -> &Namespace {
        &self.namespace
    }

    /// Get the key part of this namespaced key.
    ///
    /// ```txt
    /// minecraft:stone
    ///           ^^^^^
    ///           this part is the key
    /// ```
    pub fn key(&self) -> &Key {
        &self.key
    }
}

impl From<(Namespace, Key)> for NamespacedKey {
    fn from((namespace, key): (Namespace, Key)) -> Self {
        Self { namespace, key }
    }
}

impl From<(Key, Namespace)> for NamespacedKey {
    fn from((key, namespace): (Key, Namespace)) -> Self {
        Self { namespace, key }
    }
}

impl<'frame> FromJava<'frame, JKey<'frame>> for NamespacedKey {
    type Error = OneOf<(InvalidNamespaceError, InvalidKeyError, JniError)>;

    #[inline]
    fn from_java(env: &mut Env<'frame>, java_key: JKey<'frame>) -> Result<Self, Self::Error> {
        let java_namespace = java_key.namespace(env).map_err(OneOf::new)?;
        let namespace_mutf8 = java_namespace.mutf8_chars(env).map_err(OneOf::new)?;

        let namespace = if namespace_mutf8.to_bytes() == MINECRAFT_NAMESPACE.as_bytes() {
            // avoid creating a new string if this is just the minecraft namespace, which it probably is
            Namespace::Minecraft
        } else {
            let ascii = AsciiStr::from_ascii(namespace_mutf8.to_bytes())
                .map_err(|_| OneOf::new(InvalidNamespaceError))?;
            ascii.as_str().parse::<Namespace>().map_err(OneOf::new)?
        };

        let key_name: Key = java_key
            .value(env)
            .map_err(OneOf::new)?
            .to_string()
            .parse::<Key>()
            .map_err(OneOf::new)?;

        Ok(Self::new(namespace, key_name))
    }
}

impl<'frame> IntoJava<'frame, JKey<'frame>> for NamespacedKey {
    type Error = JniError;

    #[inline]
    fn into_java(self, env: &mut Env<'frame>) -> Result<JKey<'frame>, Self::Error> {
        let namespace = match self.namespace {
            // re-use existing string instance on the java side to avoid allocation
            Namespace::Minecraft => JKey::MINERAFT_NAMESPACE(env)?,
            Namespace::Custom(ns) => env.new_string(ns)?,
        };

        let key_name = env.new_string(self.key)?;

        JKey::native_key_factory_method(env, namespace, key_name)
    }
}
