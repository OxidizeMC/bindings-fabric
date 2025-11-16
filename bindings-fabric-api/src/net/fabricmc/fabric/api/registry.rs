///interface [CompostingChanceRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/CompostingChanceRegistry.html)
pub enum CompostingChanceRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for CompostingChanceRegistry {}
unsafe impl ::java_spaghetti::JniType for CompostingChanceRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/CompostingChanceRegistry")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::util::Item2ObjectMap>
    for CompostingChanceRegistry
{
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for CompostingChanceRegistry
{
}
impl CompostingChanceRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/CompostingChanceRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [INSTANCE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/CompostingChanceRegistry.html#INSTANCE)
    pub fn INSTANCE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, CompostingChanceRegistry>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"INSTANCE",
                        c"Lnet/fabricmc/fabric/api/registry/CompostingChanceRegistry;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [FabricBrewingRecipeRegistryBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FabricBrewingRecipeRegistryBuilder.html)
pub enum FabricBrewingRecipeRegistryBuilder {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBrewingRecipeRegistryBuilder {}
unsafe impl ::java_spaghetti::JniType for FabricBrewingRecipeRegistryBuilder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/FabricBrewingRecipeRegistryBuilder")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FabricBrewingRecipeRegistryBuilder
{
}
impl FabricBrewingRecipeRegistryBuilder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/FabricBrewingRecipeRegistryBuilder",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [BUILD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FabricBrewingRecipeRegistryBuilder.html#BUILD)
    pub fn BUILD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"BUILD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [FabricBrewingRecipeRegistryBuilder.BuildCallback](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FabricBrewingRecipeRegistryBuilder.BuildCallback.html)
pub enum FabricBrewingRecipeRegistryBuilder_BuildCallback {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBrewingRecipeRegistryBuilder_BuildCallback {}
unsafe impl ::java_spaghetti::JniType for FabricBrewingRecipeRegistryBuilder_BuildCallback {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/registry/FabricBrewingRecipeRegistryBuilder$BuildCallback",
        )
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FabricBrewingRecipeRegistryBuilder_BuildCallback
{
}
impl FabricBrewingRecipeRegistryBuilder_BuildCallback {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/registry/FabricBrewingRecipeRegistryBuilder$BuildCallback")) . as_global () }) . as_raw ()
    }
}
///interface [FlammableBlockRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FlammableBlockRegistry.html)
pub enum FlammableBlockRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for FlammableBlockRegistry {}
unsafe impl ::java_spaghetti::JniType for FlammableBlockRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/FlammableBlockRegistry")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::util::Block2ObjectMap>
    for FlammableBlockRegistry
{
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FlammableBlockRegistry
{
}
impl FlammableBlockRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/registry/FlammableBlockRegistry"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getDefaultInstance](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FlammableBlockRegistry.html#getDefaultInstance())
    pub fn getDefaultInstance<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, FlammableBlockRegistry>>,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"getDefaultInstance",
                        c"()Lnet/fabricmc/fabric/api/registry/FlammableBlockRegistry;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [FlammableBlockRegistry.Entry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FlammableBlockRegistry.Entry.html)
pub enum FlammableBlockRegistry_Entry {}
unsafe impl ::java_spaghetti::ReferenceType for FlammableBlockRegistry_Entry {}
unsafe impl ::java_spaghetti::JniType for FlammableBlockRegistry_Entry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/FlammableBlockRegistry$Entry")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FlammableBlockRegistry_Entry
{
}
impl FlammableBlockRegistry_Entry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/FlammableBlockRegistry$Entry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[Entry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FlammableBlockRegistry.Entry.html#Entry(int,int))
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: i32,
        arg1: i32,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [
                ::java_spaghetti::AsJValue::as_jvalue(&arg0),
                ::java_spaghetti::AsJValue::as_jvalue(&arg1),
            ];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"(II)V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getBurnChance](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FlammableBlockRegistry.Entry.html#getBurnChance())
    pub fn getBurnChance<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"getBurnChance",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getSpreadChance](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FlammableBlockRegistry.Entry.html#getSpreadChance())
    pub fn getSpreadChance<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"getSpreadChance",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[equals](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FlammableBlockRegistry.Entry.html#equals(java.lang.Object))
    pub fn equals<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::super::super::super::super::java::lang::Object>,
    ) -> ::std::result::Result<
        bool,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"equals",
                        c"(Ljava/lang/Object;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[hashCode](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FlammableBlockRegistry.Entry.html#hashCode())
    pub fn hashCode<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"hashCode",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [FlattenableBlockRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FlattenableBlockRegistry.html)
pub enum FlattenableBlockRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for FlattenableBlockRegistry {}
unsafe impl ::java_spaghetti::JniType for FlattenableBlockRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/FlattenableBlockRegistry")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FlattenableBlockRegistry
{
}
impl FlattenableBlockRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/FlattenableBlockRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FuelRegistryEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FuelRegistryEvents.html)
pub enum FuelRegistryEvents {}
unsafe impl ::java_spaghetti::ReferenceType for FuelRegistryEvents {}
unsafe impl ::java_spaghetti::JniType for FuelRegistryEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/FuelRegistryEvents")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FuelRegistryEvents
{
}
impl FuelRegistryEvents {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/registry/FuelRegistryEvents"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [BUILD](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FuelRegistryEvents.html#BUILD)
    pub fn BUILD<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"BUILD",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [EXCLUSIONS](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FuelRegistryEvents.html#EXCLUSIONS)
    pub fn EXCLUSIONS<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::event::Event>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"EXCLUSIONS",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [FuelRegistryEvents.BuildCallback](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FuelRegistryEvents.BuildCallback.html)
pub enum FuelRegistryEvents_BuildCallback {}
unsafe impl ::java_spaghetti::ReferenceType for FuelRegistryEvents_BuildCallback {}
unsafe impl ::java_spaghetti::JniType for FuelRegistryEvents_BuildCallback {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/FuelRegistryEvents$BuildCallback")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FuelRegistryEvents_BuildCallback
{
}
impl FuelRegistryEvents_BuildCallback {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/FuelRegistryEvents$BuildCallback",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FuelRegistryEvents.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FuelRegistryEvents.Context.html)
pub enum FuelRegistryEvents_Context {}
unsafe impl ::java_spaghetti::ReferenceType for FuelRegistryEvents_Context {}
unsafe impl ::java_spaghetti::JniType for FuelRegistryEvents_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/FuelRegistryEvents$Context")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FuelRegistryEvents_Context
{
}
impl FuelRegistryEvents_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/FuelRegistryEvents$Context",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[baseSmeltTime](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FuelRegistryEvents.Context.html#baseSmeltTime())
    pub fn baseSmeltTime<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"baseSmeltTime",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [FuelRegistryEvents.ExclusionsCallback](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/FuelRegistryEvents.ExclusionsCallback.html)
pub enum FuelRegistryEvents_ExclusionsCallback {}
unsafe impl ::java_spaghetti::ReferenceType for FuelRegistryEvents_ExclusionsCallback {}
unsafe impl ::java_spaghetti::JniType for FuelRegistryEvents_ExclusionsCallback {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/FuelRegistryEvents$ExclusionsCallback")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for FuelRegistryEvents_ExclusionsCallback
{
}
impl FuelRegistryEvents_ExclusionsCallback {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/FuelRegistryEvents$ExclusionsCallback",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [LandPathNodeTypesRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry.html)
pub enum LandPathNodeTypesRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for LandPathNodeTypesRegistry {}
unsafe impl ::java_spaghetti::JniType for LandPathNodeTypesRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for LandPathNodeTypesRegistry
{
}
impl LandPathNodeTypesRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [LandPathNodeTypesRegistry.DynamicPathNodeTypeProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry.DynamicPathNodeTypeProvider.html)
pub enum LandPathNodeTypesRegistry_DynamicPathNodeTypeProvider {}
unsafe impl ::java_spaghetti::ReferenceType
    for LandPathNodeTypesRegistry_DynamicPathNodeTypeProvider
{
}
unsafe impl ::java_spaghetti::JniType for LandPathNodeTypesRegistry_DynamicPathNodeTypeProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry$DynamicPathNodeTypeProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<LandPathNodeTypesRegistry_PathNodeTypeProvider>
    for LandPathNodeTypesRegistry_DynamicPathNodeTypeProvider
{
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for LandPathNodeTypesRegistry_DynamicPathNodeTypeProvider
{
}
impl LandPathNodeTypesRegistry_DynamicPathNodeTypeProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry$DynamicPathNodeTypeProvider")) . as_global () }) . as_raw ()
    }
}
///interface [LandPathNodeTypesRegistry.PathNodeTypeProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry.PathNodeTypeProvider.html)
pub enum LandPathNodeTypesRegistry_PathNodeTypeProvider {}
unsafe impl ::java_spaghetti::ReferenceType for LandPathNodeTypesRegistry_PathNodeTypeProvider {}
unsafe impl ::java_spaghetti::JniType for LandPathNodeTypesRegistry_PathNodeTypeProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry$PathNodeTypeProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for LandPathNodeTypesRegistry_PathNodeTypeProvider
{
}
impl LandPathNodeTypesRegistry_PathNodeTypeProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry$PathNodeTypeProvider")) . as_global () }) . as_raw ()
    }
}
///interface [LandPathNodeTypesRegistry.StaticPathNodeTypeProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry.StaticPathNodeTypeProvider.html)
pub enum LandPathNodeTypesRegistry_StaticPathNodeTypeProvider {}
unsafe impl ::java_spaghetti::ReferenceType
    for LandPathNodeTypesRegistry_StaticPathNodeTypeProvider
{
}
unsafe impl ::java_spaghetti::JniType for LandPathNodeTypesRegistry_StaticPathNodeTypeProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry$StaticPathNodeTypeProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<LandPathNodeTypesRegistry_PathNodeTypeProvider>
    for LandPathNodeTypesRegistry_StaticPathNodeTypeProvider
{
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for LandPathNodeTypesRegistry_StaticPathNodeTypeProvider
{
}
impl LandPathNodeTypesRegistry_StaticPathNodeTypeProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/registry/LandPathNodeTypesRegistry$StaticPathNodeTypeProvider")) . as_global () }) . as_raw ()
    }
}
///final class [OxidizableBlocksRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/OxidizableBlocksRegistry.html)
pub enum OxidizableBlocksRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for OxidizableBlocksRegistry {}
unsafe impl ::java_spaghetti::JniType for OxidizableBlocksRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/OxidizableBlocksRegistry")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for OxidizableBlocksRegistry
{
}
impl OxidizableBlocksRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/OxidizableBlocksRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [SculkSensorFrequencyRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/SculkSensorFrequencyRegistry.html)
pub enum SculkSensorFrequencyRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for SculkSensorFrequencyRegistry {}
unsafe impl ::java_spaghetti::JniType for SculkSensorFrequencyRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/SculkSensorFrequencyRegistry")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for SculkSensorFrequencyRegistry
{
}
impl SculkSensorFrequencyRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/SculkSensorFrequencyRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [StrippableBlockRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/StrippableBlockRegistry.html)
pub enum StrippableBlockRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for StrippableBlockRegistry {}
unsafe impl ::java_spaghetti::JniType for StrippableBlockRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/StrippableBlockRegistry")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for StrippableBlockRegistry
{
}
impl StrippableBlockRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/registry/StrippableBlockRegistry"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [StrippableBlockRegistry.StrippingTransformer](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/StrippableBlockRegistry.StrippingTransformer.html)
pub enum StrippableBlockRegistry_StrippingTransformer {}
unsafe impl ::java_spaghetti::ReferenceType for StrippableBlockRegistry_StrippingTransformer {}
unsafe impl ::java_spaghetti::JniType for StrippableBlockRegistry_StrippingTransformer {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/StrippableBlockRegistry$StrippingTransformer")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for StrippableBlockRegistry_StrippingTransformer
{
}
impl StrippableBlockRegistry_StrippingTransformer {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/registry/StrippableBlockRegistry$StrippingTransformer")) . as_global () }) . as_raw ()
    }
    ///**get** public static final [DEFAULT_STATE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/StrippableBlockRegistry.StrippingTransformer.html#DEFAULT_STATE)
    pub fn DEFAULT_STATE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, StrippableBlockRegistry_StrippingTransformer>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD . get_or_init (| | :: java_spaghetti :: JFieldID :: from_raw (__jni_env . require_static_field (__jni_class , c"DEFAULT_STATE" , c"Lnet/fabricmc/fabric/api/registry/StrippableBlockRegistry$StrippingTransformer;"))) . as_raw () ;
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [VANILLA](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/StrippableBlockRegistry.StrippingTransformer.html#VANILLA)
    pub fn VANILLA<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, StrippableBlockRegistry_StrippingTransformer>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD . get_or_init (| | :: java_spaghetti :: JFieldID :: from_raw (__jni_env . require_static_field (__jni_class , c"VANILLA" , c"Lnet/fabricmc/fabric/api/registry/StrippableBlockRegistry$StrippingTransformer;"))) . as_raw () ;
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [COPY](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/StrippableBlockRegistry.StrippingTransformer.html#COPY)
    pub fn COPY<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, StrippableBlockRegistry_StrippingTransformer>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD . get_or_init (| | :: java_spaghetti :: JFieldID :: from_raw (__jni_env . require_static_field (__jni_class , c"COPY" , c"Lnet/fabricmc/fabric/api/registry/StrippableBlockRegistry$StrippingTransformer;"))) . as_raw () ;
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///final class [TillableBlockRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/TillableBlockRegistry.html)
pub enum TillableBlockRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for TillableBlockRegistry {}
unsafe impl ::java_spaghetti::JniType for TillableBlockRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/TillableBlockRegistry")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for TillableBlockRegistry
{
}
impl TillableBlockRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/registry/TillableBlockRegistry"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [VillagerInteractionRegistries](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/registry/VillagerInteractionRegistries.html)
pub enum VillagerInteractionRegistries {}
unsafe impl ::java_spaghetti::ReferenceType for VillagerInteractionRegistries {}
unsafe impl ::java_spaghetti::JniType for VillagerInteractionRegistries {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/registry/VillagerInteractionRegistries")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for VillagerInteractionRegistries
{
}
impl VillagerInteractionRegistries {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/registry/VillagerInteractionRegistries",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
