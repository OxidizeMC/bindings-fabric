///final class [C2SConfigurationChannelEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents.html)
pub enum C2SConfigurationChannelEvents {}
unsafe impl ::java_spaghetti::ReferenceType for C2SConfigurationChannelEvents {}
unsafe impl ::java_spaghetti::JniType for C2SConfigurationChannelEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for C2SConfigurationChannelEvents
{
}
impl C2SConfigurationChannelEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents")) . as_global () }) . as_raw ()
    }
    ///**get** public static final [REGISTER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents.html#REGISTER)
    pub fn REGISTER<'env>(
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
                        c"REGISTER",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [UNREGISTER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents.html#UNREGISTER)
    pub fn UNREGISTER<'env>(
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
                        c"UNREGISTER",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [C2SConfigurationChannelEvents.Register](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents.Register.html)
pub enum C2SConfigurationChannelEvents_Register {}
unsafe impl ::java_spaghetti::ReferenceType for C2SConfigurationChannelEvents_Register {}
unsafe impl ::java_spaghetti::JniType for C2SConfigurationChannelEvents_Register {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents$Register",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for C2SConfigurationChannelEvents_Register
{
}
impl C2SConfigurationChannelEvents_Register {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents$Register")) . as_global () }) . as_raw ()
    }
}
///interface [C2SConfigurationChannelEvents.Unregister](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents.Unregister.html)
pub enum C2SConfigurationChannelEvents_Unregister {}
unsafe impl ::java_spaghetti::ReferenceType for C2SConfigurationChannelEvents_Unregister {}
unsafe impl ::java_spaghetti::JniType for C2SConfigurationChannelEvents_Unregister {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents$Unregister")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for C2SConfigurationChannelEvents_Unregister
{
}
impl C2SConfigurationChannelEvents_Unregister {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/C2SConfigurationChannelEvents$Unregister")) . as_global () }) . as_raw ()
    }
}
///final class [C2SPlayChannelEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents.html)
pub enum C2SPlayChannelEvents {}
unsafe impl ::java_spaghetti::ReferenceType for C2SPlayChannelEvents {}
unsafe impl ::java_spaghetti::JniType for C2SPlayChannelEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for C2SPlayChannelEvents
{
}
impl C2SPlayChannelEvents {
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
                        c"net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [REGISTER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents.html#REGISTER)
    pub fn REGISTER<'env>(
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
                        c"REGISTER",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [UNREGISTER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents.html#UNREGISTER)
    pub fn UNREGISTER<'env>(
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
                        c"UNREGISTER",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [C2SPlayChannelEvents.Register](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents.Register.html)
pub enum C2SPlayChannelEvents_Register {}
unsafe impl ::java_spaghetti::ReferenceType for C2SPlayChannelEvents_Register {}
unsafe impl ::java_spaghetti::JniType for C2SPlayChannelEvents_Register {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents$Register")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for C2SPlayChannelEvents_Register
{
}
impl C2SPlayChannelEvents_Register {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents$Register")) . as_global () }) . as_raw ()
    }
}
///interface [C2SPlayChannelEvents.Unregister](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents.Unregister.html)
pub enum C2SPlayChannelEvents_Unregister {}
unsafe impl ::java_spaghetti::ReferenceType for C2SPlayChannelEvents_Unregister {}
unsafe impl ::java_spaghetti::JniType for C2SPlayChannelEvents_Unregister {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents$Unregister")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for C2SPlayChannelEvents_Unregister
{
}
impl C2SPlayChannelEvents_Unregister {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/C2SPlayChannelEvents$Unregister")) . as_global () }) . as_raw ()
    }
}
///final class [ClientConfigurationConnectionEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.html)
pub enum ClientConfigurationConnectionEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientConfigurationConnectionEvents {}
unsafe impl ::java_spaghetti::JniType for ClientConfigurationConnectionEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientConfigurationConnectionEvents
{
}
impl ClientConfigurationConnectionEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents")) . as_global () }) . as_raw ()
    }
    ///**get** public static final [INIT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.html#INIT)
    pub fn INIT<'env>(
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
                        c"INIT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [START](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.html#START)
    pub fn START<'env>(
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
                        c"START",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [COMPLETE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.html#COMPLETE)
    pub fn COMPLETE<'env>(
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
                        c"COMPLETE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [DISCONNECT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.html#DISCONNECT)
    pub fn DISCONNECT<'env>(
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
                        c"DISCONNECT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [READY](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.html#READY)
    #[deprecated]
    pub fn READY<'env>(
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
                        c"READY",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ClientConfigurationConnectionEvents.Complete](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.Complete.html)
pub enum ClientConfigurationConnectionEvents_Complete {}
unsafe impl ::java_spaghetti::ReferenceType for ClientConfigurationConnectionEvents_Complete {}
unsafe impl ::java_spaghetti::JniType for ClientConfigurationConnectionEvents_Complete {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Complete")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientConfigurationConnectionEvents_Complete
{
}
impl ClientConfigurationConnectionEvents_Complete {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Complete")) . as_global () }) . as_raw ()
    }
}
///interface [ClientConfigurationConnectionEvents.Disconnect](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.Disconnect.html)
pub enum ClientConfigurationConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::ReferenceType for ClientConfigurationConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::JniType for ClientConfigurationConnectionEvents_Disconnect {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Disconnect")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientConfigurationConnectionEvents_Disconnect
{
}
impl ClientConfigurationConnectionEvents_Disconnect {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Disconnect")) . as_global () }) . as_raw ()
    }
}
///interface [ClientConfigurationConnectionEvents.Init](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.Init.html)
pub enum ClientConfigurationConnectionEvents_Init {}
unsafe impl ::java_spaghetti::ReferenceType for ClientConfigurationConnectionEvents_Init {}
unsafe impl ::java_spaghetti::JniType for ClientConfigurationConnectionEvents_Init {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Init")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientConfigurationConnectionEvents_Init
{
}
impl ClientConfigurationConnectionEvents_Init {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Init")) . as_global () }) . as_raw ()
    }
}
///interface [ClientConfigurationConnectionEvents.Ready](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.Ready.html)
#[deprecated]
pub enum ClientConfigurationConnectionEvents_Ready {}
unsafe impl ::java_spaghetti::ReferenceType for ClientConfigurationConnectionEvents_Ready {}
unsafe impl ::java_spaghetti::JniType for ClientConfigurationConnectionEvents_Ready {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Ready")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientConfigurationConnectionEvents_Ready
{
}
impl ClientConfigurationConnectionEvents_Ready {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Ready")) . as_global () }) . as_raw ()
    }
}
///interface [ClientConfigurationConnectionEvents.Start](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents.Start.html)
pub enum ClientConfigurationConnectionEvents_Start {}
unsafe impl ::java_spaghetti::ReferenceType for ClientConfigurationConnectionEvents_Start {}
unsafe impl ::java_spaghetti::JniType for ClientConfigurationConnectionEvents_Start {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Start")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientConfigurationConnectionEvents_Start
{
}
impl ClientConfigurationConnectionEvents_Start {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationConnectionEvents$Start")) . as_global () }) . as_raw ()
    }
}
///final class [ClientConfigurationNetworking](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking.html)
pub enum ClientConfigurationNetworking {}
unsafe impl ::java_spaghetti::ReferenceType for ClientConfigurationNetworking {}
unsafe impl ::java_spaghetti::JniType for ClientConfigurationNetworking {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientConfigurationNetworking
{
}
impl ClientConfigurationNetworking {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking")) . as_global () }) . as_raw ()
    }
    ///[getSender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking.html#getSender())
    pub fn getSender<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::networking::v1::PacketSender>,
        >,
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
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"getSender",
                        c"()Lnet/fabricmc/fabric/api/networking/v1/PacketSender;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientConfigurationNetworking.ConfigurationPayloadHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking.ConfigurationPayloadHandler.html)
pub enum ClientConfigurationNetworking_ConfigurationPayloadHandler {}
unsafe impl ::java_spaghetti::ReferenceType
    for ClientConfigurationNetworking_ConfigurationPayloadHandler
{
}
unsafe impl ::java_spaghetti::JniType
    for ClientConfigurationNetworking_ConfigurationPayloadHandler
{
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking$ConfigurationPayloadHandler")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientConfigurationNetworking_ConfigurationPayloadHandler
{
}
impl ClientConfigurationNetworking_ConfigurationPayloadHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking$ConfigurationPayloadHandler")) . as_global () }) . as_raw ()
    }
}
///interface [ClientConfigurationNetworking.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking.Context.html)
pub enum ClientConfigurationNetworking_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ClientConfigurationNetworking_Context {}
unsafe impl ::java_spaghetti::JniType for ClientConfigurationNetworking_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking$Context",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientConfigurationNetworking_Context
{
}
impl ClientConfigurationNetworking_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking$Context")) . as_global () }) . as_raw ()
    }
    ///[responseSender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientConfigurationNetworking.Context.html#responseSender())
    pub fn responseSender<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::networking::v1::PacketSender>,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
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
                        c"responseSender",
                        c"()Lnet/fabricmc/fabric/api/networking/v1/PacketSender;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [ClientLoginConnectionEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents.html)
pub enum ClientLoginConnectionEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientLoginConnectionEvents {}
unsafe impl ::java_spaghetti::JniType for ClientLoginConnectionEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientLoginConnectionEvents
{
}
impl ClientLoginConnectionEvents {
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
                        c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [INIT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents.html#INIT)
    pub fn INIT<'env>(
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
                        c"INIT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [QUERY_START](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents.html#QUERY_START)
    pub fn QUERY_START<'env>(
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
                        c"QUERY_START",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [DISCONNECT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents.html#DISCONNECT)
    pub fn DISCONNECT<'env>(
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
                        c"DISCONNECT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ClientLoginConnectionEvents.Disconnect](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents.Disconnect.html)
pub enum ClientLoginConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::ReferenceType for ClientLoginConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::JniType for ClientLoginConnectionEvents_Disconnect {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents$Disconnect",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientLoginConnectionEvents_Disconnect
{
}
impl ClientLoginConnectionEvents_Disconnect {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents$Disconnect")) . as_global () }) . as_raw ()
    }
}
///interface [ClientLoginConnectionEvents.Init](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents.Init.html)
pub enum ClientLoginConnectionEvents_Init {}
unsafe impl ::java_spaghetti::ReferenceType for ClientLoginConnectionEvents_Init {}
unsafe impl ::java_spaghetti::JniType for ClientLoginConnectionEvents_Init {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents$Init")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientLoginConnectionEvents_Init
{
}
impl ClientLoginConnectionEvents_Init {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents$Init")) . as_global () }) . as_raw ()
    }
}
///interface [ClientLoginConnectionEvents.QueryStart](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents.QueryStart.html)
pub enum ClientLoginConnectionEvents_QueryStart {}
unsafe impl ::java_spaghetti::ReferenceType for ClientLoginConnectionEvents_QueryStart {}
unsafe impl ::java_spaghetti::JniType for ClientLoginConnectionEvents_QueryStart {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents$QueryStart",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientLoginConnectionEvents_QueryStart
{
}
impl ClientLoginConnectionEvents_QueryStart {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginConnectionEvents$QueryStart")) . as_global () }) . as_raw ()
    }
}
///final class [ClientLoginNetworking](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientLoginNetworking.html)
pub enum ClientLoginNetworking {}
unsafe impl ::java_spaghetti::ReferenceType for ClientLoginNetworking {}
unsafe impl ::java_spaghetti::JniType for ClientLoginNetworking {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginNetworking")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientLoginNetworking
{
}
impl ClientLoginNetworking {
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
                        c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginNetworking",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ClientLoginNetworking.LoginQueryRequestHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientLoginNetworking.LoginQueryRequestHandler.html)
pub enum ClientLoginNetworking_LoginQueryRequestHandler {}
unsafe impl ::java_spaghetti::ReferenceType for ClientLoginNetworking_LoginQueryRequestHandler {}
unsafe impl ::java_spaghetti::JniType for ClientLoginNetworking_LoginQueryRequestHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginNetworking$LoginQueryRequestHandler")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientLoginNetworking_LoginQueryRequestHandler
{
}
impl ClientLoginNetworking_LoginQueryRequestHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientLoginNetworking$LoginQueryRequestHandler")) . as_global () }) . as_raw ()
    }
}
///final class [ClientPlayConnectionEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents.html)
pub enum ClientPlayConnectionEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientPlayConnectionEvents {}
unsafe impl ::java_spaghetti::JniType for ClientPlayConnectionEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientPlayConnectionEvents
{
}
impl ClientPlayConnectionEvents {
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
                        c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [INIT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents.html#INIT)
    pub fn INIT<'env>(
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
                        c"INIT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [JOIN](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents.html#JOIN)
    pub fn JOIN<'env>(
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
                        c"JOIN",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [DISCONNECT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents.html#DISCONNECT)
    pub fn DISCONNECT<'env>(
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
                        c"DISCONNECT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ClientPlayConnectionEvents.Disconnect](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents.Disconnect.html)
pub enum ClientPlayConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::ReferenceType for ClientPlayConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::JniType for ClientPlayConnectionEvents_Disconnect {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents$Disconnect",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientPlayConnectionEvents_Disconnect
{
}
impl ClientPlayConnectionEvents_Disconnect {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents$Disconnect")) . as_global () }) . as_raw ()
    }
}
///interface [ClientPlayConnectionEvents.Init](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents.Init.html)
pub enum ClientPlayConnectionEvents_Init {}
unsafe impl ::java_spaghetti::ReferenceType for ClientPlayConnectionEvents_Init {}
unsafe impl ::java_spaghetti::JniType for ClientPlayConnectionEvents_Init {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents$Init")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientPlayConnectionEvents_Init
{
}
impl ClientPlayConnectionEvents_Init {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents$Init")) . as_global () }) . as_raw ()
    }
}
///interface [ClientPlayConnectionEvents.Join](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents.Join.html)
pub enum ClientPlayConnectionEvents_Join {}
unsafe impl ::java_spaghetti::ReferenceType for ClientPlayConnectionEvents_Join {}
unsafe impl ::java_spaghetti::JniType for ClientPlayConnectionEvents_Join {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents$Join")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientPlayConnectionEvents_Join
{
}
impl ClientPlayConnectionEvents_Join {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayConnectionEvents$Join")) . as_global () }) . as_raw ()
    }
}
///final class [ClientPlayNetworking](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking.html)
pub enum ClientPlayNetworking {}
unsafe impl ::java_spaghetti::ReferenceType for ClientPlayNetworking {}
unsafe impl ::java_spaghetti::JniType for ClientPlayNetworking {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientPlayNetworking
{
}
impl ClientPlayNetworking {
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
                        c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getSender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking.html#getSender())
    pub fn getSender<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::networking::v1::PacketSender>,
        >,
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
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"getSender",
                        c"()Lnet/fabricmc/fabric/api/networking/v1/PacketSender;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientPlayNetworking.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking.Context.html)
pub enum ClientPlayNetworking_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ClientPlayNetworking_Context {}
unsafe impl ::java_spaghetti::JniType for ClientPlayNetworking_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking$Context")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientPlayNetworking_Context
{
}
impl ClientPlayNetworking_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking$Context")) . as_global () }) . as_raw ()
    }
    ///[responseSender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking.Context.html#responseSender())
    pub fn responseSender<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::networking::v1::PacketSender>,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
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
                        c"responseSender",
                        c"()Lnet/fabricmc/fabric/api/networking/v1/PacketSender;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientPlayNetworking.PlayPayloadHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking.PlayPayloadHandler.html)
pub enum ClientPlayNetworking_PlayPayloadHandler {}
unsafe impl ::java_spaghetti::ReferenceType for ClientPlayNetworking_PlayPayloadHandler {}
unsafe impl ::java_spaghetti::JniType for ClientPlayNetworking_PlayPayloadHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking$PlayPayloadHandler",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientPlayNetworking_PlayPayloadHandler
{
}
impl ClientPlayNetworking_PlayPayloadHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/networking/v1/ClientPlayNetworking$PlayPayloadHandler")) . as_global () }) . as_raw ()
    }
}
