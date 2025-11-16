///interface [ResourceCondition](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition.html)
pub enum ResourceCondition {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceCondition {}
unsafe impl ::java_spaghetti::JniType for ResourceCondition {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ResourceCondition
{
}
impl ResourceCondition {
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
                        c"net/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getType](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition.html#getType())
    pub fn getType<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ResourceConditionType>>,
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
                        c"getType",
                        c"()Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceConditionType;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ResourceConditionType](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditionType.html)
pub enum ResourceConditionType {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceConditionType {}
unsafe impl ::java_spaghetti::JniType for ResourceConditionType {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditionType")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ResourceConditionType
{
}
impl ResourceConditionType {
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
                        c"net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditionType",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [ResourceConditionType.1](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditionType.1.html)
enum ResourceConditionType__1 {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceConditionType__1 {}
unsafe impl ::java_spaghetti::JniType for ResourceConditionType__1 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditionType$1")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<ResourceConditionType> for ResourceConditionType__1 {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ResourceConditionType__1
{
}
impl ResourceConditionType__1 {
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
                        c"net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditionType$1",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ResourceConditions](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html)
pub enum ResourceConditions {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceConditions {}
unsafe impl ::java_spaghetti::JniType for ResourceConditions {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ResourceConditions
{
}
impl ResourceConditions {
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
                        c"net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[register](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html#register(net.fabricmc.fabric.api.resource.conditions.v1.ResourceConditionType))
    pub fn register<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<ResourceConditionType>,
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
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"register" , c"(Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceConditionType;)V"))) . as_raw () ;
            __jni_env.call_static_void_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[alwaysTrue](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html#alwaysTrue())
    pub fn alwaysTrue<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ResourceCondition>>,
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
                        c"alwaysTrue",
                        c"()Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[not](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html#not(net.fabricmc.fabric.api.resource.conditions.v1.ResourceCondition))
    pub fn not<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<ResourceCondition>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ResourceCondition>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"not" , c"(Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;)Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[and](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html#and(net.fabricmc.fabric.api.resource.conditions.v1.ResourceCondition...))
    pub fn and<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<
            ::java_spaghetti::ObjectArray<
                ResourceCondition,
                super::super::super::super::super::super::super::java::lang::Throwable,
            >,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ResourceCondition>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"and" , c"([Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;)Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[or](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html#or(net.fabricmc.fabric.api.resource.conditions.v1.ResourceCondition...))
    pub fn or<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<
            ::java_spaghetti::ObjectArray<
                ResourceCondition,
                super::super::super::super::super::super::super::java::lang::Throwable,
            >,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ResourceCondition>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"or" , c"([Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;)Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[allModsLoaded](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html#allModsLoaded(java.lang.String...))
    pub fn allModsLoaded<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<
            ::java_spaghetti::ObjectArray<
                super::super::super::super::super::super::super::java::lang::String,
                super::super::super::super::super::super::super::java::lang::Throwable,
            >,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ResourceCondition>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"allModsLoaded" , c"([Ljava/lang/String;)Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[anyModsLoaded](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html#anyModsLoaded(java.lang.String...))
    pub fn anyModsLoaded<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<
            ::java_spaghetti::ObjectArray<
                super::super::super::super::super::super::super::java::lang::String,
                super::super::super::super::super::super::super::java::lang::Throwable,
            >,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ResourceCondition>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"anyModsLoaded" , c"([Ljava/lang/String;)Lnet/fabricmc/fabric/api/resource/conditions/v1/ResourceCondition;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///public static final [CONDITIONS_KEY](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html#CONDITIONS_KEY)
    pub const CONDITIONS_KEY: &'static str = "fabric:load_conditions";
    ///public static final [OVERLAYS_KEY](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/conditions/v1/ResourceConditions.html#OVERLAYS_KEY)
    pub const OVERLAYS_KEY: &'static str = "fabric:overlays";
}
