///final class [ClientReceiveMessageEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.html)
pub enum ClientReceiveMessageEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientReceiveMessageEvents {}
unsafe impl ::java_spaghetti::JniType for ClientReceiveMessageEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientReceiveMessageEvents
{
}
impl ClientReceiveMessageEvents {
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
                        c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [ALLOW_CHAT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.html#ALLOW_CHAT)
    pub fn ALLOW_CHAT<'env>(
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
                        c"ALLOW_CHAT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_GAME](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.html#ALLOW_GAME)
    pub fn ALLOW_GAME<'env>(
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
                        c"ALLOW_GAME",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [MODIFY_GAME](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.html#MODIFY_GAME)
    pub fn MODIFY_GAME<'env>(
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
                        c"MODIFY_GAME",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CHAT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.html#CHAT)
    pub fn CHAT<'env>(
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
                        c"CHAT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [GAME](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.html#GAME)
    pub fn GAME<'env>(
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
                        c"GAME",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CHAT_CANCELED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.html#CHAT_CANCELED)
    pub fn CHAT_CANCELED<'env>(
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
                        c"CHAT_CANCELED",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [GAME_CANCELED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.html#GAME_CANCELED)
    pub fn GAME_CANCELED<'env>(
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
                        c"GAME_CANCELED",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ClientReceiveMessageEvents.AllowChat](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.AllowChat.html)
pub enum ClientReceiveMessageEvents_AllowChat {}
unsafe impl ::java_spaghetti::ReferenceType for ClientReceiveMessageEvents_AllowChat {}
unsafe impl ::java_spaghetti::JniType for ClientReceiveMessageEvents_AllowChat {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$AllowChat")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientReceiveMessageEvents_AllowChat
{
}
impl ClientReceiveMessageEvents_AllowChat {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$AllowChat")) . as_global () }) . as_raw ()
    }
}
///interface [ClientReceiveMessageEvents.AllowGame](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.AllowGame.html)
pub enum ClientReceiveMessageEvents_AllowGame {}
unsafe impl ::java_spaghetti::ReferenceType for ClientReceiveMessageEvents_AllowGame {}
unsafe impl ::java_spaghetti::JniType for ClientReceiveMessageEvents_AllowGame {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$AllowGame")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientReceiveMessageEvents_AllowGame
{
}
impl ClientReceiveMessageEvents_AllowGame {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$AllowGame")) . as_global () }) . as_raw ()
    }
}
///interface [ClientReceiveMessageEvents.Chat](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.Chat.html)
pub enum ClientReceiveMessageEvents_Chat {}
unsafe impl ::java_spaghetti::ReferenceType for ClientReceiveMessageEvents_Chat {}
unsafe impl ::java_spaghetti::JniType for ClientReceiveMessageEvents_Chat {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$Chat")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientReceiveMessageEvents_Chat
{
}
impl ClientReceiveMessageEvents_Chat {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$Chat")) . as_global () }) . as_raw ()
    }
}
///interface [ClientReceiveMessageEvents.ChatCanceled](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.ChatCanceled.html)
pub enum ClientReceiveMessageEvents_ChatCanceled {}
unsafe impl ::java_spaghetti::ReferenceType for ClientReceiveMessageEvents_ChatCanceled {}
unsafe impl ::java_spaghetti::JniType for ClientReceiveMessageEvents_ChatCanceled {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$ChatCanceled",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientReceiveMessageEvents_ChatCanceled
{
}
impl ClientReceiveMessageEvents_ChatCanceled {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$ChatCanceled")) . as_global () }) . as_raw ()
    }
}
///interface [ClientReceiveMessageEvents.Game](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.Game.html)
pub enum ClientReceiveMessageEvents_Game {}
unsafe impl ::java_spaghetti::ReferenceType for ClientReceiveMessageEvents_Game {}
unsafe impl ::java_spaghetti::JniType for ClientReceiveMessageEvents_Game {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$Game")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientReceiveMessageEvents_Game
{
}
impl ClientReceiveMessageEvents_Game {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$Game")) . as_global () }) . as_raw ()
    }
}
///interface [ClientReceiveMessageEvents.GameCanceled](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.GameCanceled.html)
pub enum ClientReceiveMessageEvents_GameCanceled {}
unsafe impl ::java_spaghetti::ReferenceType for ClientReceiveMessageEvents_GameCanceled {}
unsafe impl ::java_spaghetti::JniType for ClientReceiveMessageEvents_GameCanceled {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$GameCanceled",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientReceiveMessageEvents_GameCanceled
{
}
impl ClientReceiveMessageEvents_GameCanceled {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$GameCanceled")) . as_global () }) . as_raw ()
    }
}
///interface [ClientReceiveMessageEvents.ModifyGame](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents.ModifyGame.html)
pub enum ClientReceiveMessageEvents_ModifyGame {}
unsafe impl ::java_spaghetti::ReferenceType for ClientReceiveMessageEvents_ModifyGame {}
unsafe impl ::java_spaghetti::JniType for ClientReceiveMessageEvents_ModifyGame {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$ModifyGame")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientReceiveMessageEvents_ModifyGame
{
}
impl ClientReceiveMessageEvents_ModifyGame {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientReceiveMessageEvents$ModifyGame")) . as_global () }) . as_raw ()
    }
}
///final class [ClientSendMessageEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.html)
pub enum ClientSendMessageEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientSendMessageEvents {}
unsafe impl ::java_spaghetti::JniType for ClientSendMessageEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientSendMessageEvents
{
}
impl ClientSendMessageEvents {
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
                        c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [ALLOW_CHAT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.html#ALLOW_CHAT)
    pub fn ALLOW_CHAT<'env>(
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
                        c"ALLOW_CHAT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_COMMAND](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.html#ALLOW_COMMAND)
    pub fn ALLOW_COMMAND<'env>(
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
                        c"ALLOW_COMMAND",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [MODIFY_CHAT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.html#MODIFY_CHAT)
    pub fn MODIFY_CHAT<'env>(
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
                        c"MODIFY_CHAT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [MODIFY_COMMAND](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.html#MODIFY_COMMAND)
    pub fn MODIFY_COMMAND<'env>(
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
                        c"MODIFY_COMMAND",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CHAT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.html#CHAT)
    pub fn CHAT<'env>(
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
                        c"CHAT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [COMMAND](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.html#COMMAND)
    pub fn COMMAND<'env>(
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
                        c"COMMAND",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CHAT_CANCELED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.html#CHAT_CANCELED)
    pub fn CHAT_CANCELED<'env>(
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
                        c"CHAT_CANCELED",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [COMMAND_CANCELED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.html#COMMAND_CANCELED)
    pub fn COMMAND_CANCELED<'env>(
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
                        c"COMMAND_CANCELED",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ClientSendMessageEvents.AllowChat](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.AllowChat.html)
pub enum ClientSendMessageEvents_AllowChat {}
unsafe impl ::java_spaghetti::ReferenceType for ClientSendMessageEvents_AllowChat {}
unsafe impl ::java_spaghetti::JniType for ClientSendMessageEvents_AllowChat {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$AllowChat")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientSendMessageEvents_AllowChat
{
}
impl ClientSendMessageEvents_AllowChat {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$AllowChat")) . as_global () }) . as_raw ()
    }
    ///[allowSendChatMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.AllowChat.html#allowSendChatMessage(java.lang.String))
    pub fn allowSendChatMessage<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        bool,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"allowSendChatMessage",
                        c"(Ljava/lang/String;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientSendMessageEvents.AllowCommand](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.AllowCommand.html)
pub enum ClientSendMessageEvents_AllowCommand {}
unsafe impl ::java_spaghetti::ReferenceType for ClientSendMessageEvents_AllowCommand {}
unsafe impl ::java_spaghetti::JniType for ClientSendMessageEvents_AllowCommand {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$AllowCommand")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientSendMessageEvents_AllowCommand
{
}
impl ClientSendMessageEvents_AllowCommand {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$AllowCommand")) . as_global () }) . as_raw ()
    }
    ///[allowSendCommandMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.AllowCommand.html#allowSendCommandMessage(java.lang.String))
    pub fn allowSendCommandMessage<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        bool,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"allowSendCommandMessage",
                        c"(Ljava/lang/String;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientSendMessageEvents.Chat](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.Chat.html)
pub enum ClientSendMessageEvents_Chat {}
unsafe impl ::java_spaghetti::ReferenceType for ClientSendMessageEvents_Chat {}
unsafe impl ::java_spaghetti::JniType for ClientSendMessageEvents_Chat {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$Chat")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientSendMessageEvents_Chat
{
}
impl ClientSendMessageEvents_Chat {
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
                        c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$Chat",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[onSendChatMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.Chat.html#onSendChatMessage(java.lang.String))
    pub fn onSendChatMessage<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"onSendChatMessage",
                        c"(Ljava/lang/String;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientSendMessageEvents.ChatCanceled](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.ChatCanceled.html)
pub enum ClientSendMessageEvents_ChatCanceled {}
unsafe impl ::java_spaghetti::ReferenceType for ClientSendMessageEvents_ChatCanceled {}
unsafe impl ::java_spaghetti::JniType for ClientSendMessageEvents_ChatCanceled {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$ChatCanceled")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientSendMessageEvents_ChatCanceled
{
}
impl ClientSendMessageEvents_ChatCanceled {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$ChatCanceled")) . as_global () }) . as_raw ()
    }
    ///[onSendChatMessageCanceled](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.ChatCanceled.html#onSendChatMessageCanceled(java.lang.String))
    pub fn onSendChatMessageCanceled<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"onSendChatMessageCanceled",
                        c"(Ljava/lang/String;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientSendMessageEvents.Command](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.Command.html)
pub enum ClientSendMessageEvents_Command {}
unsafe impl ::java_spaghetti::ReferenceType for ClientSendMessageEvents_Command {}
unsafe impl ::java_spaghetti::JniType for ClientSendMessageEvents_Command {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$Command")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientSendMessageEvents_Command
{
}
impl ClientSendMessageEvents_Command {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$Command")) . as_global () }) . as_raw ()
    }
    ///[onSendCommandMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.Command.html#onSendCommandMessage(java.lang.String))
    pub fn onSendCommandMessage<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"onSendCommandMessage",
                        c"(Ljava/lang/String;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientSendMessageEvents.CommandCanceled](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.CommandCanceled.html)
pub enum ClientSendMessageEvents_CommandCanceled {}
unsafe impl ::java_spaghetti::ReferenceType for ClientSendMessageEvents_CommandCanceled {}
unsafe impl ::java_spaghetti::JniType for ClientSendMessageEvents_CommandCanceled {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$CommandCanceled",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientSendMessageEvents_CommandCanceled
{
}
impl ClientSendMessageEvents_CommandCanceled {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$CommandCanceled")) . as_global () }) . as_raw ()
    }
    ///[onSendCommandMessageCanceled](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.CommandCanceled.html#onSendCommandMessageCanceled(java.lang.String))
    pub fn onSendCommandMessageCanceled<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"onSendCommandMessageCanceled",
                        c"(Ljava/lang/String;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientSendMessageEvents.ModifyChat](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.ModifyChat.html)
pub enum ClientSendMessageEvents_ModifyChat {}
unsafe impl ::java_spaghetti::ReferenceType for ClientSendMessageEvents_ModifyChat {}
unsafe impl ::java_spaghetti::JniType for ClientSendMessageEvents_ModifyChat {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$ModifyChat")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientSendMessageEvents_ModifyChat
{
}
impl ClientSendMessageEvents_ModifyChat {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$ModifyChat")) . as_global () }) . as_raw ()
    }
    ///[modifySendChatMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.ModifyChat.html#modifySendChatMessage(java.lang.String))
    pub fn modifySendChatMessage<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::java::lang::String,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"modifySendChatMessage",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ClientSendMessageEvents.ModifyCommand](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.ModifyCommand.html)
pub enum ClientSendMessageEvents_ModifyCommand {}
unsafe impl ::java_spaghetti::ReferenceType for ClientSendMessageEvents_ModifyCommand {}
unsafe impl ::java_spaghetti::JniType for ClientSendMessageEvents_ModifyCommand {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$ModifyCommand")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ClientSendMessageEvents_ModifyCommand
{
}
impl ClientSendMessageEvents_ModifyCommand {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents$ModifyCommand")) . as_global () }) . as_raw ()
    }
    ///[modifySendCommandMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/message/v1/ClientSendMessageEvents.ModifyCommand.html#modifySendCommandMessage(java.lang.String))
    pub fn modifySendCommandMessage<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::java::lang::String,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"modifySendCommandMessage",
                        c"(Ljava/lang/String;)Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
