///final class [AttachmentRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry.html)
pub enum AttachmentRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for AttachmentRegistry {}
unsafe impl ::java_spaghetti::JniType for AttachmentRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for AttachmentRegistry
{
}
impl AttachmentRegistry {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[builder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry.html#builder())
    #[deprecated]
    pub fn builder<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, AttachmentRegistry_Builder>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"builder",
                        c"()Lnet/fabricmc/fabric/api/attachment/v1/AttachmentRegistry$Builder;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [AttachmentRegistry.Builder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry.Builder.html)
pub enum AttachmentRegistry_Builder {}
unsafe impl ::java_spaghetti::ReferenceType for AttachmentRegistry_Builder {}
unsafe impl ::java_spaghetti::JniType for AttachmentRegistry_Builder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry$Builder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for AttachmentRegistry_Builder
{
}
impl AttachmentRegistry_Builder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry$Builder",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[copyOnDeath](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentRegistry.Builder.html#copyOnDeath())
    pub fn copyOnDeath<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, AttachmentRegistry_Builder>>,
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
                        c"copyOnDeath",
                        c"()Lnet/fabricmc/fabric/api/attachment/v1/AttachmentRegistry$Builder;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [AttachmentSyncPredicate](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentSyncPredicate.html)
pub enum AttachmentSyncPredicate {}
unsafe impl ::java_spaghetti::ReferenceType for AttachmentSyncPredicate {}
unsafe impl ::java_spaghetti::JniType for AttachmentSyncPredicate {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/attachment/v1/AttachmentSyncPredicate")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for AttachmentSyncPredicate
{
}
impl AttachmentSyncPredicate {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/attachment/v1/AttachmentSyncPredicate",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[all](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentSyncPredicate.html#all())
    pub fn all<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, AttachmentSyncPredicate>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"all",
                        c"()Lnet/fabricmc/fabric/api/attachment/v1/AttachmentSyncPredicate;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[targetOnly](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentSyncPredicate.html#targetOnly())
    pub fn targetOnly<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, AttachmentSyncPredicate>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"targetOnly",
                        c"()Lnet/fabricmc/fabric/api/attachment/v1/AttachmentSyncPredicate;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[allButTarget](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentSyncPredicate.html#allButTarget())
    pub fn allButTarget<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, AttachmentSyncPredicate>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
                        c"allButTarget",
                        c"()Lnet/fabricmc/fabric/api/attachment/v1/AttachmentSyncPredicate;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [AttachmentTarget](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html)
pub enum AttachmentTarget {}
unsafe impl ::java_spaghetti::ReferenceType for AttachmentTarget {}
unsafe impl ::java_spaghetti::JniType for AttachmentTarget {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/attachment/v1/AttachmentTarget")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for AttachmentTarget
{
}
impl AttachmentTarget {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/attachment/v1/AttachmentTarget"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getAttached](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#getAttached(net.fabricmc.fabric.api.attachment.v1.AttachmentType))
    pub fn getAttached<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<AttachmentType>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::java::lang::Object,
            >,
        >,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"getAttached" , c"(Lnet/fabricmc/fabric/api/attachment/v1/AttachmentType;)Ljava/lang/Object;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getAttachedOrThrow](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#getAttachedOrThrow(net.fabricmc.fabric.api.attachment.v1.AttachmentType))
    pub fn getAttachedOrThrow<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<AttachmentType>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::java::lang::Object,
            >,
        >,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"getAttachedOrThrow" , c"(Lnet/fabricmc/fabric/api/attachment/v1/AttachmentType;)Ljava/lang/Object;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getAttachedOrSet](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#getAttachedOrSet(net.fabricmc.fabric.api.attachment.v1.AttachmentType,java.lang.Object))
    pub fn getAttachedOrSet<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<AttachmentType>,
        arg1: impl ::java_spaghetti::AsArg<super::super::super::super::super::super::java::lang::Object>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::java::lang::Object,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"getAttachedOrSet" , c"(Lnet/fabricmc/fabric/api/attachment/v1/AttachmentType;Ljava/lang/Object;)Ljava/lang/Object;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getAttachedOrCreate](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#getAttachedOrCreate(net.fabricmc.fabric.api.attachment.v1.AttachmentType))
    pub fn getAttachedOrCreate_AttachmentType<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<AttachmentType>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::java::lang::Object,
            >,
        >,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"getAttachedOrCreate" , c"(Lnet/fabricmc/fabric/api/attachment/v1/AttachmentType;)Ljava/lang/Object;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getAttachedOrElse](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#getAttachedOrElse(net.fabricmc.fabric.api.attachment.v1.AttachmentType,java.lang.Object))
    pub fn getAttachedOrElse<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<AttachmentType>,
        arg1: impl ::java_spaghetti::AsArg<super::super::super::super::super::super::java::lang::Object>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::java::lang::Object,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"getAttachedOrElse" , c"(Lnet/fabricmc/fabric/api/attachment/v1/AttachmentType;Ljava/lang/Object;)Ljava/lang/Object;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[setAttached](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#setAttached(net.fabricmc.fabric.api.attachment.v1.AttachmentType,java.lang.Object))
    pub fn setAttached<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<AttachmentType>,
        arg1: impl ::java_spaghetti::AsArg<super::super::super::super::super::super::java::lang::Object>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::java::lang::Object,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::java::lang::Throwable,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"setAttached" , c"(Lnet/fabricmc/fabric/api/attachment/v1/AttachmentType;Ljava/lang/Object;)Ljava/lang/Object;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[hasAttached](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#hasAttached(net.fabricmc.fabric.api.attachment.v1.AttachmentType))
    pub fn hasAttached<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<AttachmentType>,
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
                        c"hasAttached",
                        c"(Lnet/fabricmc/fabric/api/attachment/v1/AttachmentType;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[removeAttached](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#removeAttached(net.fabricmc.fabric.api.attachment.v1.AttachmentType))
    pub fn removeAttached<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<AttachmentType>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::java::lang::Object,
            >,
        >,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"removeAttached" , c"(Lnet/fabricmc/fabric/api/attachment/v1/AttachmentType;)Ljava/lang/Object;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[onAttachedSet](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#onAttachedSet(net.fabricmc.fabric.api.attachment.v1.AttachmentType))
    pub fn onAttachedSet<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<AttachmentType>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::super::event::Event>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"onAttachedSet" , c"(Lnet/fabricmc/fabric/api/attachment/v1/AttachmentType;)Lnet/fabricmc/fabric/api/event/Event;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///public static final [NBT_ATTACHMENT_KEY](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.html#NBT_ATTACHMENT_KEY)
    pub const NBT_ATTACHMENT_KEY: &'static str = "fabric:attachments";
}
///interface [AttachmentTarget.OnAttachedSet](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.OnAttachedSet.html)
pub enum AttachmentTarget_OnAttachedSet {}
unsafe impl ::java_spaghetti::ReferenceType for AttachmentTarget_OnAttachedSet {}
unsafe impl ::java_spaghetti::JniType for AttachmentTarget_OnAttachedSet {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/attachment/v1/AttachmentTarget$OnAttachedSet")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for AttachmentTarget_OnAttachedSet
{
}
impl AttachmentTarget_OnAttachedSet {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/attachment/v1/AttachmentTarget$OnAttachedSet",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[onAttachedSet](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentTarget.OnAttachedSet.html#onAttachedSet(java.lang.Object,java.lang.Object))
    pub fn onAttachedSet<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::super::super::super::super::super::java::lang::Object>,
        arg1: impl ::java_spaghetti::AsArg<super::super::super::super::super::super::java::lang::Object>,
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
                        c"onAttachedSet",
                        c"(Ljava/lang/Object;Ljava/lang/Object;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [AttachmentType](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentType.html)
pub enum AttachmentType {}
unsafe impl ::java_spaghetti::ReferenceType for AttachmentType {}
unsafe impl ::java_spaghetti::JniType for AttachmentType {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/attachment/v1/AttachmentType")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<super::super::super::super::super::super::java::lang::Object>
    for AttachmentType
{
}
impl AttachmentType {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/attachment/v1/AttachmentType"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[isPersistent](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentType.html#isPersistent())
    pub fn isPersistent<'env>(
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
                        c"isPersistent",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[isSynced](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentType.html#isSynced())
    pub fn isSynced<'env>(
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
                        c"isSynced",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[copyOnDeath](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/attachment/v1/AttachmentType.html#copyOnDeath())
    pub fn copyOnDeath<'env>(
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
                        c"copyOnDeath",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
