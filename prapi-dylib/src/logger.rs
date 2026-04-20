use jni::bind_java_type;

bind_java_type! {
    pub JLogger => java.util.logging.Logger,

    methods {
        fn severe(string: JString),
        fn warning(string: JString),
        fn info(string: JString),
    }
}
