///interface java/util/function/BiConsumer
pub enum BiConsumer {}
unsafe impl ::java_spaghetti::ReferenceType for BiConsumer {}
unsafe impl ::java_spaghetti::JniType for BiConsumer {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"java/util/function/BiConsumer")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::lang::Object> for BiConsumer {}
impl BiConsumer {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"java/util/function/BiConsumer"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///accept
    pub fn accept<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::super::lang::Object>,
        arg1: impl ::java_spaghetti::AsArg<super::super::lang::Object>,
    ) -> ::std::result::Result<(), ::java_spaghetti::Local<'env, super::super::lang::Throwable>>
    {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [
                ::java_spaghetti::AsJValue::as_jvalue(&arg0),
                ::java_spaghetti::AsJValue::as_jvalue(&arg1),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"accept",
                        c"(Ljava/lang/Object;Ljava/lang/Object;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///andThen
    pub fn andThen<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<BiConsumer>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, BiConsumer>>,
        ::java_spaghetti::Local<'env, super::super::lang::Throwable>,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"andThen",
                        c"(Ljava/util/function/BiConsumer;)Ljava/util/function/BiConsumer;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface java/util/function/Consumer
pub enum Consumer {}
unsafe impl ::java_spaghetti::ReferenceType for Consumer {}
unsafe impl ::java_spaghetti::JniType for Consumer {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"java/util/function/Consumer")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::lang::Object> for Consumer {}
impl Consumer {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"java/util/function/Consumer"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///accept
    pub fn accept<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::super::lang::Object>,
    ) -> ::std::result::Result<(), ::java_spaghetti::Local<'env, super::super::lang::Throwable>>
    {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"accept",
                        c"(Ljava/lang/Object;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///andThen
    pub fn andThen<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<Consumer>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, Consumer>>,
        ::java_spaghetti::Local<'env, super::super::lang::Throwable>,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"andThen",
                        c"(Ljava/util/function/Consumer;)Ljava/util/function/Consumer;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
