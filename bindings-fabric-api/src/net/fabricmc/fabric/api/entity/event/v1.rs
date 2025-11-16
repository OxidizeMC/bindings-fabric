///final class [EntityElytraEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents.html)
pub enum EntityElytraEvents {}
unsafe impl ::java_spaghetti::ReferenceType for EntityElytraEvents {}
unsafe impl ::java_spaghetti::JniType for EntityElytraEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntityElytraEvents
{
}
impl EntityElytraEvents {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [ALLOW](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents.html#ALLOW)
    pub fn ALLOW<'env>(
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
                        c"ALLOW",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CUSTOM](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents.html#CUSTOM)
    pub fn CUSTOM<'env>(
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
                        c"CUSTOM",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [EntityElytraEvents.Allow](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents.Allow.html)
pub enum EntityElytraEvents_Allow {}
unsafe impl ::java_spaghetti::ReferenceType for EntityElytraEvents_Allow {}
unsafe impl ::java_spaghetti::JniType for EntityElytraEvents_Allow {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents$Allow")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntityElytraEvents_Allow
{
}
impl EntityElytraEvents_Allow {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents$Allow",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [EntityElytraEvents.Custom](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents.Custom.html)
pub enum EntityElytraEvents_Custom {}
unsafe impl ::java_spaghetti::ReferenceType for EntityElytraEvents_Custom {}
unsafe impl ::java_spaghetti::JniType for EntityElytraEvents_Custom {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents$Custom")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntityElytraEvents_Custom
{
}
impl EntityElytraEvents_Custom {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/EntityElytraEvents$Custom",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [EntitySleepEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html)
pub enum EntitySleepEvents {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents
{
}
impl EntitySleepEvents {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [ALLOW_SLEEPING](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#ALLOW_SLEEPING)
    pub fn ALLOW_SLEEPING<'env>(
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
                        c"ALLOW_SLEEPING",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [START_SLEEPING](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#START_SLEEPING)
    pub fn START_SLEEPING<'env>(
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
                        c"START_SLEEPING",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [STOP_SLEEPING](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#STOP_SLEEPING)
    pub fn STOP_SLEEPING<'env>(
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
                        c"STOP_SLEEPING",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_BED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#ALLOW_BED)
    pub fn ALLOW_BED<'env>(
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
                        c"ALLOW_BED",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_SLEEP_TIME](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#ALLOW_SLEEP_TIME)
    pub fn ALLOW_SLEEP_TIME<'env>(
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
                        c"ALLOW_SLEEP_TIME",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_NEARBY_MONSTERS](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#ALLOW_NEARBY_MONSTERS)
    pub fn ALLOW_NEARBY_MONSTERS<'env>(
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
                        c"ALLOW_NEARBY_MONSTERS",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_RESETTING_TIME](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#ALLOW_RESETTING_TIME)
    pub fn ALLOW_RESETTING_TIME<'env>(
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
                        c"ALLOW_RESETTING_TIME",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [MODIFY_SLEEPING_DIRECTION](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#MODIFY_SLEEPING_DIRECTION)
    pub fn MODIFY_SLEEPING_DIRECTION<'env>(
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
                        c"MODIFY_SLEEPING_DIRECTION",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_SETTING_SPAWN](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#ALLOW_SETTING_SPAWN)
    pub fn ALLOW_SETTING_SPAWN<'env>(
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
                        c"ALLOW_SETTING_SPAWN",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [SET_BED_OCCUPATION_STATE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#SET_BED_OCCUPATION_STATE)
    pub fn SET_BED_OCCUPATION_STATE<'env>(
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
                        c"SET_BED_OCCUPATION_STATE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [MODIFY_WAKE_UP_POSITION](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.html#MODIFY_WAKE_UP_POSITION)
    pub fn MODIFY_WAKE_UP_POSITION<'env>(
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
                        c"MODIFY_WAKE_UP_POSITION",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [EntitySleepEvents.AllowBed](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.AllowBed.html)
pub enum EntitySleepEvents_AllowBed {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_AllowBed {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_AllowBed {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowBed")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_AllowBed
{
}
impl EntitySleepEvents_AllowBed {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowBed",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [EntitySleepEvents.AllowNearbyMonsters](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.AllowNearbyMonsters.html)
pub enum EntitySleepEvents_AllowNearbyMonsters {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_AllowNearbyMonsters {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_AllowNearbyMonsters {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowNearbyMonsters")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_AllowNearbyMonsters
{
}
impl EntitySleepEvents_AllowNearbyMonsters {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowNearbyMonsters")) . as_global () }) . as_raw ()
    }
}
///interface [EntitySleepEvents.AllowResettingTime](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.AllowResettingTime.html)
pub enum EntitySleepEvents_AllowResettingTime {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_AllowResettingTime {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_AllowResettingTime {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowResettingTime")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_AllowResettingTime
{
}
impl EntitySleepEvents_AllowResettingTime {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowResettingTime")) . as_global () }) . as_raw ()
    }
}
///interface [EntitySleepEvents.AllowSettingSpawn](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.AllowSettingSpawn.html)
pub enum EntitySleepEvents_AllowSettingSpawn {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_AllowSettingSpawn {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_AllowSettingSpawn {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowSettingSpawn")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_AllowSettingSpawn
{
}
impl EntitySleepEvents_AllowSettingSpawn {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowSettingSpawn")) . as_global () }) . as_raw ()
    }
}
///interface [EntitySleepEvents.AllowSleepTime](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.AllowSleepTime.html)
pub enum EntitySleepEvents_AllowSleepTime {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_AllowSleepTime {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_AllowSleepTime {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowSleepTime")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_AllowSleepTime
{
}
impl EntitySleepEvents_AllowSleepTime {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowSleepTime",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [EntitySleepEvents.AllowSleeping](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.AllowSleeping.html)
pub enum EntitySleepEvents_AllowSleeping {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_AllowSleeping {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_AllowSleeping {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowSleeping")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_AllowSleeping
{
}
impl EntitySleepEvents_AllowSleeping {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$AllowSleeping",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [EntitySleepEvents.ModifySleepingDirection](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.ModifySleepingDirection.html)
pub enum EntitySleepEvents_ModifySleepingDirection {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_ModifySleepingDirection {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_ModifySleepingDirection {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$ModifySleepingDirection",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_ModifySleepingDirection
{
}
impl EntitySleepEvents_ModifySleepingDirection {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$ModifySleepingDirection")) . as_global () }) . as_raw ()
    }
}
///interface [EntitySleepEvents.ModifyWakeUpPosition](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.ModifyWakeUpPosition.html)
pub enum EntitySleepEvents_ModifyWakeUpPosition {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_ModifyWakeUpPosition {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_ModifyWakeUpPosition {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$ModifyWakeUpPosition")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_ModifyWakeUpPosition
{
}
impl EntitySleepEvents_ModifyWakeUpPosition {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$ModifyWakeUpPosition")) . as_global () }) . as_raw ()
    }
}
///interface [EntitySleepEvents.SetBedOccupationState](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.SetBedOccupationState.html)
pub enum EntitySleepEvents_SetBedOccupationState {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_SetBedOccupationState {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_SetBedOccupationState {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$SetBedOccupationState")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_SetBedOccupationState
{
}
impl EntitySleepEvents_SetBedOccupationState {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$SetBedOccupationState")) . as_global () }) . as_raw ()
    }
}
///interface [EntitySleepEvents.StartSleeping](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.StartSleeping.html)
pub enum EntitySleepEvents_StartSleeping {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_StartSleeping {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_StartSleeping {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$StartSleeping")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_StartSleeping
{
}
impl EntitySleepEvents_StartSleeping {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$StartSleeping",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [EntitySleepEvents.StopSleeping](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents.StopSleeping.html)
pub enum EntitySleepEvents_StopSleeping {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySleepEvents_StopSleeping {}
unsafe impl ::java_spaghetti::JniType for EntitySleepEvents_StopSleeping {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$StopSleeping")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for EntitySleepEvents_StopSleeping
{
}
impl EntitySleepEvents_StopSleeping {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/EntitySleepEvents$StopSleeping",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ServerEntityCombatEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerEntityCombatEvents.html)
pub enum ServerEntityCombatEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerEntityCombatEvents {}
unsafe impl ::java_spaghetti::JniType for ServerEntityCombatEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityCombatEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerEntityCombatEvents
{
}
impl ServerEntityCombatEvents {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityCombatEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [AFTER_KILLED_OTHER_ENTITY](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerEntityCombatEvents.html#AFTER_KILLED_OTHER_ENTITY)
    pub fn AFTER_KILLED_OTHER_ENTITY<'env>(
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
                        c"AFTER_KILLED_OTHER_ENTITY",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerEntityCombatEvents.AfterKilledOtherEntity](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerEntityCombatEvents.AfterKilledOtherEntity.html)
pub enum ServerEntityCombatEvents_AfterKilledOtherEntity {}
unsafe impl ::java_spaghetti::ReferenceType for ServerEntityCombatEvents_AfterKilledOtherEntity {}
unsafe impl ::java_spaghetti::JniType for ServerEntityCombatEvents_AfterKilledOtherEntity {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityCombatEvents$AfterKilledOtherEntity")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerEntityCombatEvents_AfterKilledOtherEntity
{
}
impl ServerEntityCombatEvents_AfterKilledOtherEntity {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityCombatEvents$AfterKilledOtherEntity")) . as_global () }) . as_raw ()
    }
}
///final class [ServerEntityWorldChangeEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents.html)
pub enum ServerEntityWorldChangeEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerEntityWorldChangeEvents {}
unsafe impl ::java_spaghetti::JniType for ServerEntityWorldChangeEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerEntityWorldChangeEvents
{
}
impl ServerEntityWorldChangeEvents {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [AFTER_ENTITY_CHANGE_WORLD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents.html#AFTER_ENTITY_CHANGE_WORLD)
    pub fn AFTER_ENTITY_CHANGE_WORLD<'env>(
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
                        c"AFTER_ENTITY_CHANGE_WORLD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [AFTER_PLAYER_CHANGE_WORLD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents.html#AFTER_PLAYER_CHANGE_WORLD)
    pub fn AFTER_PLAYER_CHANGE_WORLD<'env>(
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
                        c"AFTER_PLAYER_CHANGE_WORLD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerEntityWorldChangeEvents.AfterEntityChange](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents.AfterEntityChange.html)
pub enum ServerEntityWorldChangeEvents_AfterEntityChange {}
unsafe impl ::java_spaghetti::ReferenceType for ServerEntityWorldChangeEvents_AfterEntityChange {}
unsafe impl ::java_spaghetti::JniType for ServerEntityWorldChangeEvents_AfterEntityChange {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents$AfterEntityChange")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerEntityWorldChangeEvents_AfterEntityChange
{
}
impl ServerEntityWorldChangeEvents_AfterEntityChange {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents$AfterEntityChange")) . as_global () }) . as_raw ()
    }
}
///interface [ServerEntityWorldChangeEvents.AfterPlayerChange](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents.AfterPlayerChange.html)
pub enum ServerEntityWorldChangeEvents_AfterPlayerChange {}
unsafe impl ::java_spaghetti::ReferenceType for ServerEntityWorldChangeEvents_AfterPlayerChange {}
unsafe impl ::java_spaghetti::JniType for ServerEntityWorldChangeEvents_AfterPlayerChange {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents$AfterPlayerChange")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerEntityWorldChangeEvents_AfterPlayerChange
{
}
impl ServerEntityWorldChangeEvents_AfterPlayerChange {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/ServerEntityWorldChangeEvents$AfterPlayerChange")) . as_global () }) . as_raw ()
    }
}
///final class [ServerLivingEntityEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.html)
pub enum ServerLivingEntityEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLivingEntityEvents {}
unsafe impl ::java_spaghetti::JniType for ServerLivingEntityEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLivingEntityEvents
{
}
impl ServerLivingEntityEvents {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [ALLOW_DAMAGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.html#ALLOW_DAMAGE)
    pub fn ALLOW_DAMAGE<'env>(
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
                        c"ALLOW_DAMAGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [AFTER_DAMAGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.html#AFTER_DAMAGE)
    pub fn AFTER_DAMAGE<'env>(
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
                        c"AFTER_DAMAGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_DEATH](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.html#ALLOW_DEATH)
    pub fn ALLOW_DEATH<'env>(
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
                        c"ALLOW_DEATH",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [AFTER_DEATH](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.html#AFTER_DEATH)
    pub fn AFTER_DEATH<'env>(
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
                        c"AFTER_DEATH",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [MOB_CONVERSION](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.html#MOB_CONVERSION)
    pub fn MOB_CONVERSION<'env>(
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
                        c"MOB_CONVERSION",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerLivingEntityEvents.AfterDamage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.AfterDamage.html)
pub enum ServerLivingEntityEvents_AfterDamage {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLivingEntityEvents_AfterDamage {}
unsafe impl ::java_spaghetti::JniType for ServerLivingEntityEvents_AfterDamage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$AfterDamage")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLivingEntityEvents_AfterDamage
{
}
impl ServerLivingEntityEvents_AfterDamage {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$AfterDamage")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLivingEntityEvents.AfterDeath](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.AfterDeath.html)
pub enum ServerLivingEntityEvents_AfterDeath {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLivingEntityEvents_AfterDeath {}
unsafe impl ::java_spaghetti::JniType for ServerLivingEntityEvents_AfterDeath {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$AfterDeath")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLivingEntityEvents_AfterDeath
{
}
impl ServerLivingEntityEvents_AfterDeath {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$AfterDeath")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLivingEntityEvents.AllowDamage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.AllowDamage.html)
pub enum ServerLivingEntityEvents_AllowDamage {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLivingEntityEvents_AllowDamage {}
unsafe impl ::java_spaghetti::JniType for ServerLivingEntityEvents_AllowDamage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$AllowDamage")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLivingEntityEvents_AllowDamage
{
}
impl ServerLivingEntityEvents_AllowDamage {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$AllowDamage")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLivingEntityEvents.AllowDeath](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.AllowDeath.html)
pub enum ServerLivingEntityEvents_AllowDeath {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLivingEntityEvents_AllowDeath {}
unsafe impl ::java_spaghetti::JniType for ServerLivingEntityEvents_AllowDeath {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$AllowDeath")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLivingEntityEvents_AllowDeath
{
}
impl ServerLivingEntityEvents_AllowDeath {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$AllowDeath")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLivingEntityEvents.MobConversion](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents.MobConversion.html)
pub enum ServerLivingEntityEvents_MobConversion {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLivingEntityEvents_MobConversion {}
unsafe impl ::java_spaghetti::JniType for ServerLivingEntityEvents_MobConversion {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$MobConversion")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLivingEntityEvents_MobConversion
{
}
impl ServerLivingEntityEvents_MobConversion {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/entity/event/v1/ServerLivingEntityEvents$MobConversion")) . as_global () }) . as_raw ()
    }
}
///final class [ServerPlayerEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.html)
pub enum ServerPlayerEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayerEvents {}
unsafe impl ::java_spaghetti::JniType for ServerPlayerEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerPlayerEvents
{
}
impl ServerPlayerEvents {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [COPY_FROM](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.html#COPY_FROM)
    pub fn COPY_FROM<'env>(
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
                        c"COPY_FROM",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [AFTER_RESPAWN](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.html#AFTER_RESPAWN)
    pub fn AFTER_RESPAWN<'env>(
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
                        c"AFTER_RESPAWN",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [JOIN](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.html#JOIN)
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
    ///**get** public static final [LEAVE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.html#LEAVE)
    pub fn LEAVE<'env>(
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
                        c"LEAVE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALLOW_DEATH](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.html#ALLOW_DEATH)
    #[deprecated]
    pub fn ALLOW_DEATH<'env>(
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
                        c"ALLOW_DEATH",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerPlayerEvents.AfterRespawn](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.AfterRespawn.html)
pub enum ServerPlayerEvents_AfterRespawn {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayerEvents_AfterRespawn {}
unsafe impl ::java_spaghetti::JniType for ServerPlayerEvents_AfterRespawn {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$AfterRespawn")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerPlayerEvents_AfterRespawn
{
}
impl ServerPlayerEvents_AfterRespawn {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$AfterRespawn",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerPlayerEvents.AllowDeath](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.AllowDeath.html)
#[deprecated]
pub enum ServerPlayerEvents_AllowDeath {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayerEvents_AllowDeath {}
unsafe impl ::java_spaghetti::JniType for ServerPlayerEvents_AllowDeath {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$AllowDeath")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerPlayerEvents_AllowDeath
{
}
impl ServerPlayerEvents_AllowDeath {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$AllowDeath",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerPlayerEvents.CopyFrom](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.CopyFrom.html)
pub enum ServerPlayerEvents_CopyFrom {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayerEvents_CopyFrom {}
unsafe impl ::java_spaghetti::JniType for ServerPlayerEvents_CopyFrom {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$CopyFrom")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerPlayerEvents_CopyFrom
{
}
impl ServerPlayerEvents_CopyFrom {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$CopyFrom",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerPlayerEvents.Join](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.Join.html)
pub enum ServerPlayerEvents_Join {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayerEvents_Join {}
unsafe impl ::java_spaghetti::JniType for ServerPlayerEvents_Join {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$Join")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerPlayerEvents_Join
{
}
impl ServerPlayerEvents_Join {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$Join",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerPlayerEvents.Leave](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents.Leave.html)
pub enum ServerPlayerEvents_Leave {}
unsafe impl ::java_spaghetti::ReferenceType for ServerPlayerEvents_Leave {}
unsafe impl ::java_spaghetti::JniType for ServerPlayerEvents_Leave {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$Leave")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerPlayerEvents_Leave
{
}
impl ServerPlayerEvents_Leave {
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
                        c"net/fabricmc/fabric/api/entity/event/v1/ServerPlayerEvents$Leave",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
