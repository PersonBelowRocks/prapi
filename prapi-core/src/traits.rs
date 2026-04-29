use jni::Env;

/// A trait implemented by types that can be converted from a Java/JNI type or object.
/// The conversion function has access to the JNI [`Env`].
///
/// See also [`IntoJava`]
pub trait FromJava<'env, From>: Sized + 'env {
    type Error;

    fn from_java(env: &mut Env<'env>, value: From) -> Result<Self, Self::Error>;
}

/// A trait implemented by types that can be converted into a Java/JNI type or object.
/// The conversion function has access to the JNI [`Env`].
///
/// See also [`FromJava`]
pub trait IntoJava<'env, Into>: Sized + 'env {
    type Error;

    fn into_java(self, env: &mut Env<'env>) -> Result<Into, Self::Error>;
}
