///final class [ArgumentTypeRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/command/v2/ArgumentTypeRegistry.html)
pub enum ArgumentTypeRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for ArgumentTypeRegistry {}
unsafe impl ::java_spaghetti::JniType for ArgumentTypeRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/command/v2/ArgumentTypeRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ArgumentTypeRegistry
{
}
impl ArgumentTypeRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/command/v2/ArgumentTypeRegistry"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [CommandRegistrationCallback](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/command/v2/CommandRegistrationCallback.html)
pub enum CommandRegistrationCallback {}
unsafe impl ::java_spaghetti::ReferenceType for CommandRegistrationCallback {}
unsafe impl ::java_spaghetti::JniType for CommandRegistrationCallback {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/command/v2/CommandRegistrationCallback")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for CommandRegistrationCallback
{
}
impl CommandRegistrationCallback {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/command/v2/CommandRegistrationCallback",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [EVENT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/command/v2/CommandRegistrationCallback.html#EVENT)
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
///final class [EntitySelectorOptionRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/command/v2/EntitySelectorOptionRegistry.html)
pub enum EntitySelectorOptionRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for EntitySelectorOptionRegistry {}
unsafe impl ::java_spaghetti::JniType for EntitySelectorOptionRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/command/v2/EntitySelectorOptionRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for EntitySelectorOptionRegistry
{
}
impl EntitySelectorOptionRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/command/v2/EntitySelectorOptionRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricEntitySelectorReader](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/command/v2/FabricEntitySelectorReader.html)
pub enum FabricEntitySelectorReader {}
unsafe impl ::java_spaghetti::ReferenceType for FabricEntitySelectorReader {}
unsafe impl ::java_spaghetti::JniType for FabricEntitySelectorReader {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/command/v2/FabricEntitySelectorReader")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricEntitySelectorReader
{
}
impl FabricEntitySelectorReader {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/command/v2/FabricEntitySelectorReader",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
