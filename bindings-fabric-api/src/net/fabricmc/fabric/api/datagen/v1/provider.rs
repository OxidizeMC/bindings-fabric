///class [FabricAdvancementProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricAdvancementProvider.html)
pub enum FabricAdvancementProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricAdvancementProvider {}
unsafe impl ::java_spaghetti::JniType for FabricAdvancementProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricAdvancementProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricAdvancementProvider
{
}
impl FabricAdvancementProvider {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricAdvancementProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[method_10321](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricAdvancementProvider.html#method_10321())
    pub fn method_10321<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_10321",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FabricBlockLootTableProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricBlockLootTableProvider.html)
pub enum FabricBlockLootTableProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlockLootTableProvider {}
unsafe impl ::java_spaghetti::JniType for FabricBlockLootTableProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricBlockLootTableProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FabricLootTableProvider>
    for FabricBlockLootTableProvider
{
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricBlockLootTableProvider
{
}
impl FabricBlockLootTableProvider {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricBlockLootTableProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[method_10379](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricBlockLootTableProvider.html#method_10379())
    pub fn method_10379<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_10379",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[method_10321](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricBlockLootTableProvider.html#method_10321())
    pub fn method_10321<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_10321",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FabricCodecDataProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricCodecDataProvider.html)
pub enum FabricCodecDataProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricCodecDataProvider {}
unsafe impl ::java_spaghetti::JniType for FabricCodecDataProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricCodecDataProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricCodecDataProvider
{
}
impl FabricCodecDataProvider {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricCodecDataProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [FabricDynamicRegistryProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider.html)
pub enum FabricDynamicRegistryProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricDynamicRegistryProvider {}
unsafe impl ::java_spaghetti::JniType for FabricDynamicRegistryProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricDynamicRegistryProvider
{
}
impl FabricDynamicRegistryProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider")) . as_global () }) . as_raw ()
    }
}
///final class [FabricDynamicRegistryProvider.ConditionalEntry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider.ConditionalEntry.html)
enum FabricDynamicRegistryProvider_ConditionalEntry {}
unsafe impl ::java_spaghetti::ReferenceType for FabricDynamicRegistryProvider_ConditionalEntry {}
unsafe impl ::java_spaghetti::JniType for FabricDynamicRegistryProvider_ConditionalEntry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider$ConditionalEntry")
    }
}
impl FabricDynamicRegistryProvider_ConditionalEntry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider$ConditionalEntry")) . as_global () }) . as_raw ()
    }
    ///[toString](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider.ConditionalEntry.html#toString())
    pub fn toString<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"toString",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[hashCode](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider.ConditionalEntry.html#hashCode())
    pub fn hashCode<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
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
                        c"hashCode",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[equals](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider.ConditionalEntry.html#equals(java.lang.Object))
    pub fn equals<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::Object,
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
                        c"equals",
                        c"(Ljava/lang/Object;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[value](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider.ConditionalEntry.html#value())
    pub fn value<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::java::lang::Object,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"value",
                        c"()Ljava/lang/Object;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[conditions](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider.ConditionalEntry.html#conditions())
    pub fn conditions<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                ::java_spaghetti::ObjectArray<
                    super::super::super::resource::conditions::v1::ResourceCondition,
                    super::super::super::super::super::super::super::java::lang::Throwable,
                >,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"conditions",
                        c"()[Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [FabricDynamicRegistryProvider.Entries](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider.Entries.html)
pub enum FabricDynamicRegistryProvider_Entries {}
unsafe impl ::java_spaghetti::ReferenceType for FabricDynamicRegistryProvider_Entries {}
unsafe impl ::java_spaghetti::JniType for FabricDynamicRegistryProvider_Entries {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider$Entries",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricDynamicRegistryProvider_Entries
{
}
impl FabricDynamicRegistryProvider_Entries {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider$Entries")) . as_global () }) . as_raw ()
    }
}
///class [FabricDynamicRegistryProvider.RegistryEntries](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider.RegistryEntries.html)
enum FabricDynamicRegistryProvider_RegistryEntries {}
unsafe impl ::java_spaghetti::ReferenceType for FabricDynamicRegistryProvider_RegistryEntries {}
unsafe impl ::java_spaghetti::JniType for FabricDynamicRegistryProvider_RegistryEntries {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider$RegistryEntries")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricDynamicRegistryProvider_RegistryEntries
{
}
impl FabricDynamicRegistryProvider_RegistryEntries {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricDynamicRegistryProvider$RegistryEntries")) . as_global () }) . as_raw ()
    }
}
///class [FabricEntityLootTableProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricEntityLootTableProvider.html)
pub enum FabricEntityLootTableProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricEntityLootTableProvider {}
unsafe impl ::java_spaghetti::JniType for FabricEntityLootTableProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricEntityLootTableProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FabricLootTableProvider>
    for FabricEntityLootTableProvider
{
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricEntityLootTableProvider
{
}
impl FabricEntityLootTableProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricEntityLootTableProvider")) . as_global () }) . as_raw ()
    }
    ///[method_10400](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricEntityLootTableProvider.html#method_10400())
    pub fn method_10400<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_10400",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[method_10321](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricEntityLootTableProvider.html#method_10321())
    pub fn method_10321<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_10321",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FabricLanguageProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricLanguageProvider.html)
pub enum FabricLanguageProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricLanguageProvider {}
unsafe impl ::java_spaghetti::JniType for FabricLanguageProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricLanguageProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricLanguageProvider
{
}
impl FabricLanguageProvider {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricLanguageProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[method_10321](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricLanguageProvider.html#method_10321())
    pub fn method_10321<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_10321",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [FabricLanguageProvider.TranslationBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricLanguageProvider.TranslationBuilder.html)
pub enum FabricLanguageProvider_TranslationBuilder {}
unsafe impl ::java_spaghetti::ReferenceType for FabricLanguageProvider_TranslationBuilder {}
unsafe impl ::java_spaghetti::JniType for FabricLanguageProvider_TranslationBuilder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricLanguageProvider$TranslationBuilder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricLanguageProvider_TranslationBuilder
{
}
impl FabricLanguageProvider_TranslationBuilder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricLanguageProvider$TranslationBuilder")) . as_global () }) . as_raw ()
    }
    ///[add](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricLanguageProvider.TranslationBuilder.html#add(java.lang.String,java.lang.String))
    pub fn add_String_String<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::java::lang::String,
        >,
        arg1: impl ::java_spaghetti::AsArg<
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
            let __jni_args = [
                ::java_spaghetti::AsJValue::as_jvalue(&arg0),
                ::java_spaghetti::AsJValue::as_jvalue(&arg1),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"add",
                        c"(Ljava/lang/String;Ljava/lang/String;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [FabricLootTableProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricLootTableProvider.html)
pub enum FabricLootTableProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricLootTableProvider {}
unsafe impl ::java_spaghetti::JniType for FabricLootTableProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricLootTableProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricLootTableProvider
{
}
impl FabricLootTableProvider {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricLootTableProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricProvidedTagBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricProvidedTagBuilder.html)
pub enum FabricProvidedTagBuilder {}
unsafe impl ::java_spaghetti::ReferenceType for FabricProvidedTagBuilder {}
unsafe impl ::java_spaghetti::JniType for FabricProvidedTagBuilder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricProvidedTagBuilder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricProvidedTagBuilder
{
}
impl FabricProvidedTagBuilder {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricProvidedTagBuilder",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [FabricRecipeProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider.html)
pub enum FabricRecipeProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricRecipeProvider {}
unsafe impl ::java_spaghetti::JniType for FabricRecipeProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider")
    }
}
impl FabricRecipeProvider {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [FabricRecipeProvider.1](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider.1.html)
enum FabricRecipeProvider__1 {}
unsafe impl ::java_spaghetti::ReferenceType for FabricRecipeProvider__1 {}
unsafe impl ::java_spaghetti::JniType for FabricRecipeProvider__1 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider$1")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricRecipeProvider__1
{
}
impl FabricRecipeProvider__1 {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider$1",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[method_62738](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider.1.html#method_62738())
    pub fn method_62738<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_62738",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FabricRecipeProvider.2](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider.2.html)
enum FabricRecipeProvider__2 {}
unsafe impl ::java_spaghetti::ReferenceType for FabricRecipeProvider__2 {}
unsafe impl ::java_spaghetti::JniType for FabricRecipeProvider__2 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider$2")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricRecipeProvider__2
{
}
impl FabricRecipeProvider__2 {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider$2",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[method_62738](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricRecipeProvider.2.html#method_62738())
    pub fn method_62738<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_62738",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FabricTagProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider.html)
pub enum FabricTagProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricTagProvider {}
unsafe impl ::java_spaghetti::JniType for FabricTagProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider")
    }
}
impl FabricTagProvider {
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
                        c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [FabricTagProvider.AliasGroupBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider.AliasGroupBuilder.html)
pub enum FabricTagProvider_AliasGroupBuilder {}
unsafe impl ::java_spaghetti::ReferenceType for FabricTagProvider_AliasGroupBuilder {}
unsafe impl ::java_spaghetti::JniType for FabricTagProvider_AliasGroupBuilder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$AliasGroupBuilder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricTagProvider_AliasGroupBuilder
{
}
impl FabricTagProvider_AliasGroupBuilder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$AliasGroupBuilder")) . as_global () }) . as_raw ()
    }
}
///class [FabricTagProvider.BlockEntityTypeTagProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider.BlockEntityTypeTagProvider.html)
pub enum FabricTagProvider_BlockEntityTypeTagProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricTagProvider_BlockEntityTypeTagProvider {}
unsafe impl ::java_spaghetti::JniType for FabricTagProvider_BlockEntityTypeTagProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$BlockEntityTypeTagProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider_FabricValueLookupTagProvider>
    for FabricTagProvider_BlockEntityTypeTagProvider
{
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider>
    for FabricTagProvider_BlockEntityTypeTagProvider
{
}
impl FabricTagProvider_BlockEntityTypeTagProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$BlockEntityTypeTagProvider")) . as_global () }) . as_raw ()
    }
}
///class [FabricTagProvider.BlockTagProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider.BlockTagProvider.html)
pub enum FabricTagProvider_BlockTagProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricTagProvider_BlockTagProvider {}
unsafe impl ::java_spaghetti::JniType for FabricTagProvider_BlockTagProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$BlockTagProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider_FabricValueLookupTagProvider>
    for FabricTagProvider_BlockTagProvider
{
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider>
    for FabricTagProvider_BlockTagProvider
{
}
impl FabricTagProvider_BlockTagProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$BlockTagProvider")) . as_global () }) . as_raw ()
    }
}
///class [FabricTagProvider.EntityTypeTagProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider.EntityTypeTagProvider.html)
pub enum FabricTagProvider_EntityTypeTagProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricTagProvider_EntityTypeTagProvider {}
unsafe impl ::java_spaghetti::JniType for FabricTagProvider_EntityTypeTagProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$EntityTypeTagProvider",
        )
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider_FabricValueLookupTagProvider>
    for FabricTagProvider_EntityTypeTagProvider
{
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider>
    for FabricTagProvider_EntityTypeTagProvider
{
}
impl FabricTagProvider_EntityTypeTagProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$EntityTypeTagProvider")) . as_global () }) . as_raw ()
    }
}
///class [FabricTagProvider.FabricValueLookupTagProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider.FabricValueLookupTagProvider.html)
pub enum FabricTagProvider_FabricValueLookupTagProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricTagProvider_FabricValueLookupTagProvider {}
unsafe impl ::java_spaghetti::JniType for FabricTagProvider_FabricValueLookupTagProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$FabricValueLookupTagProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider>
    for FabricTagProvider_FabricValueLookupTagProvider
{
}
impl FabricTagProvider_FabricValueLookupTagProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$FabricValueLookupTagProvider")) . as_global () }) . as_raw ()
    }
}
///class [FabricTagProvider.FluidTagProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider.FluidTagProvider.html)
pub enum FabricTagProvider_FluidTagProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricTagProvider_FluidTagProvider {}
unsafe impl ::java_spaghetti::JniType for FabricTagProvider_FluidTagProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$FluidTagProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider_FabricValueLookupTagProvider>
    for FabricTagProvider_FluidTagProvider
{
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider>
    for FabricTagProvider_FluidTagProvider
{
}
impl FabricTagProvider_FluidTagProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$FluidTagProvider")) . as_global () }) . as_raw ()
    }
}
///class [FabricTagProvider.ItemTagProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider.ItemTagProvider.html)
pub enum FabricTagProvider_ItemTagProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricTagProvider_ItemTagProvider {}
unsafe impl ::java_spaghetti::JniType for FabricTagProvider_ItemTagProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$ItemTagProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider_FabricValueLookupTagProvider>
    for FabricTagProvider_ItemTagProvider
{
}
unsafe impl ::java_spaghetti::AssignableTo<FabricTagProvider>
    for FabricTagProvider_ItemTagProvider
{
}
impl FabricTagProvider_ItemTagProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/FabricTagProvider$ItemTagProvider")) . as_global () }) . as_raw ()
    }
}
///class [SimpleFabricLootTableProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/SimpleFabricLootTableProvider.html)
pub enum SimpleFabricLootTableProvider {}
unsafe impl ::java_spaghetti::ReferenceType for SimpleFabricLootTableProvider {}
unsafe impl ::java_spaghetti::JniType for SimpleFabricLootTableProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/provider/SimpleFabricLootTableProvider")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FabricLootTableProvider>
    for SimpleFabricLootTableProvider
{
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for SimpleFabricLootTableProvider
{
}
impl SimpleFabricLootTableProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/datagen/v1/provider/SimpleFabricLootTableProvider")) . as_global () }) . as_raw ()
    }
    ///[method_10321](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/provider/SimpleFabricLootTableProvider.html#method_10321())
    pub fn method_10321<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"method_10321",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
