///interface [HudElement](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/rendering/v1/hud/HudElement.html)
pub enum HudElement {}
unsafe impl ::java_spaghetti::ReferenceType for HudElement {}
unsafe impl ::java_spaghetti::JniType for HudElement {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/rendering/v1/hud/HudElement")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for HudElement
{
}
impl HudElement {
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
                        c"net/fabricmc/fabric/api/client/rendering/v1/hud/HudElement",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [HudElementRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/rendering/v1/hud/HudElementRegistry.html)
pub enum HudElementRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for HudElementRegistry {}
unsafe impl ::java_spaghetti::JniType for HudElementRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/rendering/v1/hud/HudElementRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for HudElementRegistry
{
}
impl HudElementRegistry {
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
                        c"net/fabricmc/fabric/api/client/rendering/v1/hud/HudElementRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [HudStatusBarHeightRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/rendering/v1/hud/HudStatusBarHeightRegistry.html)
pub enum HudStatusBarHeightRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for HudStatusBarHeightRegistry {}
unsafe impl ::java_spaghetti::JniType for HudStatusBarHeightRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/rendering/v1/hud/HudStatusBarHeightRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for HudStatusBarHeightRegistry
{
}
impl HudStatusBarHeightRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/rendering/v1/hud/HudStatusBarHeightRegistry")) . as_global () }) . as_raw ()
    }
}
///interface [StatusBarHeightProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/rendering/v1/hud/StatusBarHeightProvider.html)
pub enum StatusBarHeightProvider {}
unsafe impl ::java_spaghetti::ReferenceType for StatusBarHeightProvider {}
unsafe impl ::java_spaghetti::JniType for StatusBarHeightProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/rendering/v1/hud/StatusBarHeightProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for StatusBarHeightProvider
{
}
impl StatusBarHeightProvider {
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
                        c"net/fabricmc/fabric/api/client/rendering/v1/hud/StatusBarHeightProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [VanillaHudElements](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/rendering/v1/hud/VanillaHudElements.html)
pub enum VanillaHudElements {}
unsafe impl ::java_spaghetti::ReferenceType for VanillaHudElements {}
unsafe impl ::java_spaghetti::JniType for VanillaHudElements {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/rendering/v1/hud/VanillaHudElements")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for VanillaHudElements
{
}
impl VanillaHudElements {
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
                        c"net/fabricmc/fabric/api/client/rendering/v1/hud/VanillaHudElements",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
