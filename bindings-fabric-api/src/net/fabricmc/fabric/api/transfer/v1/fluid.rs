pub mod base;
///final class [CauldronFluidContent](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/CauldronFluidContent.html)
pub enum CauldronFluidContent {}
unsafe impl ::java_spaghetti::ReferenceType for CauldronFluidContent {}
unsafe impl ::java_spaghetti::JniType for CauldronFluidContent {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/CauldronFluidContent")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for CauldronFluidContent
{
}
impl CauldronFluidContent {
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
                        c"net/fabricmc/fabric/api/transfer/v1/fluid/CauldronFluidContent",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public final [amountPerLevel](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/CauldronFluidContent.html#amountPerLevel)
    pub fn amountPerLevel<'env>(self: &::java_spaghetti::Ref<'env, Self>) -> i64 {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_env = self.env();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_field(
                        __jni_class,
                        c"amountPerLevel",
                        c"J",
                    ))
                })
                .as_raw();
            __jni_env.get_long_field(self.as_raw(), __jni_field)
        }
    }
    ///**get** public final [maxLevel](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/CauldronFluidContent.html#maxLevel)
    pub fn maxLevel<'env>(self: &::java_spaghetti::Ref<'env, Self>) -> i32 {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_env = self.env();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_field(
                        __jni_class,
                        c"maxLevel",
                        c"I",
                    ))
                })
                .as_raw();
            __jni_env.get_int_field(self.as_raw(), __jni_field)
        }
    }
}
///final class [FluidConstants](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html)
pub enum FluidConstants {}
unsafe impl ::java_spaghetti::ReferenceType for FluidConstants {}
unsafe impl ::java_spaghetti::JniType for FluidConstants {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidConstants
{
}
impl FluidConstants {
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
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[fromBucketFraction](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#fromBucketFraction(long,long))
    pub fn fromBucketFraction<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: i64,
        arg1: i64,
    ) -> ::std::result::Result<
        i64,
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
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"fromBucketFraction",
                        c"(JJ)J",
                    ))
                })
                .as_raw();
            __jni_env.call_static_long_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///public static final [BUCKET](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#BUCKET)
    pub const BUCKET: i64 = 81000;
    ///public static final [BOTTLE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#BOTTLE)
    pub const BOTTLE: i64 = 27000;
    ///public static final [BOWL](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#BOWL)
    pub const BOWL: i64 = 27000;
    ///public static final [BLOCK](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#BLOCK)
    pub const BLOCK: i64 = 81000;
    ///public static final [INGOT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#INGOT)
    pub const INGOT: i64 = 9000;
    ///public static final [NUGGET](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#NUGGET)
    pub const NUGGET: i64 = 1000;
    ///public static final [DROPLET](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#DROPLET)
    pub const DROPLET: i64 = 1;
    ///public static final [WATER_TEMPERATURE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#WATER_TEMPERATURE)
    pub const WATER_TEMPERATURE: i32 = 300;
    ///public static final [LAVA_TEMPERATURE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#LAVA_TEMPERATURE)
    pub const LAVA_TEMPERATURE: i32 = 1300;
    ///public static final [WATER_VISCOSITY](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#WATER_VISCOSITY)
    pub const WATER_VISCOSITY: i32 = 1000;
    ///public static final [LAVA_VISCOSITY](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#LAVA_VISCOSITY)
    pub const LAVA_VISCOSITY: i32 = 6000;
    ///public static final [LAVA_VISCOSITY_NETHER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#LAVA_VISCOSITY_NETHER)
    pub const LAVA_VISCOSITY_NETHER: i32 = 2000;
    ///public static final [VISCOSITY_RATIO](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidConstants.html#VISCOSITY_RATIO)
    pub const VISCOSITY_RATIO: i32 = 200;
}
///final class [FluidStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage.html)
pub enum FluidStorage {}
unsafe impl ::java_spaghetti::ReferenceType for FluidStorage {}
unsafe impl ::java_spaghetti::JniType for FluidStorage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidStorage
{
}
impl FluidStorage {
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
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [SIDED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage.html#SIDED)
    pub fn SIDED<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::lookup::v1::block::BlockApiLookup>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"SIDED",
                        c"Lnet/fabricmc/fabric/api/lookup/v1/block/BlockApiLookup;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ITEM](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage.html#ITEM)
    pub fn ITEM<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<
        ::java_spaghetti::Local<'env, super::super::super::lookup::v1::item::ItemApiLookup>,
    > {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"ITEM",
                        c"Lnet/fabricmc/fabric/api/lookup/v1/item/ItemApiLookup;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [GENERAL_COMBINED_PROVIDER](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage.html#GENERAL_COMBINED_PROVIDER)
    pub fn GENERAL_COMBINED_PROVIDER<'env>(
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
                        c"GENERAL_COMBINED_PROVIDER",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///final class [FluidStorageUtil](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorageUtil.html)
pub enum FluidStorageUtil {}
unsafe impl ::java_spaghetti::ReferenceType for FluidStorageUtil {}
unsafe impl ::java_spaghetti::JniType for FluidStorageUtil {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorageUtil")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidStorageUtil
{
}
impl FluidStorageUtil {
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
                        c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorageUtil",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FluidStorage.CombinedItemApiProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage.CombinedItemApiProvider.html)
pub enum FluidStorage_CombinedItemApiProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FluidStorage_CombinedItemApiProvider {}
unsafe impl ::java_spaghetti::JniType for FluidStorage_CombinedItemApiProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage$CombinedItemApiProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidStorage_CombinedItemApiProvider
{
}
impl FluidStorage_CombinedItemApiProvider {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage$CombinedItemApiProvider")) . as_global () }) . as_raw ()
    }
    ///[find](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidStorage.CombinedItemApiProvider.html#find(net.fabricmc.fabric.api.transfer.v1.context.ContainerItemContext))
    pub fn find<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::context::ContainerItemContext>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::storage::Storage>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"find" , c"(Lnet/fabricmc/fabric/api/transfer/v1/context/ContainerItemContext;)Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [FluidVariant](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant.html)
pub enum FluidVariant {}
unsafe impl ::java_spaghetti::ReferenceType for FluidVariant {}
unsafe impl ::java_spaghetti::JniType for FluidVariant {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::storage::TransferVariant> for FluidVariant {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidVariant
{
}
impl FluidVariant {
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
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[blank](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant.html#blank())
    pub fn blank<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, FluidVariant>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::java::lang::Throwable,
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
                        c"blank",
                        c"()Lnet/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [FluidVariantAttributeHandler](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributeHandler.html)
pub enum FluidVariantAttributeHandler {}
unsafe impl ::java_spaghetti::ReferenceType for FluidVariantAttributeHandler {}
unsafe impl ::java_spaghetti::JniType for FluidVariantAttributeHandler {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributeHandler")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidVariantAttributeHandler
{
}
impl FluidVariantAttributeHandler {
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
                        c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributeHandler",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getLuminance](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributeHandler.html#getLuminance(net.fabricmc.fabric.api.transfer.v1.fluid.FluidVariant))
    pub fn getLuminance<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<FluidVariant>,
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
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"getLuminance",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant;)I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getTemperature](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributeHandler.html#getTemperature(net.fabricmc.fabric.api.transfer.v1.fluid.FluidVariant))
    pub fn getTemperature<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<FluidVariant>,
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
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"getTemperature",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant;)I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[isLighterThanAir](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributeHandler.html#isLighterThanAir(net.fabricmc.fabric.api.transfer.v1.fluid.FluidVariant))
    pub fn isLighterThanAir<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<FluidVariant>,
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
                        c"isLighterThanAir",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [FluidVariantAttributes](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes.html)
pub enum FluidVariantAttributes {}
unsafe impl ::java_spaghetti::ReferenceType for FluidVariantAttributes {}
unsafe impl ::java_spaghetti::JniType for FluidVariantAttributes {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidVariantAttributes
{
}
impl FluidVariantAttributes {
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
                        c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[enableColoredVanillaFluidNames](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes.html#enableColoredVanillaFluidNames())
    pub fn enableColoredVanillaFluidNames<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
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
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"enableColoredVanillaFluidNames",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.call_static_void_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getLuminance](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes.html#getLuminance(net.fabricmc.fabric.api.transfer.v1.fluid.FluidVariant))
    pub fn getLuminance<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<FluidVariant>,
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
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"getLuminance",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant;)I",
                    ))
                })
                .as_raw();
            __jni_env.call_static_int_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getTemperature](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes.html#getTemperature(net.fabricmc.fabric.api.transfer.v1.fluid.FluidVariant))
    pub fn getTemperature<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<FluidVariant>,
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
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"getTemperature",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant;)I",
                    ))
                })
                .as_raw();
            __jni_env.call_static_int_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[isLighterThanAir](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes.html#isLighterThanAir(net.fabricmc.fabric.api.transfer.v1.fluid.FluidVariant))
    pub fn isLighterThanAir<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<FluidVariant>,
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
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"isLighterThanAir",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_static_boolean_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FluidVariantAttributes.1](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes.1.html)
enum FluidVariantAttributes__1 {}
unsafe impl ::java_spaghetti::ReferenceType for FluidVariantAttributes__1 {}
unsafe impl ::java_spaghetti::JniType for FluidVariantAttributes__1 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes$1")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FluidVariantAttributeHandler>
    for FluidVariantAttributes__1
{
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidVariantAttributes__1
{
}
impl FluidVariantAttributes__1 {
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
                        c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes$1",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [FluidVariantAttributes.2](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes.2.html)
enum FluidVariantAttributes__2 {}
unsafe impl ::java_spaghetti::ReferenceType for FluidVariantAttributes__2 {}
unsafe impl ::java_spaghetti::JniType for FluidVariantAttributes__2 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes$2")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FluidVariantAttributeHandler>
    for FluidVariantAttributes__2
{
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidVariantAttributes__2
{
}
impl FluidVariantAttributes__2 {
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
                        c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes$2",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [FluidVariantAttributes.3](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes.3.html)
enum FluidVariantAttributes__3 {}
unsafe impl ::java_spaghetti::ReferenceType for FluidVariantAttributes__3 {}
unsafe impl ::java_spaghetti::JniType for FluidVariantAttributes__3 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes$3")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FluidVariantAttributeHandler>
    for FluidVariantAttributes__3
{
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FluidVariantAttributes__3
{
}
impl FluidVariantAttributes__3 {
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
                        c"net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes$3",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getTemperature](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/fluid/FluidVariantAttributes.3.html#getTemperature(net.fabricmc.fabric.api.transfer.v1.fluid.FluidVariant))
    pub fn getTemperature<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<FluidVariant>,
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
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"getTemperature",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/fluid/FluidVariant;)I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
