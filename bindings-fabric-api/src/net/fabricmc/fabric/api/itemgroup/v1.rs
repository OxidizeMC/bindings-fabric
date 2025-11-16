///final class [FabricItemGroup](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroup.html)
pub enum FabricItemGroup {}
unsafe impl ::java_spaghetti::ReferenceType for FabricItemGroup {}
unsafe impl ::java_spaghetti::JniType for FabricItemGroup {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroup")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricItemGroup
{
}
impl FabricItemGroup {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroup"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [FabricItemGroupEntries](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroupEntries.html)
pub enum FabricItemGroupEntries {}
unsafe impl ::java_spaghetti::ReferenceType for FabricItemGroupEntries {}
unsafe impl ::java_spaghetti::JniType for FabricItemGroupEntries {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroupEntries")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricItemGroupEntries
{
}
impl FabricItemGroupEntries {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroupEntries",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[shouldShowOpRestrictedItems](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroupEntries.html#shouldShowOpRestrictedItems())
    pub fn shouldShowOpRestrictedItems<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"shouldShowOpRestrictedItems",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FabricItemGroupEntries.1](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroupEntries.1.html)
enum FabricItemGroupEntries__1 {}
unsafe impl ::java_spaghetti::ReferenceType for FabricItemGroupEntries__1 {}
unsafe impl ::java_spaghetti::JniType for FabricItemGroupEntries__1 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroupEntries$1")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricItemGroupEntries__1
{
}
impl FabricItemGroupEntries__1 {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/itemgroup/v1/FabricItemGroupEntries$1",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ItemGroupEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents.html)
pub enum ItemGroupEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ItemGroupEvents {}
unsafe impl ::java_spaghetti::JniType for ItemGroupEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ItemGroupEvents
{
}
impl ItemGroupEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [MODIFY_ENTRIES_ALL](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents.html#MODIFY_ENTRIES_ALL)
    pub fn MODIFY_ENTRIES_ALL<'env>(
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
                        c"MODIFY_ENTRIES_ALL",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ItemGroupEvents.ModifyEntries](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents.ModifyEntries.html)
pub enum ItemGroupEvents_ModifyEntries {}
unsafe impl ::java_spaghetti::ReferenceType for ItemGroupEvents_ModifyEntries {}
unsafe impl ::java_spaghetti::JniType for ItemGroupEvents_ModifyEntries {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents$ModifyEntries")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ItemGroupEvents_ModifyEntries
{
}
impl ItemGroupEvents_ModifyEntries {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents$ModifyEntries",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[modifyEntries](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents.ModifyEntries.html#modifyEntries(net.fabricmc.fabric.api.itemgroup.v1.FabricItemGroupEntries))
    pub fn modifyEntries<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<FabricItemGroupEntries>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"modifyEntries",
                        c"(Lnet/fabricmc/fabric/api/itemgroup/v1/FabricItemGroupEntries;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ItemGroupEvents.ModifyEntriesAll](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents.ModifyEntriesAll.html)
pub enum ItemGroupEvents_ModifyEntriesAll {}
unsafe impl ::java_spaghetti::ReferenceType for ItemGroupEvents_ModifyEntriesAll {}
unsafe impl ::java_spaghetti::JniType for ItemGroupEvents_ModifyEntriesAll {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents$ModifyEntriesAll")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for ItemGroupEvents_ModifyEntriesAll
{
}
impl ItemGroupEvents_ModifyEntriesAll {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/itemgroup/v1/ItemGroupEvents$ModifyEntriesAll",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
