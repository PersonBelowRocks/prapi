use jni::Env;

/// A trait implemented by types that can be converted from a Java/JNI type or object.
/// The conversion function has access to the JNI [`Env`].
///
/// See also [`IntoJava`]
pub trait FromJava<'frame, From: 'frame>: Sized {
    type Error;

    fn from_java(env: &mut Env<'frame>, value: From) -> Result<Self, Self::Error>;
}

/// A trait implemented by types that can be converted into a Java/JNI type or object.
/// The conversion function has access to the JNI [`Env`].
///
/// See also [`FromJava`]
pub trait IntoJava<'frame, Into: 'frame>: Sized {
    type Error;

    fn into_java(self, env: &mut Env<'frame>) -> Result<Into, Self::Error>;
}
