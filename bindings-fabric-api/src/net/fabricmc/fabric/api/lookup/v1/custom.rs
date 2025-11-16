///interface [ApiLookupMap](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap.html)
pub enum ApiLookupMap {}
unsafe impl ::java_spaghetti::ReferenceType for ApiLookupMap {}
unsafe impl ::java_spaghetti::JniType for ApiLookupMap {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ApiLookupMap
{
}
impl ApiLookupMap {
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
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[create](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap.html#create(net.fabricmc.fabric.api.lookup.v1.custom.ApiLookupMap.LookupConstructor))
    pub fn create_LookupConstructor<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<ApiLookupMap_LookupConstructor>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ApiLookupMap>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"create" , c"(Lnet/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap$LookupConstructor;)Lnet/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[create](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap.html#create(net.fabricmc.fabric.api.lookup.v1.custom.ApiLookupMap.LookupFactory))
    #[deprecated]
    pub fn create_LookupFactory<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<ApiLookupMap_LookupFactory>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ApiLookupMap>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"create" , c"(Lnet/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap$LookupFactory;)Lnet/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ApiLookupMap.LookupConstructor](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap.LookupConstructor.html)
pub enum ApiLookupMap_LookupConstructor {}
unsafe impl ::java_spaghetti::ReferenceType for ApiLookupMap_LookupConstructor {}
unsafe impl ::java_spaghetti::JniType for ApiLookupMap_LookupConstructor {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap$LookupConstructor")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ApiLookupMap_LookupConstructor
{
}
impl ApiLookupMap_LookupConstructor {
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
                        c"net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap$LookupConstructor",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ApiLookupMap.LookupFactory](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap.LookupFactory.html)
#[deprecated]
pub enum ApiLookupMap_LookupFactory {}
unsafe impl ::java_spaghetti::ReferenceType for ApiLookupMap_LookupFactory {}
unsafe impl ::java_spaghetti::JniType for ApiLookupMap_LookupFactory {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap$LookupFactory")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ApiLookupMap_LookupFactory
{
}
impl ApiLookupMap_LookupFactory {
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
                        c"net/fabricmc/fabric/api/lookup/v1/custom/ApiLookupMap$LookupFactory",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ApiProviderMap](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/custom/ApiProviderMap.html)
pub enum ApiProviderMap {}
unsafe impl ::java_spaghetti::ReferenceType for ApiProviderMap {}
unsafe impl ::java_spaghetti::JniType for ApiProviderMap {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/lookup/v1/custom/ApiProviderMap")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ApiProviderMap
{
}
impl ApiProviderMap {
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
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/lookup/v1/custom/ApiProviderMap"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[create](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/custom/ApiProviderMap.html#create())
    pub fn create<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ApiProviderMap>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"create",
                        c"()Lnet/fabricmc/fabric/api/lookup/v1/custom/ApiProviderMap;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[get](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/custom/ApiProviderMap.html#get(java.lang.Object))
    pub fn get<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::Object,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::java::lang::Object,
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
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"get",
                        c"(Ljava/lang/Object;)Ljava/lang/Object;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[putIfAbsent](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/custom/ApiProviderMap.html#putIfAbsent(java.lang.Object,java.lang.Object))
    pub fn putIfAbsent<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::Object,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::java::lang::Object,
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
                        c"putIfAbsent",
                        c"(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
