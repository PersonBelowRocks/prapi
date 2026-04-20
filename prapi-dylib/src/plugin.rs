use jni::bind_java_type;

bind_java_type! {
    pub JPlugin => lgbt.purrson.prapi.Prapi,

    type_map = {
        crate::logger::JLogger => java.util.logging.Logger,
    },

    methods {
        fn get_logger() -> crate::logger::JLogger,
    }
}
