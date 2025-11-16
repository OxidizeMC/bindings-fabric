///class [FabricModelProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/provider/FabricModelProvider.html)
pub enum FabricModelProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricModelProvider {}
unsafe impl ::java_spaghetti::JniType for FabricModelProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/datagen/v1/provider/FabricModelProvider")
    }
}
impl FabricModelProvider {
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
                        c"net/fabricmc/fabric/api/client/datagen/v1/provider/FabricModelProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[FabricModelProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/provider/FabricModelProvider.html#FabricModelProvider(net.fabricmc.fabric.api.datagen.v1.FabricDataOutput))
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::super::super::super::datagen::v1::FabricDataOutput>,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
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
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"(Lnet/fabricmc/fabric/api/datagen/v1/FabricDataOutput;)V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FabricSoundsProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/provider/FabricSoundsProvider.html)
pub enum FabricSoundsProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricSoundsProvider {}
unsafe impl ::java_spaghetti::JniType for FabricSoundsProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/datagen/v1/provider/FabricSoundsProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FabricSoundsProvider
{
}
impl FabricSoundsProvider {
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
                        c"net/fabricmc/fabric/api/client/datagen/v1/provider/FabricSoundsProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricSoundsProvider.SoundExporter](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/provider/FabricSoundsProvider.SoundExporter.html)
pub enum FabricSoundsProvider_SoundExporter {}
unsafe impl ::java_spaghetti::ReferenceType for FabricSoundsProvider_SoundExporter {}
unsafe impl ::java_spaghetti::JniType for FabricSoundsProvider_SoundExporter {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/datagen/v1/provider/FabricSoundsProvider$SoundExporter")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FabricSoundsProvider_SoundExporter
{
}
impl FabricSoundsProvider_SoundExporter {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/datagen/v1/provider/FabricSoundsProvider$SoundExporter")) . as_global () }) . as_raw ()
    }
}
