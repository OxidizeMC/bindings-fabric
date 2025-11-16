///interface [ExtendedScreenHandlerFactory](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/screenhandler/v1/ExtendedScreenHandlerFactory.html)
pub enum ExtendedScreenHandlerFactory {}
unsafe impl ::java_spaghetti::ReferenceType for ExtendedScreenHandlerFactory {}
unsafe impl ::java_spaghetti::JniType for ExtendedScreenHandlerFactory {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/screenhandler/v1/ExtendedScreenHandlerFactory")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ExtendedScreenHandlerFactory
{
}
impl ExtendedScreenHandlerFactory {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/screenhandler/v1/ExtendedScreenHandlerFactory",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [ExtendedScreenHandlerType](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/screenhandler/v1/ExtendedScreenHandlerType.html)
pub enum ExtendedScreenHandlerType {}
unsafe impl ::java_spaghetti::ReferenceType for ExtendedScreenHandlerType {}
unsafe impl ::java_spaghetti::JniType for ExtendedScreenHandlerType {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/screenhandler/v1/ExtendedScreenHandlerType")
    }
}
impl ExtendedScreenHandlerType {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/screenhandler/v1/ExtendedScreenHandlerType",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ExtendedScreenHandlerType.ExtendedFactory](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/screenhandler/v1/ExtendedScreenHandlerType.ExtendedFactory.html)
pub enum ExtendedScreenHandlerType_ExtendedFactory {}
unsafe impl ::java_spaghetti::ReferenceType for ExtendedScreenHandlerType_ExtendedFactory {}
unsafe impl ::java_spaghetti::JniType for ExtendedScreenHandlerType_ExtendedFactory {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/screenhandler/v1/ExtendedScreenHandlerType$ExtendedFactory",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ExtendedScreenHandlerType_ExtendedFactory
{
}
impl ExtendedScreenHandlerType_ExtendedFactory {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/screenhandler/v1/ExtendedScreenHandlerType$ExtendedFactory")) . as_global () }) . as_raw ()
    }
}
///interface [FabricScreenHandlerFactory](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/screenhandler/v1/FabricScreenHandlerFactory.html)
pub enum FabricScreenHandlerFactory {}
unsafe impl ::java_spaghetti::ReferenceType for FabricScreenHandlerFactory {}
unsafe impl ::java_spaghetti::JniType for FabricScreenHandlerFactory {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/screenhandler/v1/FabricScreenHandlerFactory")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricScreenHandlerFactory
{
}
impl FabricScreenHandlerFactory {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/screenhandler/v1/FabricScreenHandlerFactory",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[shouldCloseCurrentScreen](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/screenhandler/v1/FabricScreenHandlerFactory.html#shouldCloseCurrentScreen())
    pub fn shouldCloseCurrentScreen<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"shouldCloseCurrentScreen",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
