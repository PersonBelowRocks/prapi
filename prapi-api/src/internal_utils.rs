use ascii::AsciiStr;

#[macro_export]
macro_rules! nullable_string_getter {
    ($getter:ident) => {
        pastey::paste! {
            pub fn $getter(&self, env: &mut jni::Env) -> prapi_core::error::JniResult<Option<String>> {
                let name = self.[<native_ $getter>](env)?;
                if name.is_null() {
                    return Ok(None);
                } else {
                    return Ok(Some(name.to_string()));
                }
            }
        }

    };
}

#[macro_export]
macro_rules! uuid_getter {
    ($getter:ident) => {
        pastey::paste! {
            pub fn $getter(&self, env: &mut jni::Env) -> prapi_core::error::JniResult<uuid::Uuid> {
                let java_uuid: crate::java::JUuid = self.[<native_ $getter>](env)?;
                java_uuid.to_rust_uuid(env)
            }
        }
    };
}

// #[macro_export]
// macro_rules! impl_nullable_getter {
//     ($local:lifetime, $t:ty, $out:ty, $java_getter:ident, $rust_getter:ident) => {
//         impl<$local> $t {
//             pub fn $rust_getter(
//                 &self,
//                 env: &mut jni::Env<'local>,
//             ) -> prapi_core::error::JniResult<Option<$out>> {
//                 let obj: $out = self.$java_getter(env)?;
//                 if obj.is_null() {
//                     return Ok(None);
//                 } else {
//                     return Ok(Some(obj));
//                 }
//             }
//         }
//     };
// }

#[macro_export]
macro_rules! nullable_getter {
    ($local:lifetime, $out:ty, $getter:ident) => {
        pastey::paste! {
            pub fn $getter(
                &self,
                env: &mut jni::Env<$local>,
            ) -> prapi_core::error::JniResult<Option<$out>> {
                let obj: $out = self.[<native_ $getter>](env)?;
                if obj.is_null() {
                    return Ok(None);
                } else {
                    return Ok(Some(obj));
                }
            }
        }
    };
}

/// Implement a getter that converts a millisecond timestamp from Java to a Rust UTC [`DateTime`], or [`None`] if the timestamp from Java is 0.
/// This is seemingly a common pattern in the Bukkit API, so this helper macro should let us reduce our boilerplate footprint.
#[macro_export]
macro_rules! ms_timestamp_or_zero_getter {
    ($getter:ident) => {
        pastey::paste! {
            pub fn $getter(
                &self,
                env: &mut jni::Env<'local>,
            ) -> Result<
                Option<chrono::DateTime<chrono::Utc>>,
                terrors::OneOf<(prapi_core::error::JniError, prapi_core::error::InvalidTimestampError)>,
            > {
                let millis = self.[<native_ $getter>](env).map_err(terrors::OneOf::new)?;
                // A lot of the timestamp stuff in the Bukkit API has the following behaviour:
                // "If the player has never played before, this will return 0. Otherwise,
                // it will be the amount of milliseconds since midnight, January 1, 1970 UTC."
                // (taken from `OfflinePlayer#getFirstPlayed` javadocs)
                //
                // Therefore we return None if this is 0, since that's more correct than returning just 0.
                if millis == 0 {
                    return Ok(None);
                }

                let datetime = chrono::DateTime::from_timestamp_millis(millis)
                    .ok_or_else(|| terrors::OneOf::new(prapi_core::error::InvalidTimestampError(millis)))?;
                Ok(Some(datetime))
            }
        }
    };
}

/// Convert a [`const_format::AsciiStr`] to [`ascii::AsciiStr`].
#[inline]
pub(crate) fn const_ascii_to_ascii<'a>(const_ascii: const_format::AsciiStr<'a>) -> &'a AsciiStr {
    unsafe {
        // SAFETY: const_format::AsciiStr is valid ASCII, guaranteed at compile time.
        AsciiStr::from_ascii_unchecked(const_ascii.as_bytes())
    }
}
