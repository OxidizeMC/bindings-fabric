///final class [ClientTags](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/tag/client/v1/ClientTags.html)
pub enum ClientTags {}
unsafe impl ::java_spaghetti::ReferenceType for ClientTags {}
unsafe impl ::java_spaghetti::JniType for ClientTags {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/tag/client/v1/ClientTags")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientTags
{
}
impl ClientTags {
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
                    __jni_env.require_class(c"net/fabricmc/fabric/api/tag/client/v1/ClientTags"),
                )
                .as_global()
            })
            .as_raw()
    }
}
