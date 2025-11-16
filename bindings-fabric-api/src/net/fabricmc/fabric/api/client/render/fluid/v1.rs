///interface [FluidRenderHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/render/fluid/v1/FluidRenderHandler.html)
pub enum FluidRenderHandler {}
unsafe impl ::java_spaghetti::ReferenceType for FluidRenderHandler {}
unsafe impl ::java_spaghetti::JniType for FluidRenderHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/render/fluid/v1/FluidRenderHandler")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FluidRenderHandler
{
}
impl FluidRenderHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/render/fluid/v1/FluidRenderHandler",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FluidRenderHandlerRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/render/fluid/v1/FluidRenderHandlerRegistry.html)
pub enum FluidRenderHandlerRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for FluidRenderHandlerRegistry {}
unsafe impl ::java_spaghetti::JniType for FluidRenderHandlerRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/render/fluid/v1/FluidRenderHandlerRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FluidRenderHandlerRegistry
{
}
impl FluidRenderHandlerRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/render/fluid/v1/FluidRenderHandlerRegistry")) . as_global () }) . as_raw ()
    }
    ///**get** public static final [INSTANCE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/render/fluid/v1/FluidRenderHandlerRegistry.html#INSTANCE)
    pub fn INSTANCE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, FluidRenderHandlerRegistry>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD . get_or_init (| | :: java_spaghetti :: JFieldID :: from_raw (__jni_env . require_static_field (__jni_class , c"INSTANCE" , c"Lnet/fabricmc/fabric/api/client/render/fluid/v1/FluidRenderHandlerRegistry;"))) . as_raw () ;
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///final class [FluidRendering](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/render/fluid/v1/FluidRendering.html)
pub enum FluidRendering {}
unsafe impl ::java_spaghetti::ReferenceType for FluidRendering {}
unsafe impl ::java_spaghetti::JniType for FluidRendering {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/render/fluid/v1/FluidRendering")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FluidRendering
{
}
impl FluidRendering {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/render/fluid/v1/FluidRendering",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FluidRendering.DefaultRenderer](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/render/fluid/v1/FluidRendering.DefaultRenderer.html)
pub enum FluidRendering_DefaultRenderer {}
unsafe impl ::java_spaghetti::ReferenceType for FluidRendering_DefaultRenderer {}
unsafe impl ::java_spaghetti::JniType for FluidRendering_DefaultRenderer {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/render/fluid/v1/FluidRendering$DefaultRenderer")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FluidRendering_DefaultRenderer
{
}
impl FluidRendering_DefaultRenderer {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/render/fluid/v1/FluidRendering$DefaultRenderer")) . as_global () }) . as_raw ()
    }
}
///class [SimpleFluidRenderHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/render/fluid/v1/SimpleFluidRenderHandler.html)
pub enum SimpleFluidRenderHandler {}
unsafe impl ::java_spaghetti::ReferenceType for SimpleFluidRenderHandler {}
unsafe impl ::java_spaghetti::JniType for SimpleFluidRenderHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/render/fluid/v1/SimpleFluidRenderHandler")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FluidRenderHandler> for SimpleFluidRenderHandler {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for SimpleFluidRenderHandler
{
}
impl SimpleFluidRenderHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/render/fluid/v1/SimpleFluidRenderHandler",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[coloredWater](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/render/fluid/v1/SimpleFluidRenderHandler.html#coloredWater(int))
    pub fn coloredWater<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: i32,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SimpleFluidRenderHandler>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"coloredWater" , c"(I)Lnet/fabricmc/fabric/api/client/render/fluid/v1/SimpleFluidRenderHandler;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
