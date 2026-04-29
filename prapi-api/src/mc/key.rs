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

static MINECRAFT_NAMESPACE: const_format::AsciiStr<'static> = ascii_str!("minecraft");

/// This type is here so that we can create namespaces at compile time.
#[derive(Clone, derive_more::Debug, PartialEq, Eq, Hash, derive_more::Display)]
enum InnerNamespace {
    #[display("{inner}", inner = _0.as_str())]
    #[debug("{inner}", inner = _0.as_str())]
    Static(const_format::AsciiStr<'static>),
    #[display("{_0}")]
    #[debug("{_0}")]
    Owned(AsciiString),
}

/// A namespace, as used with `net.kyori.adventure.key` types.
/// This type is formatted according to the `net.kyori.adventure.key.KeyImpl.NAMESPACE_PATTERN` regex.
#[derive(Clone, Debug, PartialEq, Eq, Hash, derive_more::Display)]
pub struct Namespace(InnerNamespace);

impl Namespace {
    pub(crate) fn is_valid_char(ch: char) -> bool {
        ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '.'
    }

    pub const fn minecraft() -> Self {
        Self(InnerNamespace::Static(MINECRAFT_NAMESPACE))
    }

    pub fn as_bytes(&self) -> &[u8] {
        match self.0 {
            InnerNamespace::Owned(ref string) => string.as_bytes(),
            InnerNamespace::Static(st) => st.as_bytes(),
        }
    }
}

/// Error produced by operations that create a [`Namespace`].
#[derive(Error, Debug, Clone)]
#[error("invalid namespace")]
pub struct InvalidNamespaceError;

impl TryFrom<&str> for Namespace {
    type Error = InvalidNamespaceError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() || value.contains(|ch: char| !Self::is_valid_char(ch)) {
            return Err(InvalidNamespaceError);
        }

        let mut ascii_string = value
            .parse::<AsciiString>()
            .map_err(|_| InvalidNamespaceError)?;
        ascii_string.make_ascii_lowercase();

        Ok(Self(InnerNamespace::Owned(ascii_string)))
    }
}

impl AsRef<AsciiStr> for Namespace {
    fn as_ref(&self) -> &AsciiStr {
        match self.0 {
            InnerNamespace::Owned(ref string) => string.as_ref(),
            InnerNamespace::Static(st) => const_ascii_to_ascii(st),
        }
    }
}

impl AsRef<str> for Namespace {
    fn as_ref(&self) -> &str {
        match self.0 {
            InnerNamespace::Owned(ref string) => string.as_ref(),
            InnerNamespace::Static(st) => st.as_str(),
        }
    }
}

impl AsRef<Namespace> for Namespace {
    fn as_ref(&self) -> &Namespace {
        self
    }
}

/// A key "name", as used with `net.kyori.adventure.key` types.
/// This is usually referred to as "value" in the adventure API, but to avoid confusing this with values like in, say, key-value pairs,
/// I've renamed it to "key name" to help disambiguate the terminology and avoid confusion.
/// This type is formatted according to the `net.kyori.adventure.key.KeyImpl.VALUE_PATTERN` regex.
#[derive(Clone, Debug, PartialEq, Eq, Hash, derive_more::Display)]
pub struct KeyName(AsciiString);

impl KeyName {
    pub(crate) fn is_valid_char(ch: char) -> bool {
        ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '/' || ch == '.'
    }
}

/// Error produced by operations that create a [`KeyName`].
#[derive(Error, Debug, Clone)]
#[error("invalid namespace")]
pub struct InvalidKeyNameError;

impl TryFrom<&str> for KeyName {
    type Error = InvalidKeyNameError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() || value.contains(|ch: char| !Self::is_valid_char(ch)) {
            return Err(InvalidKeyNameError);
        }

        let mut ascii_string = value
            .parse::<AsciiString>()
            .map_err(|_| InvalidKeyNameError)?;
        ascii_string.make_ascii_lowercase();

        Ok(Self(ascii_string))
    }
}

impl AsRef<AsciiStr> for KeyName {
    fn as_ref(&self) -> &AsciiStr {
        &self.0
    }
}

impl AsRef<str> for KeyName {
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

impl AsRef<KeyName> for KeyName {
    fn as_ref(&self) -> &KeyName {
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, derive_more::Display)]
#[display("{namespace}:{name}")]
pub struct Key<S: AsRef<Namespace> = Namespace, N: AsRef<KeyName> = KeyName> {
    namespace: S,
    name: N,
}

impl<S: AsRef<Namespace>, N: AsRef<KeyName>> Key<S, N> {
    pub fn new(namespace: S, name: N) -> Self {
        Self { namespace, name }
    }

    pub fn namespace(&self) -> &Namespace {
        self.namespace.as_ref()
    }

    pub fn key_name(&self) -> &KeyName {
        self.name.as_ref()
    }
}

impl<S: AsRef<Namespace>, N: AsRef<KeyName>> From<(S, N)> for Key<S, N> {
    fn from((namespace, name): (S, N)) -> Self {
        Self { namespace, name }
    }
}

impl<'env> FromJava<'env, JKey<'env>> for Key<Namespace, KeyName> {
    type Error = OneOf<(InvalidNamespaceError, InvalidKeyNameError, JniError)>;

    #[inline]
    fn from_java(env: &mut Env<'env>, java_key: JKey<'env>) -> Result<Self, Self::Error> {
        let java_namespace = java_key.namespace(env).map_err(OneOf::new)?;
        let namespace_mutf8 = java_namespace.mutf8_chars(env).map_err(OneOf::new)?;

        let namespace = if namespace_mutf8.to_bytes() == MINECRAFT_NAMESPACE.as_bytes() {
            // avoid creating a new string if this is just the minecraft namespace, which it probably is
            Namespace::minecraft()
        } else {
            let ascii = AsciiStr::from_ascii(namespace_mutf8.to_bytes())
                .map_err(|_| OneOf::new(InvalidNamespaceError))?;
            Namespace::try_from(ascii.as_str()).map_err(OneOf::new)?
        };

        let key_name: KeyName = java_key
            .value(env)
            .map_err(OneOf::new)?
            .to_string()
            .as_str()
            .try_into()
            .map_err(OneOf::new)?;

        Ok(Self::new(namespace, key_name))
    }
}

impl<'env, S, N> IntoJava<'env, JKey<'env>> for Key<S, N>
where
    S: AsRef<Namespace> + 'env,
    N: AsRef<KeyName> + 'env,
{
    type Error = JniError;

    #[inline]
    fn into_java(self, env: &mut Env<'env>) -> Result<JKey<'env>, Self::Error> {
        let namespace = env.new_string(self.namespace())?;
        let key_name = env.new_string(self.key_name())?;

        JKey::native_key_factory_method(env, namespace, key_name)
    }
}
