pub mod client;
pub mod convention;
///interface [FabricTagKey](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/tag/FabricTagKey.html)
pub enum FabricTagKey {}
unsafe impl ::java_spaghetti::ReferenceType for FabricTagKey {}
unsafe impl ::java_spaghetti::JniType for FabricTagKey {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/tag/FabricTagKey")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FabricTagKey
{
}
impl FabricTagKey {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/tag/FabricTagKey"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getTranslationKey](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/tag/FabricTagKey.html#getTranslationKey())
    pub fn getTranslationKey<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::String>,
        >,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"getTranslationKey",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
