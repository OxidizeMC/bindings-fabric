///final class [BlockFunctionalityTags](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/block/v1/BlockFunctionalityTags.html)
pub enum BlockFunctionalityTags {}
unsafe impl ::java_spaghetti::ReferenceType for BlockFunctionalityTags {}
unsafe impl ::java_spaghetti::JniType for BlockFunctionalityTags {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/block/v1/BlockFunctionalityTags")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for BlockFunctionalityTags
{
}
impl BlockFunctionalityTags {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/block/v1/BlockFunctionalityTags"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricBlock](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/block/v1/FabricBlock.html)
pub enum FabricBlock {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlock {}
unsafe impl ::java_spaghetti::JniType for FabricBlock {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/block/v1/FabricBlock")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricBlock
{
}
impl FabricBlock {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/block/v1/FabricBlock"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricBlockState](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/block/v1/FabricBlockState.html)
pub enum FabricBlockState {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlockState {}
unsafe impl ::java_spaghetti::JniType for FabricBlockState {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/block/v1/FabricBlockState")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricBlockState
{
}
impl FabricBlockState {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/block/v1/FabricBlockState"),
                )
                .as_global()
            })
            .as_raw()
    }
}
