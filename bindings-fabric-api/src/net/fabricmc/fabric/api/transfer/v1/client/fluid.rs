///interface [FluidVariantRenderHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRenderHandler.html)
pub enum FluidVariantRenderHandler {}
unsafe impl ::java_spaghetti::ReferenceType for FluidVariantRenderHandler {}
unsafe impl ::java_spaghetti::JniType for FluidVariantRenderHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRenderHandler")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FluidVariantRenderHandler
{
}
impl FluidVariantRenderHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRenderHandler")) . as_global () }) . as_raw ()
    }
}
///final class [FluidVariantRendering](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRendering.html)
pub enum FluidVariantRendering {}
unsafe impl ::java_spaghetti::ReferenceType for FluidVariantRendering {}
unsafe impl ::java_spaghetti::JniType for FluidVariantRendering {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRendering")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FluidVariantRendering
{
}
impl FluidVariantRendering {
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
                        c"net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRendering",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getColor](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRendering.html#getColor(net.fabricmc.fabric.api.transfer.v1.fluid.FluidVariant))
    pub fn getColor_FluidVariant<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::super::fluid::FluidVariant>,
    ) -> ::std::result::Result<
        i32,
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
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"getColor",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant;)I",
                    ))
                })
                .as_raw();
            __jni_env.call_static_int_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FluidVariantRendering.1](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRendering.1.html)
enum FluidVariantRendering__1 {}
unsafe impl ::java_spaghetti::ReferenceType for FluidVariantRendering__1 {}
unsafe impl ::java_spaghetti::JniType for FluidVariantRendering__1 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRendering$1")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FluidVariantRenderHandler> for FluidVariantRendering__1 {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FluidVariantRendering__1
{
}
impl FluidVariantRendering__1 {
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
                        c"net/fabricmc/fabric/api/transfer/v1/client/fluid/FluidVariantRendering$1",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
