///final class [DoubleRule](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/DoubleRule.html)
pub enum DoubleRule {}
unsafe impl ::java_spaghetti::ReferenceType for DoubleRule {}
unsafe impl ::java_spaghetti::JniType for DoubleRule {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/gamerule/v1/rule/DoubleRule")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<ValidateableRule> for DoubleRule {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for DoubleRule
{
}
impl DoubleRule {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/gamerule/v1/rule/DoubleRule"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[method_20779](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/DoubleRule.html#method_20779())
    pub fn method_20779<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::java::lang::String,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_20779",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[method_20781](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/DoubleRule.html#method_20781())
    pub fn method_20781<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_20781",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[validate](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/DoubleRule.html#validate(java.lang.String))
    pub fn validate<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        bool,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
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
                        c"validate",
                        c"(Ljava/lang/String;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[get](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/DoubleRule.html#get())
    pub fn get<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        f64,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"get",
                        c"()D",
                    ))
                })
                .as_raw();
            __jni_env.call_double_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [EnumRule](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/EnumRule.html)
pub enum EnumRule {}
unsafe impl ::java_spaghetti::ReferenceType for EnumRule {}
unsafe impl ::java_spaghetti::JniType for EnumRule {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/gamerule/v1/rule/EnumRule")
    }
}
impl EnumRule {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/gamerule/v1/rule/EnumRule"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[method_20779](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/EnumRule.html#method_20779())
    pub fn method_20779<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::java::lang::String,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_20779",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[method_20781](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/EnumRule.html#method_20781())
    pub fn method_20781<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_20781",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[toString](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/EnumRule.html#toString())
    pub fn toString<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::java::lang::String,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"toString",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[cycle](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/EnumRule.html#cycle())
    pub fn cycle<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"cycle",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ValidateableRule](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/ValidateableRule.html)
pub enum ValidateableRule {}
unsafe impl ::java_spaghetti::ReferenceType for ValidateableRule {}
unsafe impl ::java_spaghetti::JniType for ValidateableRule {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/gamerule/v1/rule/ValidateableRule")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ValidateableRule
{
}
impl ValidateableRule {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/gamerule/v1/rule/ValidateableRule",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[validate](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/rule/ValidateableRule.html#validate(java.lang.String))
    pub fn validate<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        bool,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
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
                        c"validate",
                        c"(Ljava/lang/String;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
