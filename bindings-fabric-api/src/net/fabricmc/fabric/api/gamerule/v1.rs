pub mod rule;
///final class [CustomGameRuleCategory](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/CustomGameRuleCategory.html)
pub enum CustomGameRuleCategory {}
unsafe impl ::java_spaghetti::ReferenceType for CustomGameRuleCategory {}
unsafe impl ::java_spaghetti::JniType for CustomGameRuleCategory {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/gamerule/v1/CustomGameRuleCategory")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for CustomGameRuleCategory
{
}
impl CustomGameRuleCategory {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/gamerule/v1/CustomGameRuleCategory",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[equals](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/CustomGameRuleCategory.html#equals(java.lang.Object))
    pub fn equals<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::super::super::super::super::super::java::lang::Object>,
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
    ///[hashCode](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/CustomGameRuleCategory.html#hashCode())
    pub fn hashCode<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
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
                        c"hashCode",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [FabricGameRuleVisitor](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/FabricGameRuleVisitor.html)
pub enum FabricGameRuleVisitor {}
unsafe impl ::java_spaghetti::ReferenceType for FabricGameRuleVisitor {}
unsafe impl ::java_spaghetti::JniType for FabricGameRuleVisitor {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/gamerule/v1/FabricGameRuleVisitor")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for FabricGameRuleVisitor
{
}
impl FabricGameRuleVisitor {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/gamerule/v1/FabricGameRuleVisitor",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [GameRuleFactory](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/GameRuleFactory.html)
pub enum GameRuleFactory {}
unsafe impl ::java_spaghetti::ReferenceType for GameRuleFactory {}
unsafe impl ::java_spaghetti::JniType for GameRuleFactory {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/gamerule/v1/GameRuleFactory")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for GameRuleFactory
{
}
impl GameRuleFactory {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/gamerule/v1/GameRuleFactory"),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [GameRuleRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/GameRuleRegistry.html)
pub enum GameRuleRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for GameRuleRegistry {}
unsafe impl ::java_spaghetti::JniType for GameRuleRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/gamerule/v1/GameRuleRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for GameRuleRegistry
{
}
impl GameRuleRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/gamerule/v1/GameRuleRegistry"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[hasRegistration](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/gamerule/v1/GameRuleRegistry.html#hasRegistration(java.lang.String))
    pub fn hasRegistration<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::super::super::super::super::super::java::lang::String>,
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
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_static_method(
                        __jni_class,
                        c"hasRegistration",
                        c"(Ljava/lang/String;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_static_boolean_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
