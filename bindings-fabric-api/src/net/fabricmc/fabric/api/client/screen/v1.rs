///final class [ScreenEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.html)
pub enum ScreenEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenEvents {}
unsafe impl ::java_spaghetti::JniType for ScreenEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenEvents
{
}
impl ScreenEvents {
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
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [BEFORE_INIT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.html#BEFORE_INIT)
    pub fn BEFORE_INIT<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::super::event::Event>>
    {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"BEFORE_INIT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [AFTER_INIT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.html#AFTER_INIT)
    pub fn AFTER_INIT<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::super::event::Event>>
    {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"AFTER_INIT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ScreenEvents.AfterBackground](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.AfterBackground.html)
pub enum ScreenEvents_AfterBackground {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenEvents_AfterBackground {}
unsafe impl ::java_spaghetti::JniType for ScreenEvents_AfterBackground {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$AfterBackground")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenEvents_AfterBackground
{
}
impl ScreenEvents_AfterBackground {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$AfterBackground",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ScreenEvents.AfterInit](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.AfterInit.html)
pub enum ScreenEvents_AfterInit {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenEvents_AfterInit {}
unsafe impl ::java_spaghetti::JniType for ScreenEvents_AfterInit {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$AfterInit")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenEvents_AfterInit
{
}
impl ScreenEvents_AfterInit {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$AfterInit",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ScreenEvents.AfterRender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.AfterRender.html)
pub enum ScreenEvents_AfterRender {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenEvents_AfterRender {}
unsafe impl ::java_spaghetti::JniType for ScreenEvents_AfterRender {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$AfterRender")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenEvents_AfterRender
{
}
impl ScreenEvents_AfterRender {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$AfterRender",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ScreenEvents.AfterTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.AfterTick.html)
pub enum ScreenEvents_AfterTick {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenEvents_AfterTick {}
unsafe impl ::java_spaghetti::JniType for ScreenEvents_AfterTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$AfterTick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenEvents_AfterTick
{
}
impl ScreenEvents_AfterTick {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$AfterTick",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ScreenEvents.BeforeInit](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.BeforeInit.html)
pub enum ScreenEvents_BeforeInit {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenEvents_BeforeInit {}
unsafe impl ::java_spaghetti::JniType for ScreenEvents_BeforeInit {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$BeforeInit")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenEvents_BeforeInit
{
}
impl ScreenEvents_BeforeInit {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$BeforeInit",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ScreenEvents.BeforeRender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.BeforeRender.html)
pub enum ScreenEvents_BeforeRender {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenEvents_BeforeRender {}
unsafe impl ::java_spaghetti::JniType for ScreenEvents_BeforeRender {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$BeforeRender")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenEvents_BeforeRender
{
}
impl ScreenEvents_BeforeRender {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$BeforeRender",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ScreenEvents.BeforeTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.BeforeTick.html)
pub enum ScreenEvents_BeforeTick {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenEvents_BeforeTick {}
unsafe impl ::java_spaghetti::JniType for ScreenEvents_BeforeTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$BeforeTick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenEvents_BeforeTick
{
}
impl ScreenEvents_BeforeTick {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$BeforeTick",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ScreenEvents.Remove](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenEvents.Remove.html)
pub enum ScreenEvents_Remove {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenEvents_Remove {}
unsafe impl ::java_spaghetti::JniType for ScreenEvents_Remove {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$Remove")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenEvents_Remove
{
}
impl ScreenEvents_Remove {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenEvents$Remove",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ScreenKeyboardEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents.html)
pub enum ScreenKeyboardEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenKeyboardEvents {}
unsafe impl ::java_spaghetti::JniType for ScreenKeyboardEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenKeyboardEvents
{
}
impl ScreenKeyboardEvents {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ScreenKeyboardEvents.AfterKeyPress](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents.AfterKeyPress.html)
pub enum ScreenKeyboardEvents_AfterKeyPress {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenKeyboardEvents_AfterKeyPress {}
unsafe impl ::java_spaghetti::JniType for ScreenKeyboardEvents_AfterKeyPress {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$AfterKeyPress")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenKeyboardEvents_AfterKeyPress
{
}
impl ScreenKeyboardEvents_AfterKeyPress {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$AfterKeyPress")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenKeyboardEvents.AfterKeyRelease](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents.AfterKeyRelease.html)
pub enum ScreenKeyboardEvents_AfterKeyRelease {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenKeyboardEvents_AfterKeyRelease {}
unsafe impl ::java_spaghetti::JniType for ScreenKeyboardEvents_AfterKeyRelease {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$AfterKeyRelease")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenKeyboardEvents_AfterKeyRelease
{
}
impl ScreenKeyboardEvents_AfterKeyRelease {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$AfterKeyRelease")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenKeyboardEvents.AllowKeyPress](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents.AllowKeyPress.html)
pub enum ScreenKeyboardEvents_AllowKeyPress {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenKeyboardEvents_AllowKeyPress {}
unsafe impl ::java_spaghetti::JniType for ScreenKeyboardEvents_AllowKeyPress {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$AllowKeyPress")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenKeyboardEvents_AllowKeyPress
{
}
impl ScreenKeyboardEvents_AllowKeyPress {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$AllowKeyPress")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenKeyboardEvents.AllowKeyRelease](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents.AllowKeyRelease.html)
pub enum ScreenKeyboardEvents_AllowKeyRelease {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenKeyboardEvents_AllowKeyRelease {}
unsafe impl ::java_spaghetti::JniType for ScreenKeyboardEvents_AllowKeyRelease {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$AllowKeyRelease")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenKeyboardEvents_AllowKeyRelease
{
}
impl ScreenKeyboardEvents_AllowKeyRelease {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$AllowKeyRelease")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenKeyboardEvents.BeforeKeyPress](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents.BeforeKeyPress.html)
pub enum ScreenKeyboardEvents_BeforeKeyPress {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenKeyboardEvents_BeforeKeyPress {}
unsafe impl ::java_spaghetti::JniType for ScreenKeyboardEvents_BeforeKeyPress {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$BeforeKeyPress")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenKeyboardEvents_BeforeKeyPress
{
}
impl ScreenKeyboardEvents_BeforeKeyPress {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$BeforeKeyPress")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenKeyboardEvents.BeforeKeyRelease](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents.BeforeKeyRelease.html)
pub enum ScreenKeyboardEvents_BeforeKeyRelease {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenKeyboardEvents_BeforeKeyRelease {}
unsafe impl ::java_spaghetti::JniType for ScreenKeyboardEvents_BeforeKeyRelease {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$BeforeKeyRelease")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenKeyboardEvents_BeforeKeyRelease
{
}
impl ScreenKeyboardEvents_BeforeKeyRelease {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenKeyboardEvents$BeforeKeyRelease")) . as_global () }) . as_raw ()
    }
}
///final class [ScreenMouseEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.html)
pub enum ScreenMouseEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents
{
}
impl ScreenMouseEvents {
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
                        c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ScreenMouseEvents.AfterMouseClick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.AfterMouseClick.html)
pub enum ScreenMouseEvents_AfterMouseClick {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_AfterMouseClick {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_AfterMouseClick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AfterMouseClick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_AfterMouseClick
{
}
impl ScreenMouseEvents_AfterMouseClick {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AfterMouseClick")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.AfterMouseDrag](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.AfterMouseDrag.html)
pub enum ScreenMouseEvents_AfterMouseDrag {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_AfterMouseDrag {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_AfterMouseDrag {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AfterMouseDrag")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_AfterMouseDrag
{
}
impl ScreenMouseEvents_AfterMouseDrag {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AfterMouseDrag")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.AfterMouseRelease](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.AfterMouseRelease.html)
pub enum ScreenMouseEvents_AfterMouseRelease {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_AfterMouseRelease {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_AfterMouseRelease {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AfterMouseRelease")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_AfterMouseRelease
{
}
impl ScreenMouseEvents_AfterMouseRelease {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AfterMouseRelease")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.AfterMouseScroll](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.AfterMouseScroll.html)
pub enum ScreenMouseEvents_AfterMouseScroll {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_AfterMouseScroll {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_AfterMouseScroll {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AfterMouseScroll")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_AfterMouseScroll
{
}
impl ScreenMouseEvents_AfterMouseScroll {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AfterMouseScroll")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.AllowMouseClick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.AllowMouseClick.html)
pub enum ScreenMouseEvents_AllowMouseClick {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_AllowMouseClick {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_AllowMouseClick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AllowMouseClick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_AllowMouseClick
{
}
impl ScreenMouseEvents_AllowMouseClick {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AllowMouseClick")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.AllowMouseDrag](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.AllowMouseDrag.html)
pub enum ScreenMouseEvents_AllowMouseDrag {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_AllowMouseDrag {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_AllowMouseDrag {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AllowMouseDrag")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_AllowMouseDrag
{
}
impl ScreenMouseEvents_AllowMouseDrag {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AllowMouseDrag")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.AllowMouseRelease](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.AllowMouseRelease.html)
pub enum ScreenMouseEvents_AllowMouseRelease {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_AllowMouseRelease {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_AllowMouseRelease {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AllowMouseRelease")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_AllowMouseRelease
{
}
impl ScreenMouseEvents_AllowMouseRelease {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AllowMouseRelease")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.AllowMouseScroll](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.AllowMouseScroll.html)
pub enum ScreenMouseEvents_AllowMouseScroll {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_AllowMouseScroll {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_AllowMouseScroll {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AllowMouseScroll")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_AllowMouseScroll
{
}
impl ScreenMouseEvents_AllowMouseScroll {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$AllowMouseScroll")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.BeforeMouseClick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.BeforeMouseClick.html)
pub enum ScreenMouseEvents_BeforeMouseClick {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_BeforeMouseClick {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_BeforeMouseClick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$BeforeMouseClick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_BeforeMouseClick
{
}
impl ScreenMouseEvents_BeforeMouseClick {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$BeforeMouseClick")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.BeforeMouseDrag](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.BeforeMouseDrag.html)
pub enum ScreenMouseEvents_BeforeMouseDrag {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_BeforeMouseDrag {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_BeforeMouseDrag {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$BeforeMouseDrag")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_BeforeMouseDrag
{
}
impl ScreenMouseEvents_BeforeMouseDrag {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$BeforeMouseDrag")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.BeforeMouseRelease](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.BeforeMouseRelease.html)
pub enum ScreenMouseEvents_BeforeMouseRelease {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_BeforeMouseRelease {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_BeforeMouseRelease {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$BeforeMouseRelease")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_BeforeMouseRelease
{
}
impl ScreenMouseEvents_BeforeMouseRelease {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$BeforeMouseRelease")) . as_global () }) . as_raw ()
    }
}
///interface [ScreenMouseEvents.BeforeMouseScroll](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents.BeforeMouseScroll.html)
pub enum ScreenMouseEvents_BeforeMouseScroll {}
unsafe impl ::java_spaghetti::ReferenceType for ScreenMouseEvents_BeforeMouseScroll {}
unsafe impl ::java_spaghetti::JniType for ScreenMouseEvents_BeforeMouseScroll {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$BeforeMouseScroll")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ScreenMouseEvents_BeforeMouseScroll
{
}
impl ScreenMouseEvents_BeforeMouseScroll {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/screen/v1/ScreenMouseEvents$BeforeMouseScroll")) . as_global () }) . as_raw ()
    }
}
///final class [Screens](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/screen/v1/Screens.html)
pub enum Screens {}
unsafe impl ::java_spaghetti::ReferenceType for Screens {}
unsafe impl ::java_spaghetti::JniType for Screens {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/screen/v1/Screens")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for Screens
{
}
impl Screens {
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
                    __jni_env.require_class(c"net/fabricmc/fabric/api/client/screen/v1/Screens"),
                )
                .as_global()
            })
            .as_raw()
    }
}
