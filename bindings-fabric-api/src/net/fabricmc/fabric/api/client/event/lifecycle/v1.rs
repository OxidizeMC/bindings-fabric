///final class [ClientBlockEntityEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents.html)
pub enum ClientBlockEntityEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientBlockEntityEvents {}
unsafe impl ::java_spaghetti::JniType for ClientBlockEntityEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientBlockEntityEvents
{
}
impl ClientBlockEntityEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents")) . as_global () }) . as_raw ()
    }
    ///**get** public static final [BLOCK_ENTITY_LOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents.html#BLOCK_ENTITY_LOAD)
    pub fn BLOCK_ENTITY_LOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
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
    ///**get** public static final [BLOCK_ENTITY_UNLOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents.html#BLOCK_ENTITY_UNLOAD)
    pub fn BLOCK_ENTITY_UNLOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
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
///interface [ClientBlockEntityEvents.Load](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents.Load.html)
pub enum ClientBlockEntityEvents_Load {}
unsafe impl ::java_spaghetti::ReferenceType for ClientBlockEntityEvents_Load {}
unsafe impl ::java_spaghetti::JniType for ClientBlockEntityEvents_Load {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents$Load")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientBlockEntityEvents_Load
{
}
impl ClientBlockEntityEvents_Load {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents$Load")) . as_global () }) . as_raw ()
    }
}
///interface [ClientBlockEntityEvents.Unload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents.Unload.html)
pub enum ClientBlockEntityEvents_Unload {}
unsafe impl ::java_spaghetti::ReferenceType for ClientBlockEntityEvents_Unload {}
unsafe impl ::java_spaghetti::JniType for ClientBlockEntityEvents_Unload {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents$Unload",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientBlockEntityEvents_Unload
{
}
impl ClientBlockEntityEvents_Unload {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientBlockEntityEvents$Unload")) . as_global () }) . as_raw ()
    }
}
///final class [ClientChunkEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents.html)
pub enum ClientChunkEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientChunkEvents {}
unsafe impl ::java_spaghetti::JniType for ClientChunkEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientChunkEvents
{
}
impl ClientChunkEvents {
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
                        c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [CHUNK_LOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents.html#CHUNK_LOAD)
    pub fn CHUNK_LOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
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
    ///**get** public static final [CHUNK_UNLOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents.html#CHUNK_UNLOAD)
    pub fn CHUNK_UNLOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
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
}
///interface [ClientChunkEvents.Load](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents.Load.html)
pub enum ClientChunkEvents_Load {}
unsafe impl ::java_spaghetti::ReferenceType for ClientChunkEvents_Load {}
unsafe impl ::java_spaghetti::JniType for ClientChunkEvents_Load {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents$Load")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientChunkEvents_Load
{
}
impl ClientChunkEvents_Load {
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
                        c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents$Load",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ClientChunkEvents.Unload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents.Unload.html)
pub enum ClientChunkEvents_Unload {}
unsafe impl ::java_spaghetti::ReferenceType for ClientChunkEvents_Unload {}
unsafe impl ::java_spaghetti::JniType for ClientChunkEvents_Unload {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents$Unload")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientChunkEvents_Unload
{
}
impl ClientChunkEvents_Unload {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientChunkEvents$Unload")) . as_global () }) . as_raw ()
    }
}
///final class [ClientEntityEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents.html)
pub enum ClientEntityEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientEntityEvents {}
unsafe impl ::java_spaghetti::JniType for ClientEntityEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientEntityEvents
{
}
impl ClientEntityEvents {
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
                        c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [ENTITY_LOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents.html#ENTITY_LOAD)
    pub fn ENTITY_LOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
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
    ///**get** public static final [ENTITY_UNLOAD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents.html#ENTITY_UNLOAD)
    pub fn ENTITY_UNLOAD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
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
}
///interface [ClientEntityEvents.Load](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents.Load.html)
pub enum ClientEntityEvents_Load {}
unsafe impl ::java_spaghetti::ReferenceType for ClientEntityEvents_Load {}
unsafe impl ::java_spaghetti::JniType for ClientEntityEvents_Load {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents$Load")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientEntityEvents_Load
{
}
impl ClientEntityEvents_Load {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents$Load")) . as_global () }) . as_raw ()
    }
}
///interface [ClientEntityEvents.Unload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents.Unload.html)
pub enum ClientEntityEvents_Unload {}
unsafe impl ::java_spaghetti::ReferenceType for ClientEntityEvents_Unload {}
unsafe impl ::java_spaghetti::JniType for ClientEntityEvents_Unload {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents$Unload")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientEntityEvents_Unload
{
}
impl ClientEntityEvents_Unload {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientEntityEvents$Unload")) . as_global () }) . as_raw ()
    }
}
///final class [ClientLifecycleEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents.html)
pub enum ClientLifecycleEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientLifecycleEvents {}
unsafe impl ::java_spaghetti::JniType for ClientLifecycleEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientLifecycleEvents
{
}
impl ClientLifecycleEvents {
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
                        c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [CLIENT_STARTED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents.html#CLIENT_STARTED)
    pub fn CLIENT_STARTED<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"CLIENT_STARTED",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [CLIENT_STOPPING](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents.html#CLIENT_STOPPING)
    pub fn CLIENT_STOPPING<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"CLIENT_STOPPING",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ClientLifecycleEvents.ClientStarted](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents.ClientStarted.html)
pub enum ClientLifecycleEvents_ClientStarted {}
unsafe impl ::java_spaghetti::ReferenceType for ClientLifecycleEvents_ClientStarted {}
unsafe impl ::java_spaghetti::JniType for ClientLifecycleEvents_ClientStarted {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents$ClientStarted")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientLifecycleEvents_ClientStarted
{
}
impl ClientLifecycleEvents_ClientStarted {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents$ClientStarted")) . as_global () }) . as_raw ()
    }
}
///interface [ClientLifecycleEvents.ClientStopping](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents.ClientStopping.html)
pub enum ClientLifecycleEvents_ClientStopping {}
unsafe impl ::java_spaghetti::ReferenceType for ClientLifecycleEvents_ClientStopping {}
unsafe impl ::java_spaghetti::JniType for ClientLifecycleEvents_ClientStopping {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents$ClientStopping")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientLifecycleEvents_ClientStopping
{
}
impl ClientLifecycleEvents_ClientStopping {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientLifecycleEvents$ClientStopping")) . as_global () }) . as_raw ()
    }
}
///final class [ClientTickEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents.html)
pub enum ClientTickEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientTickEvents {}
unsafe impl ::java_spaghetti::JniType for ClientTickEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientTickEvents
{
}
impl ClientTickEvents {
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
                        c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [START_CLIENT_TICK](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents.html#START_CLIENT_TICK)
    pub fn START_CLIENT_TICK<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"START_CLIENT_TICK",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [END_CLIENT_TICK](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents.html#END_CLIENT_TICK)
    pub fn END_CLIENT_TICK<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"END_CLIENT_TICK",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [START_WORLD_TICK](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents.html#START_WORLD_TICK)
    pub fn START_WORLD_TICK<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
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
    ///**get** public static final [END_WORLD_TICK](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents.html#END_WORLD_TICK)
    pub fn END_WORLD_TICK<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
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
///interface [ClientTickEvents.EndTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents.EndTick.html)
pub enum ClientTickEvents_EndTick {}
unsafe impl ::java_spaghetti::ReferenceType for ClientTickEvents_EndTick {}
unsafe impl ::java_spaghetti::JniType for ClientTickEvents_EndTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents$EndTick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientTickEvents_EndTick
{
}
impl ClientTickEvents_EndTick {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents$EndTick")) . as_global () }) . as_raw ()
    }
}
///interface [ClientTickEvents.EndWorldTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents.EndWorldTick.html)
pub enum ClientTickEvents_EndWorldTick {}
unsafe impl ::java_spaghetti::ReferenceType for ClientTickEvents_EndWorldTick {}
unsafe impl ::java_spaghetti::JniType for ClientTickEvents_EndWorldTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents$EndWorldTick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientTickEvents_EndWorldTick
{
}
impl ClientTickEvents_EndWorldTick {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents$EndWorldTick")) . as_global () }) . as_raw ()
    }
}
///interface [ClientTickEvents.StartTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents.StartTick.html)
pub enum ClientTickEvents_StartTick {}
unsafe impl ::java_spaghetti::ReferenceType for ClientTickEvents_StartTick {}
unsafe impl ::java_spaghetti::JniType for ClientTickEvents_StartTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents$StartTick")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientTickEvents_StartTick
{
}
impl ClientTickEvents_StartTick {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents$StartTick")) . as_global () }) . as_raw ()
    }
}
///interface [ClientTickEvents.StartWorldTick](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents.StartWorldTick.html)
pub enum ClientTickEvents_StartWorldTick {}
unsafe impl ::java_spaghetti::ReferenceType for ClientTickEvents_StartWorldTick {}
unsafe impl ::java_spaghetti::JniType for ClientTickEvents_StartWorldTick {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents$StartWorldTick",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientTickEvents_StartWorldTick
{
}
impl ClientTickEvents_StartWorldTick {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientTickEvents$StartWorldTick")) . as_global () }) . as_raw ()
    }
}
///final class [ClientWorldEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientWorldEvents.html)
pub enum ClientWorldEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ClientWorldEvents {}
unsafe impl ::java_spaghetti::JniType for ClientWorldEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientWorldEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientWorldEvents
{
}
impl ClientWorldEvents {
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
                        c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientWorldEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [AFTER_CLIENT_WORLD_CHANGE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientWorldEvents.html#AFTER_CLIENT_WORLD_CHANGE)
    pub fn AFTER_CLIENT_WORLD_CHANGE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"AFTER_CLIENT_WORLD_CHANGE",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ClientWorldEvents.AfterClientWorldChange](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientWorldEvents.AfterClientWorldChange.html)
pub enum ClientWorldEvents_AfterClientWorldChange {}
unsafe impl ::java_spaghetti::ReferenceType for ClientWorldEvents_AfterClientWorldChange {}
unsafe impl ::java_spaghetti::JniType for ClientWorldEvents_AfterClientWorldChange {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientWorldEvents$AfterClientWorldChange")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ClientWorldEvents_AfterClientWorldChange
{
}
impl ClientWorldEvents_AfterClientWorldChange {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/event/lifecycle/v1/ClientWorldEvents$AfterClientWorldChange")) . as_global () }) . as_raw ()
    }
}
