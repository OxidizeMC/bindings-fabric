///interface [FabricBlockStateParticleEffect](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/particle/v1/FabricBlockStateParticleEffect.html)
pub enum FabricBlockStateParticleEffect {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlockStateParticleEffect {}
unsafe impl ::java_spaghetti::JniType for FabricBlockStateParticleEffect {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/particle/v1/FabricBlockStateParticleEffect")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricBlockStateParticleEffect
{
}
impl FabricBlockStateParticleEffect {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/particle/v1/FabricBlockStateParticleEffect",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [FabricParticleTypes](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/particle/v1/FabricParticleTypes.html)
pub enum FabricParticleTypes {}
unsafe impl ::java_spaghetti::ReferenceType for FabricParticleTypes {}
unsafe impl ::java_spaghetti::JniType for FabricParticleTypes {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/particle/v1/FabricParticleTypes")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricParticleTypes
{
}
impl FabricParticleTypes {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/particle/v1/FabricParticleTypes"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [FabricParticleTypes.1](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/particle/v1/FabricParticleTypes.1.html)
enum FabricParticleTypes__1 {}
unsafe impl ::java_spaghetti::ReferenceType for FabricParticleTypes__1 {}
unsafe impl ::java_spaghetti::JniType for FabricParticleTypes__1 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/particle/v1/FabricParticleTypes$1")
    }
}
impl FabricParticleTypes__1 {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/particle/v1/FabricParticleTypes$1",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [FabricParticleTypes.2](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/particle/v1/FabricParticleTypes.2.html)
enum FabricParticleTypes__2 {}
unsafe impl ::java_spaghetti::ReferenceType for FabricParticleTypes__2 {}
unsafe impl ::java_spaghetti::JniType for FabricParticleTypes__2 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/particle/v1/FabricParticleTypes$2")
    }
}
impl FabricParticleTypes__2 {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/particle/v1/FabricParticleTypes$2",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [FabricParticleTypes.3](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/particle/v1/FabricParticleTypes.3.html)
enum FabricParticleTypes__3 {}
unsafe impl ::java_spaghetti::ReferenceType for FabricParticleTypes__3 {}
unsafe impl ::java_spaghetti::JniType for FabricParticleTypes__3 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/particle/v1/FabricParticleTypes$3")
    }
}
impl FabricParticleTypes__3 {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/particle/v1/FabricParticleTypes$3",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
