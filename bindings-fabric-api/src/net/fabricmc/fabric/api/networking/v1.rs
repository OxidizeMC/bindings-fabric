///final class [EntityTrackingEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents.html)
pub enum EntityTrackingEvents {}
unsafe impl ::java_spaghetti::ReferenceType for EntityTrackingEvents {}
unsafe impl ::java_spaghetti::JniType for EntityTrackingEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for EntityTrackingEvents
{
}
impl EntityTrackingEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [START_TRACKING](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents.html#START_TRACKING)
    pub fn START_TRACKING<'env>(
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
                        c"START_TRACKING",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [STOP_TRACKING](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents.html#STOP_TRACKING)
    pub fn STOP_TRACKING<'env>(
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
                        c"STOP_TRACKING",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [EntityTrackingEvents.StartTracking](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents.StartTracking.html)
pub enum EntityTrackingEvents_StartTracking {}
unsafe impl ::java_spaghetti::ReferenceType for EntityTrackingEvents_StartTracking {}
unsafe impl ::java_spaghetti::JniType for EntityTrackingEvents_StartTracking {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents$StartTracking")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for EntityTrackingEvents_StartTracking
{
}
impl EntityTrackingEvents_StartTracking {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents$StartTracking",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [EntityTrackingEvents.StopTracking](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents.StopTracking.html)
pub enum EntityTrackingEvents_StopTracking {}
unsafe impl ::java_spaghetti::ReferenceType for EntityTrackingEvents_StopTracking {}
unsafe impl ::java_spaghetti::JniType for EntityTrackingEvents_StopTracking {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents$StopTracking")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for EntityTrackingEvents_StopTracking
{
}
impl EntityTrackingEvents_StopTracking {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/EntityTrackingEvents$StopTracking",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricServerConfigurationNetworkHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/FabricServerConfigurationNetworkHandler.html)
pub enum FabricServerConfigurationNetworkHandler {}
unsafe impl ::java_spaghetti::ReferenceType for FabricServerConfigurationNetworkHandler {}
unsafe impl ::java_spaghetti::JniType for FabricServerConfigurationNetworkHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/FabricServerConfigurationNetworkHandler")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricServerConfigurationNetworkHandler
{
}
impl FabricServerConfigurationNetworkHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/FabricServerConfigurationNetworkHandler")) . as_global () }) . as_raw ()
    }
}
///interface [LoginPacketSender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/LoginPacketSender.html)
pub enum LoginPacketSender {}
unsafe impl ::java_spaghetti::ReferenceType for LoginPacketSender {}
unsafe impl ::java_spaghetti::JniType for LoginPacketSender {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/LoginPacketSender")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<PacketSender> for LoginPacketSender {}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for LoginPacketSender
{
}
impl LoginPacketSender {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/networking/v1/LoginPacketSender"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [PacketByteBufs](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/PacketByteBufs.html)
pub enum PacketByteBufs {}
unsafe impl ::java_spaghetti::ReferenceType for PacketByteBufs {}
unsafe impl ::java_spaghetti::JniType for PacketByteBufs {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/PacketByteBufs")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for PacketByteBufs
{
}
impl PacketByteBufs {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/networking/v1/PacketByteBufs"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [PacketSender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/PacketSender.html)
pub enum PacketSender {}
unsafe impl ::java_spaghetti::ReferenceType for PacketSender {}
unsafe impl ::java_spaghetti::JniType for PacketSender {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/PacketSender")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for PacketSender
{
}
impl PacketSender {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/networking/v1/PacketSender"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [PayloadTypeRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry.html)
pub enum PayloadTypeRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for PayloadTypeRegistry {}
unsafe impl ::java_spaghetti::JniType for PayloadTypeRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for PayloadTypeRegistry
{
}
impl PayloadTypeRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[configurationC2S](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry.html#configurationC2S())
    pub fn configurationC2S<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, PayloadTypeRegistry>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"configurationC2S",
                        c"()Lnet/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[configurationS2C](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry.html#configurationS2C())
    pub fn configurationS2C<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, PayloadTypeRegistry>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"configurationS2C",
                        c"()Lnet/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[playC2S](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry.html#playC2S())
    pub fn playC2S<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, PayloadTypeRegistry>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"playC2S",
                        c"()Lnet/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[playS2C](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry.html#playS2C())
    pub fn playS2C<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, PayloadTypeRegistry>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"playS2C",
                        c"()Lnet/fabricmc/fabric/api/networking/v1/PayloadTypeRegistry;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [PlayerLookup](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/PlayerLookup.html)
pub enum PlayerLookup {}
unsafe impl ::java_spaghetti::ReferenceType for PlayerLookup {}
unsafe impl ::java_spaghetti::JniType for PlayerLookup {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/PlayerLookup")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for PlayerLookup
{
}
impl PlayerLookup {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/networking/v1/PlayerLookup"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [S2CConfigurationChannelEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents.html)
pub enum S2CConfigurationChannelEvents {}
unsafe impl ::java_spaghetti::ReferenceType for S2CConfigurationChannelEvents {}
unsafe impl ::java_spaghetti::JniType for S2CConfigurationChannelEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for S2CConfigurationChannelEvents
{
}
impl S2CConfigurationChannelEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [REGISTER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents.html#REGISTER)
    pub fn REGISTER<'env>(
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
                        c"REGISTER",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [UNREGISTER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents.html#UNREGISTER)
    pub fn UNREGISTER<'env>(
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
                        c"UNREGISTER",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [S2CConfigurationChannelEvents.Register](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents.Register.html)
pub enum S2CConfigurationChannelEvents_Register {}
unsafe impl ::java_spaghetti::ReferenceType for S2CConfigurationChannelEvents_Register {}
unsafe impl ::java_spaghetti::JniType for S2CConfigurationChannelEvents_Register {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents$Register")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for S2CConfigurationChannelEvents_Register
{
}
impl S2CConfigurationChannelEvents_Register {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents$Register")) . as_global () }) . as_raw ()
    }
}
///interface [S2CConfigurationChannelEvents.Unregister](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents.Unregister.html)
pub enum S2CConfigurationChannelEvents_Unregister {}
unsafe impl ::java_spaghetti::ReferenceType for S2CConfigurationChannelEvents_Unregister {}
unsafe impl ::java_spaghetti::JniType for S2CConfigurationChannelEvents_Unregister {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents$Unregister")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for S2CConfigurationChannelEvents_Unregister
{
}
impl S2CConfigurationChannelEvents_Unregister {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/S2CConfigurationChannelEvents$Unregister")) . as_global () }) . as_raw ()
    }
}
///final class [S2CPlayChannelEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents.html)
pub enum S2CPlayChannelEvents {}
unsafe impl ::java_spaghetti::ReferenceType for S2CPlayChannelEvents {}
unsafe impl ::java_spaghetti::JniType for S2CPlayChannelEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for S2CPlayChannelEvents
{
}
impl S2CPlayChannelEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [REGISTER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents.html#REGISTER)
    pub fn REGISTER<'env>(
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
                        c"REGISTER",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [UNREGISTER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents.html#UNREGISTER)
    pub fn UNREGISTER<'env>(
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
                        c"UNREGISTER",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [S2CPlayChannelEvents.Register](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents.Register.html)
pub enum S2CPlayChannelEvents_Register {}
unsafe impl ::java_spaghetti::ReferenceType for S2CPlayChannelEvents_Register {}
unsafe impl ::java_spaghetti::JniType for S2CPlayChannelEvents_Register {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents$Register")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for S2CPlayChannelEvents_Register
{
}
impl S2CPlayChannelEvents_Register {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents$Register",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [S2CPlayChannelEvents.Unregister](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents.Unregister.html)
pub enum S2CPlayChannelEvents_Unregister {}
unsafe impl ::java_spaghetti::ReferenceType for S2CPlayChannelEvents_Unregister {}
unsafe impl ::java_spaghetti::JniType for S2CPlayChannelEvents_Unregister {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents$Unregister")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for S2CPlayChannelEvents_Unregister
{
}
impl S2CPlayChannelEvents_Unregister {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/S2CPlayChannelEvents$Unregister",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ServerConfigurationConnectionEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents.html)
pub enum ServerConfigurationConnectionEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerConfigurationConnectionEvents {}
unsafe impl ::java_spaghetti::JniType for ServerConfigurationConnectionEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerConfigurationConnectionEvents
{
}
impl ServerConfigurationConnectionEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents")) . as_global () }) . as_raw ()
    }
    ///**get** public static final [BEFORE_CONFIGURE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents.html#BEFORE_CONFIGURE)
    pub fn BEFORE_CONFIGURE<'env>(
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
                        c"BEFORE_CONFIGURE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CONFIGURE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents.html#CONFIGURE)
    pub fn CONFIGURE<'env>(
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
                        c"CONFIGURE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [DISCONNECT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents.html#DISCONNECT)
    pub fn DISCONNECT<'env>(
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
                        c"DISCONNECT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerConfigurationConnectionEvents.Configure](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents.Configure.html)
pub enum ServerConfigurationConnectionEvents_Configure {}
unsafe impl ::java_spaghetti::ReferenceType for ServerConfigurationConnectionEvents_Configure {}
unsafe impl ::java_spaghetti::JniType for ServerConfigurationConnectionEvents_Configure {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents$Configure",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerConfigurationConnectionEvents_Configure
{
}
impl ServerConfigurationConnectionEvents_Configure {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents$Configure")) . as_global () }) . as_raw ()
    }
}
///interface [ServerConfigurationConnectionEvents.Disconnect](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents.Disconnect.html)
pub enum ServerConfigurationConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::ReferenceType for ServerConfigurationConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::JniType for ServerConfigurationConnectionEvents_Disconnect {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents$Disconnect",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerConfigurationConnectionEvents_Disconnect
{
}
impl ServerConfigurationConnectionEvents_Disconnect {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationConnectionEvents$Disconnect")) . as_global () }) . as_raw ()
    }
}
///final class [ServerConfigurationNetworking](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking.html)
pub enum ServerConfigurationNetworking {}
unsafe impl ::java_spaghetti::ReferenceType for ServerConfigurationNetworking {}
unsafe impl ::java_spaghetti::JniType for ServerConfigurationNetworking {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerConfigurationNetworking
{
}
impl ServerConfigurationNetworking {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerConfigurationNetworking.ConfigurationPacketHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking.ConfigurationPacketHandler.html)
pub enum ServerConfigurationNetworking_ConfigurationPacketHandler {}
unsafe impl ::java_spaghetti::ReferenceType
    for ServerConfigurationNetworking_ConfigurationPacketHandler
{
}
unsafe impl ::java_spaghetti::JniType for ServerConfigurationNetworking_ConfigurationPacketHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking$ConfigurationPacketHandler")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerConfigurationNetworking_ConfigurationPacketHandler
{
}
impl ServerConfigurationNetworking_ConfigurationPacketHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking$ConfigurationPacketHandler")) . as_global () }) . as_raw ()
    }
}
///interface [ServerConfigurationNetworking.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking.Context.html)
pub enum ServerConfigurationNetworking_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ServerConfigurationNetworking_Context {}
unsafe impl ::java_spaghetti::JniType for ServerConfigurationNetworking_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking$Context")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerConfigurationNetworking_Context
{
}
impl ServerConfigurationNetworking_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking$Context")) . as_global () }) . as_raw ()
    }
    ///[responseSender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerConfigurationNetworking.Context.html#responseSender())
    pub fn responseSender<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, PacketSender>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
///final class [ServerLoginConnectionEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents.html)
pub enum ServerLoginConnectionEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLoginConnectionEvents {}
unsafe impl ::java_spaghetti::JniType for ServerLoginConnectionEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerLoginConnectionEvents
{
}
impl ServerLoginConnectionEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [INIT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents.html#INIT)
    pub fn INIT<'env>(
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
                        c"INIT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [QUERY_START](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents.html#QUERY_START)
    pub fn QUERY_START<'env>(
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
                        c"QUERY_START",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [DISCONNECT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents.html#DISCONNECT)
    pub fn DISCONNECT<'env>(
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
                        c"DISCONNECT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerLoginConnectionEvents.Disconnect](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents.Disconnect.html)
pub enum ServerLoginConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLoginConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::JniType for ServerLoginConnectionEvents_Disconnect {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents$Disconnect")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerLoginConnectionEvents_Disconnect
{
}
impl ServerLoginConnectionEvents_Disconnect {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents$Disconnect")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLoginConnectionEvents.Init](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents.Init.html)
pub enum ServerLoginConnectionEvents_Init {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLoginConnectionEvents_Init {}
unsafe impl ::java_spaghetti::JniType for ServerLoginConnectionEvents_Init {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents$Init")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerLoginConnectionEvents_Init
{
}
impl ServerLoginConnectionEvents_Init {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents$Init",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerLoginConnectionEvents.QueryStart](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents.QueryStart.html)
pub enum ServerLoginConnectionEvents_QueryStart {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLoginConnectionEvents_QueryStart {}
unsafe impl ::java_spaghetti::JniType for ServerLoginConnectionEvents_QueryStart {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents$QueryStart")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerLoginConnectionEvents_QueryStart
{
}
impl ServerLoginConnectionEvents_QueryStart {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerLoginConnectionEvents$QueryStart")) . as_global () }) . as_raw ()
    }
}
///final class [ServerLoginNetworking](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking.html)
pub enum ServerLoginNetworking {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLoginNetworking {}
unsafe impl ::java_spaghetti::JniType for ServerLoginNetworking {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerLoginNetworking
{
}
impl ServerLoginNetworking {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerLoginNetworking.LoginQueryResponseHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking.LoginQueryResponseHandler.html)
pub enum ServerLoginNetworking_LoginQueryResponseHandler {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLoginNetworking_LoginQueryResponseHandler {}
unsafe impl ::java_spaghetti::JniType for ServerLoginNetworking_LoginQueryResponseHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking$LoginQueryResponseHandler")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerLoginNetworking_LoginQueryResponseHandler
{
}
impl ServerLoginNetworking_LoginQueryResponseHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking$LoginQueryResponseHandler")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLoginNetworking.LoginSynchronizer](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking.LoginSynchronizer.html)
pub enum ServerLoginNetworking_LoginSynchronizer {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLoginNetworking_LoginSynchronizer {}
unsafe impl ::java_spaghetti::JniType for ServerLoginNetworking_LoginSynchronizer {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking$LoginSynchronizer")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerLoginNetworking_LoginSynchronizer
{
}
impl ServerLoginNetworking_LoginSynchronizer {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerLoginNetworking$LoginSynchronizer")) . as_global () }) . as_raw ()
    }
}
///final class [ServerPlayConnectionEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents.html)
pub enum ServerPlayConnectionEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayConnectionEvents {}
unsafe impl ::java_spaghetti::JniType for ServerPlayConnectionEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerPlayConnectionEvents
{
}
impl ServerPlayConnectionEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [INIT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents.html#INIT)
    pub fn INIT<'env>(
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
                        c"INIT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [JOIN](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents.html#JOIN)
    pub fn JOIN<'env>(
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
                        c"JOIN",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [DISCONNECT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents.html#DISCONNECT)
    pub fn DISCONNECT<'env>(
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
                        c"DISCONNECT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerPlayConnectionEvents.Disconnect](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents.Disconnect.html)
pub enum ServerPlayConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayConnectionEvents_Disconnect {}
unsafe impl ::java_spaghetti::JniType for ServerPlayConnectionEvents_Disconnect {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents$Disconnect")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerPlayConnectionEvents_Disconnect
{
}
impl ServerPlayConnectionEvents_Disconnect {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents$Disconnect")) . as_global () }) . as_raw ()
    }
}
///interface [ServerPlayConnectionEvents.Init](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents.Init.html)
pub enum ServerPlayConnectionEvents_Init {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayConnectionEvents_Init {}
unsafe impl ::java_spaghetti::JniType for ServerPlayConnectionEvents_Init {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents$Init")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerPlayConnectionEvents_Init
{
}
impl ServerPlayConnectionEvents_Init {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents$Init",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerPlayConnectionEvents.Join](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents.Join.html)
pub enum ServerPlayConnectionEvents_Join {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayConnectionEvents_Join {}
unsafe impl ::java_spaghetti::JniType for ServerPlayConnectionEvents_Join {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents$Join")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerPlayConnectionEvents_Join
{
}
impl ServerPlayConnectionEvents_Join {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/ServerPlayConnectionEvents$Join",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ServerPlayNetworking](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking.html)
pub enum ServerPlayNetworking {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayNetworking {}
unsafe impl ::java_spaghetti::JniType for ServerPlayNetworking {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerPlayNetworking
{
}
impl ServerPlayNetworking {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerPlayNetworking.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking.Context.html)
pub enum ServerPlayNetworking_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayNetworking_Context {}
unsafe impl ::java_spaghetti::JniType for ServerPlayNetworking_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking$Context")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerPlayNetworking_Context
{
}
impl ServerPlayNetworking_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking$Context",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[responseSender](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking.Context.html#responseSender())
    pub fn responseSender<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, PacketSender>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
///interface [ServerPlayNetworking.PlayPayloadHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking.PlayPayloadHandler.html)
pub enum ServerPlayNetworking_PlayPayloadHandler {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayNetworking_PlayPayloadHandler {}
unsafe impl ::java_spaghetti::JniType for ServerPlayNetworking_PlayPayloadHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking$PlayPayloadHandler")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ServerPlayNetworking_PlayPayloadHandler
{
}
impl ServerPlayNetworking_PlayPayloadHandler {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/networking/v1/ServerPlayNetworking$PlayPayloadHandler")) . as_global () }) . as_raw ()
    }
}
