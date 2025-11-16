///interface [FabricBlockLootTableGenerator](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/loot/FabricBlockLootTableGenerator.html)
pub enum FabricBlockLootTableGenerator {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlockLootTableGenerator {}
unsafe impl ::java_spaghetti::JniType for FabricBlockLootTableGenerator {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/loot/FabricBlockLootTableGenerator")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricBlockLootTableGenerator
{
}
impl FabricBlockLootTableGenerator {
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
                        c"net/fabricmc/fabric/api/datagen/v1/loot/FabricBlockLootTableGenerator",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricEntityLootTableGenerator](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/datagen/v1/loot/FabricEntityLootTableGenerator.html)
pub enum FabricEntityLootTableGenerator {}
unsafe impl ::java_spaghetti::ReferenceType for FabricEntityLootTableGenerator {}
unsafe impl ::java_spaghetti::JniType for FabricEntityLootTableGenerator {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/datagen/v1/loot/FabricEntityLootTableGenerator")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricEntityLootTableGenerator
{
}
impl FabricEntityLootTableGenerator {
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
                        c"net/fabricmc/fabric/api/datagen/v1/loot/FabricEntityLootTableGenerator",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
