///final class [ResourceReloaderKeys](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys.html)
pub enum ResourceReloaderKeys {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceReloaderKeys {}
unsafe impl ::java_spaghetti::JniType for ResourceReloaderKeys {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ResourceReloaderKeys
{
}
impl ResourceReloaderKeys {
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
                        c"net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ResourceReloaderKeys.Client](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys.Client.html)
pub enum ResourceReloaderKeys_Client {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceReloaderKeys_Client {}
unsafe impl ::java_spaghetti::JniType for ResourceReloaderKeys_Client {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys$Client")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ResourceReloaderKeys_Client
{
}
impl ResourceReloaderKeys_Client {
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
                        c"net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys$Client",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ResourceReloaderKeys.Server](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys.Server.html)
pub enum ResourceReloaderKeys_Server {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceReloaderKeys_Server {}
unsafe impl ::java_spaghetti::JniType for ResourceReloaderKeys_Server {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys$Server")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ResourceReloaderKeys_Server
{
}
impl ResourceReloaderKeys_Server {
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
                        c"net/fabricmc/fabric/api/resource/v1/reloader/ResourceReloaderKeys$Server",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [SimpleResourceReloader](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/v1/reloader/SimpleResourceReloader.html)
pub enum SimpleResourceReloader {}
unsafe impl ::java_spaghetti::ReferenceType for SimpleResourceReloader {}
unsafe impl ::java_spaghetti::JniType for SimpleResourceReloader {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/v1/reloader/SimpleResourceReloader")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for SimpleResourceReloader
{
}
impl SimpleResourceReloader {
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
                        c"net/fabricmc/fabric/api/resource/v1/reloader/SimpleResourceReloader",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[SimpleResourceReloader](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/v1/reloader/SimpleResourceReloader.html#SimpleResourceReloader())
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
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
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
