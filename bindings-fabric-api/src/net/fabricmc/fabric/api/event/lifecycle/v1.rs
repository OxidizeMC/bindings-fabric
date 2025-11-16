///final class [CommonLifecycleEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/CommonLifecycleEvents.html)
pub enum CommonLifecycleEvents {}
unsafe impl ::java_spaghetti::ReferenceType for CommonLifecycleEvents {}
unsafe impl ::java_spaghetti::JniType for CommonLifecycleEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/CommonLifecycleEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for CommonLifecycleEvents
{
}
impl CommonLifecycleEvents {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/CommonLifecycleEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [TAGS_LOADED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/CommonLifecycleEvents.html#TAGS_LOADED)
    pub fn TAGS_LOADED<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"TAGS_LOADED",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [CommonLifecycleEvents.TagsLoaded](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/CommonLifecycleEvents.TagsLoaded.html)
pub enum CommonLifecycleEvents_TagsLoaded {}
unsafe impl ::java_spaghetti::ReferenceType for CommonLifecycleEvents_TagsLoaded {}
unsafe impl ::java_spaghetti::JniType for CommonLifecycleEvents_TagsLoaded {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/CommonLifecycleEvents$TagsLoaded")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for CommonLifecycleEvents_TagsLoaded
{
}
impl CommonLifecycleEvents_TagsLoaded {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/CommonLifecycleEvents$TagsLoaded")) . as_global () }) . as_raw ()
    }
}
///final class [ServerBlockEntityEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents.html)
pub enum ServerBlockEntityEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerBlockEntityEvents {}
unsafe impl ::java_spaghetti::JniType for ServerBlockEntityEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerBlockEntityEvents
{
}
impl ServerBlockEntityEvents {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [BLOCK_ENTITY_LOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents.html#BLOCK_ENTITY_LOAD)
    pub fn BLOCK_ENTITY_LOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"BLOCK_ENTITY_LOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [BLOCK_ENTITY_UNLOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents.html#BLOCK_ENTITY_UNLOAD)
    pub fn BLOCK_ENTITY_UNLOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"BLOCK_ENTITY_UNLOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerBlockEntityEvents.Load](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents.Load.html)
pub enum ServerBlockEntityEvents_Load {}
unsafe impl ::java_spaghetti::ReferenceType for ServerBlockEntityEvents_Load {}
unsafe impl ::java_spaghetti::JniType for ServerBlockEntityEvents_Load {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents$Load")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerBlockEntityEvents_Load
{
}
impl ServerBlockEntityEvents_Load {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents$Load",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerBlockEntityEvents.Unload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents.Unload.html)
pub enum ServerBlockEntityEvents_Unload {}
unsafe impl ::java_spaghetti::ReferenceType for ServerBlockEntityEvents_Unload {}
unsafe impl ::java_spaghetti::JniType for ServerBlockEntityEvents_Unload {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents$Unload")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerBlockEntityEvents_Unload
{
}
impl ServerBlockEntityEvents_Unload {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerBlockEntityEvents$Unload")) . as_global () }) . as_raw ()
    }
}
///final class [ServerChunkEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents.html)
pub enum ServerChunkEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerChunkEvents {}
unsafe impl ::java_spaghetti::JniType for ServerChunkEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerChunkEvents
{
}
impl ServerChunkEvents {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [CHUNK_LOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents.html#CHUNK_LOAD)
    pub fn CHUNK_LOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"CHUNK_LOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CHUNK_GENERATE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents.html#CHUNK_GENERATE)
    pub fn CHUNK_GENERATE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"CHUNK_GENERATE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CHUNK_UNLOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents.html#CHUNK_UNLOAD)
    pub fn CHUNK_UNLOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"CHUNK_UNLOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CHUNK_LEVEL_TYPE_CHANGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents.html#CHUNK_LEVEL_TYPE_CHANGE)
    pub fn CHUNK_LEVEL_TYPE_CHANGE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"CHUNK_LEVEL_TYPE_CHANGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerChunkEvents.Generate](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents.Generate.html)
pub enum ServerChunkEvents_Generate {}
unsafe impl ::java_spaghetti::ReferenceType for ServerChunkEvents_Generate {}
unsafe impl ::java_spaghetti::JniType for ServerChunkEvents_Generate {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents$Generate")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerChunkEvents_Generate
{
}
impl ServerChunkEvents_Generate {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents$Generate",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerChunkEvents.LevelTypeChange](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents.LevelTypeChange.html)
pub enum ServerChunkEvents_LevelTypeChange {}
unsafe impl ::java_spaghetti::ReferenceType for ServerChunkEvents_LevelTypeChange {}
unsafe impl ::java_spaghetti::JniType for ServerChunkEvents_LevelTypeChange {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents$LevelTypeChange")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerChunkEvents_LevelTypeChange
{
}
impl ServerChunkEvents_LevelTypeChange {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents$LevelTypeChange")) . as_global () }) . as_raw ()
    }
}
///interface [ServerChunkEvents.Load](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents.Load.html)
pub enum ServerChunkEvents_Load {}
unsafe impl ::java_spaghetti::ReferenceType for ServerChunkEvents_Load {}
unsafe impl ::java_spaghetti::JniType for ServerChunkEvents_Load {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents$Load")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerChunkEvents_Load
{
}
impl ServerChunkEvents_Load {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents$Load",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerChunkEvents.Unload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents.Unload.html)
pub enum ServerChunkEvents_Unload {}
unsafe impl ::java_spaghetti::ReferenceType for ServerChunkEvents_Unload {}
unsafe impl ::java_spaghetti::JniType for ServerChunkEvents_Unload {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents$Unload")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerChunkEvents_Unload
{
}
impl ServerChunkEvents_Unload {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerChunkEvents$Unload",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ServerEntityEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents.html)
pub enum ServerEntityEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerEntityEvents {}
unsafe impl ::java_spaghetti::JniType for ServerEntityEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerEntityEvents
{
}
impl ServerEntityEvents {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [ENTITY_LOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents.html#ENTITY_LOAD)
    pub fn ENTITY_LOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"ENTITY_LOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ENTITY_UNLOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents.html#ENTITY_UNLOAD)
    pub fn ENTITY_UNLOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"ENTITY_UNLOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [EQUIPMENT_CHANGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents.html#EQUIPMENT_CHANGE)
    pub fn EQUIPMENT_CHANGE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"EQUIPMENT_CHANGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerEntityEvents.EquipmentChange](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents.EquipmentChange.html)
pub enum ServerEntityEvents_EquipmentChange {}
unsafe impl ::java_spaghetti::ReferenceType for ServerEntityEvents_EquipmentChange {}
unsafe impl ::java_spaghetti::JniType for ServerEntityEvents_EquipmentChange {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents$EquipmentChange")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerEntityEvents_EquipmentChange
{
}
impl ServerEntityEvents_EquipmentChange {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents$EquipmentChange")) . as_global () }) . as_raw ()
    }
}
///interface [ServerEntityEvents.Load](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents.Load.html)
pub enum ServerEntityEvents_Load {}
unsafe impl ::java_spaghetti::ReferenceType for ServerEntityEvents_Load {}
unsafe impl ::java_spaghetti::JniType for ServerEntityEvents_Load {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents$Load")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerEntityEvents_Load
{
}
impl ServerEntityEvents_Load {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents$Load",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerEntityEvents.Unload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents.Unload.html)
pub enum ServerEntityEvents_Unload {}
unsafe impl ::java_spaghetti::ReferenceType for ServerEntityEvents_Unload {}
unsafe impl ::java_spaghetti::JniType for ServerEntityEvents_Unload {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents$Unload")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerEntityEvents_Unload
{
}
impl ServerEntityEvents_Unload {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerEntityEvents$Unload",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ServerLifecycleEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html)
pub enum ServerLifecycleEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents
{
}
impl ServerLifecycleEvents {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [SERVER_STARTING](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html#SERVER_STARTING)
    pub fn SERVER_STARTING<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"SERVER_STARTING",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [SERVER_STARTED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html#SERVER_STARTED)
    pub fn SERVER_STARTED<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"SERVER_STARTED",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [SERVER_STOPPING](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html#SERVER_STOPPING)
    pub fn SERVER_STOPPING<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"SERVER_STOPPING",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [SERVER_STOPPED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html#SERVER_STOPPED)
    pub fn SERVER_STOPPED<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"SERVER_STOPPED",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [SYNC_DATA_PACK_CONTENTS](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html#SYNC_DATA_PACK_CONTENTS)
    pub fn SYNC_DATA_PACK_CONTENTS<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"SYNC_DATA_PACK_CONTENTS",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [START_DATA_PACK_RELOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html#START_DATA_PACK_RELOAD)
    pub fn START_DATA_PACK_RELOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"START_DATA_PACK_RELOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [END_DATA_PACK_RELOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html#END_DATA_PACK_RELOAD)
    pub fn END_DATA_PACK_RELOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"END_DATA_PACK_RELOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [BEFORE_SAVE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html#BEFORE_SAVE)
    pub fn BEFORE_SAVE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"BEFORE_SAVE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [AFTER_SAVE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.html#AFTER_SAVE)
    pub fn AFTER_SAVE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"AFTER_SAVE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerLifecycleEvents.AfterSave](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.AfterSave.html)
pub enum ServerLifecycleEvents_AfterSave {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents_AfterSave {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents_AfterSave {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$AfterSave")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents_AfterSave
{
}
impl ServerLifecycleEvents_AfterSave {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$AfterSave")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLifecycleEvents.BeforeSave](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.BeforeSave.html)
pub enum ServerLifecycleEvents_BeforeSave {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents_BeforeSave {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents_BeforeSave {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$BeforeSave")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents_BeforeSave
{
}
impl ServerLifecycleEvents_BeforeSave {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$BeforeSave")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLifecycleEvents.EndDataPackReload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.EndDataPackReload.html)
pub enum ServerLifecycleEvents_EndDataPackReload {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents_EndDataPackReload {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents_EndDataPackReload {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$EndDataPackReload",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents_EndDataPackReload
{
}
impl ServerLifecycleEvents_EndDataPackReload {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$EndDataPackReload")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLifecycleEvents.ServerStarted](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.ServerStarted.html)
pub enum ServerLifecycleEvents_ServerStarted {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents_ServerStarted {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents_ServerStarted {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$ServerStarted")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents_ServerStarted
{
}
impl ServerLifecycleEvents_ServerStarted {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$ServerStarted")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLifecycleEvents.ServerStarting](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.ServerStarting.html)
pub enum ServerLifecycleEvents_ServerStarting {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents_ServerStarting {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents_ServerStarting {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$ServerStarting")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents_ServerStarting
{
}
impl ServerLifecycleEvents_ServerStarting {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$ServerStarting")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLifecycleEvents.ServerStopped](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.ServerStopped.html)
pub enum ServerLifecycleEvents_ServerStopped {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents_ServerStopped {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents_ServerStopped {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$ServerStopped")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents_ServerStopped
{
}
impl ServerLifecycleEvents_ServerStopped {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$ServerStopped")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLifecycleEvents.ServerStopping](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.ServerStopping.html)
pub enum ServerLifecycleEvents_ServerStopping {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents_ServerStopping {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents_ServerStopping {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$ServerStopping")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents_ServerStopping
{
}
impl ServerLifecycleEvents_ServerStopping {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$ServerStopping")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLifecycleEvents.StartDataPackReload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.StartDataPackReload.html)
pub enum ServerLifecycleEvents_StartDataPackReload {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents_StartDataPackReload {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents_StartDataPackReload {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$StartDataPackReload",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents_StartDataPackReload
{
}
impl ServerLifecycleEvents_StartDataPackReload {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$StartDataPackReload")) . as_global () }) . as_raw ()
    }
}
///interface [ServerLifecycleEvents.SyncDataPackContents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents.SyncDataPackContents.html)
pub enum ServerLifecycleEvents_SyncDataPackContents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerLifecycleEvents_SyncDataPackContents {}
unsafe impl ::java_spaghetti::JniType for ServerLifecycleEvents_SyncDataPackContents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$SyncDataPackContents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerLifecycleEvents_SyncDataPackContents
{
}
impl ServerLifecycleEvents_SyncDataPackContents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerLifecycleEvents$SyncDataPackContents")) . as_global () }) . as_raw ()
    }
}
///final class [ServerTickEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents.html)
pub enum ServerTickEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerTickEvents {}
unsafe impl ::java_spaghetti::JniType for ServerTickEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerTickEvents
{
}
impl ServerTickEvents {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [START_SERVER_TICK](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents.html#START_SERVER_TICK)
    pub fn START_SERVER_TICK<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"START_SERVER_TICK",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [END_SERVER_TICK](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents.html#END_SERVER_TICK)
    pub fn END_SERVER_TICK<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"END_SERVER_TICK",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [START_WORLD_TICK](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents.html#START_WORLD_TICK)
    pub fn START_WORLD_TICK<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"START_WORLD_TICK",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [END_WORLD_TICK](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents.html#END_WORLD_TICK)
    pub fn END_WORLD_TICK<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"END_WORLD_TICK",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerTickEvents.EndTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents.EndTick.html)
pub enum ServerTickEvents_EndTick {}
unsafe impl ::java_spaghetti::ReferenceType for ServerTickEvents_EndTick {}
unsafe impl ::java_spaghetti::JniType for ServerTickEvents_EndTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents$EndTick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerTickEvents_EndTick
{
}
impl ServerTickEvents_EndTick {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents$EndTick",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerTickEvents.EndWorldTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents.EndWorldTick.html)
pub enum ServerTickEvents_EndWorldTick {}
unsafe impl ::java_spaghetti::ReferenceType for ServerTickEvents_EndWorldTick {}
unsafe impl ::java_spaghetti::JniType for ServerTickEvents_EndWorldTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents$EndWorldTick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerTickEvents_EndWorldTick
{
}
impl ServerTickEvents_EndWorldTick {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents$EndWorldTick",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerTickEvents.StartTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents.StartTick.html)
pub enum ServerTickEvents_StartTick {}
unsafe impl ::java_spaghetti::ReferenceType for ServerTickEvents_StartTick {}
unsafe impl ::java_spaghetti::JniType for ServerTickEvents_StartTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents$StartTick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerTickEvents_StartTick
{
}
impl ServerTickEvents_StartTick {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents$StartTick",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerTickEvents.StartWorldTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents.StartWorldTick.html)
pub enum ServerTickEvents_StartWorldTick {}
unsafe impl ::java_spaghetti::ReferenceType for ServerTickEvents_StartWorldTick {}
unsafe impl ::java_spaghetti::JniType for ServerTickEvents_StartWorldTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents$StartWorldTick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerTickEvents_StartWorldTick
{
}
impl ServerTickEvents_StartWorldTick {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerTickEvents$StartWorldTick")) . as_global () }) . as_raw ()
    }
}
///final class [ServerWorldEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents.html)
pub enum ServerWorldEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ServerWorldEvents {}
unsafe impl ::java_spaghetti::JniType for ServerWorldEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerWorldEvents
{
}
impl ServerWorldEvents {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [LOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents.html#LOAD)
    pub fn LOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"LOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [UNLOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents.html#UNLOAD)
    pub fn UNLOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"UNLOAD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ServerWorldEvents.Load](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents.Load.html)
pub enum ServerWorldEvents_Load {}
unsafe impl ::java_spaghetti::ReferenceType for ServerWorldEvents_Load {}
unsafe impl ::java_spaghetti::JniType for ServerWorldEvents_Load {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents$Load")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerWorldEvents_Load
{
}
impl ServerWorldEvents_Load {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents$Load",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ServerWorldEvents.Unload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents.Unload.html)
pub enum ServerWorldEvents_Unload {}
unsafe impl ::java_spaghetti::ReferenceType for ServerWorldEvents_Unload {}
unsafe impl ::java_spaghetti::JniType for ServerWorldEvents_Unload {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents$Unload")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ServerWorldEvents_Unload
{
}
impl ServerWorldEvents_Unload {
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
                        c"net/fabricmc/fabric/api/event/lifecycle/v1/ServerWorldEvents$Unload",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
