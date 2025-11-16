///final class [ServerMessageDecoratorEvent](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageDecoratorEvent.html)
pub enum ServerMessageDecoratorEvent {}
unsafe impl ::java_spaghetti::ReferenceType for ServerMessageDecoratorEvent {}
unsafe impl ::java_spaghetti::JniType for ServerMessageDecoratorEvent {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/message/v1/ServerMessageDecoratorEvent")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerMessageDecoratorEvent
{
}
impl ServerMessageDecoratorEvent {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/message/v1/ServerMessageDecoratorEvent",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [EVENT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageDecoratorEvent.html#EVENT)
    pub fn EVENT<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"EVENT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///final class [ServerMessageEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.html)
pub enum ServerMessageEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerMessageEvents {}
unsafe impl ::java_spaghetti::JniType for ServerMessageEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerMessageEvents
{
}
impl ServerMessageEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [ALLOW_CHAT_MESSAGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.html#ALLOW_CHAT_MESSAGE)
    pub fn ALLOW_CHAT_MESSAGE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"ALLOW_CHAT_MESSAGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_GAME_MESSAGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.html#ALLOW_GAME_MESSAGE)
    pub fn ALLOW_GAME_MESSAGE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"ALLOW_GAME_MESSAGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_COMMAND_MESSAGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.html#ALLOW_COMMAND_MESSAGE)
    pub fn ALLOW_COMMAND_MESSAGE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"ALLOW_COMMAND_MESSAGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CHAT_MESSAGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.html#CHAT_MESSAGE)
    pub fn CHAT_MESSAGE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"CHAT_MESSAGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [GAME_MESSAGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.html#GAME_MESSAGE)
    pub fn GAME_MESSAGE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"GAME_MESSAGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [COMMAND_MESSAGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.html#COMMAND_MESSAGE)
    pub fn COMMAND_MESSAGE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"COMMAND_MESSAGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerMessageEvents.AllowChatMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.AllowChatMessage.html)
pub enum ServerMessageEvents_AllowChatMessage {}
unsafe impl ::java_spaghetti::ReferenceType for ServerMessageEvents_AllowChatMessage {}
unsafe impl ::java_spaghetti::JniType for ServerMessageEvents_AllowChatMessage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$AllowChatMessage")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerMessageEvents_AllowChatMessage
{
}
impl ServerMessageEvents_AllowChatMessage {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$AllowChatMessage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerMessageEvents.AllowCommandMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.AllowCommandMessage.html)
pub enum ServerMessageEvents_AllowCommandMessage {}
unsafe impl ::java_spaghetti::ReferenceType for ServerMessageEvents_AllowCommandMessage {}
unsafe impl ::java_spaghetti::JniType for ServerMessageEvents_AllowCommandMessage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$AllowCommandMessage")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerMessageEvents_AllowCommandMessage
{
}
impl ServerMessageEvents_AllowCommandMessage {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$AllowCommandMessage")) . as_global () }) . as_raw ()
    }
}
///interface [ServerMessageEvents.AllowGameMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.AllowGameMessage.html)
pub enum ServerMessageEvents_AllowGameMessage {}
unsafe impl ::java_spaghetti::ReferenceType for ServerMessageEvents_AllowGameMessage {}
unsafe impl ::java_spaghetti::JniType for ServerMessageEvents_AllowGameMessage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$AllowGameMessage")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerMessageEvents_AllowGameMessage
{
}
impl ServerMessageEvents_AllowGameMessage {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$AllowGameMessage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerMessageEvents.ChatMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.ChatMessage.html)
pub enum ServerMessageEvents_ChatMessage {}
unsafe impl ::java_spaghetti::ReferenceType for ServerMessageEvents_ChatMessage {}
unsafe impl ::java_spaghetti::JniType for ServerMessageEvents_ChatMessage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$ChatMessage")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerMessageEvents_ChatMessage
{
}
impl ServerMessageEvents_ChatMessage {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$ChatMessage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerMessageEvents.CommandMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.CommandMessage.html)
pub enum ServerMessageEvents_CommandMessage {}
unsafe impl ::java_spaghetti::ReferenceType for ServerMessageEvents_CommandMessage {}
unsafe impl ::java_spaghetti::JniType for ServerMessageEvents_CommandMessage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$CommandMessage")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerMessageEvents_CommandMessage
{
}
impl ServerMessageEvents_CommandMessage {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$CommandMessage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerMessageEvents.GameMessage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/message/v1/ServerMessageEvents.GameMessage.html)
pub enum ServerMessageEvents_GameMessage {}
unsafe impl ::java_spaghetti::ReferenceType for ServerMessageEvents_GameMessage {}
unsafe impl ::java_spaghetti::JniType for ServerMessageEvents_GameMessage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$GameMessage")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerMessageEvents_GameMessage
{
}
impl ServerMessageEvents_GameMessage {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/message/v1/ServerMessageEvents$GameMessage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
