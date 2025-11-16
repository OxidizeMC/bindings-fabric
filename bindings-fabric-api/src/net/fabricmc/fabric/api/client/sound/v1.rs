///interface [FabricSoundInstance](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/sound/v1/FabricSoundInstance.html)
pub enum FabricSoundInstance {}
unsafe impl ::java_spaghetti::ReferenceType for FabricSoundInstance {}
unsafe impl ::java_spaghetti::JniType for FabricSoundInstance {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/sound/v1/FabricSoundInstance")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricSoundInstance
{
}
impl FabricSoundInstance {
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
                        c"net/fabricmc/fabric/api/client/sound/v1/FabricSoundInstance",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
