///final class [BlockSetTypeBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder.html)
pub enum BlockSetTypeBuilder {}
unsafe impl ::java_spaghetti::ReferenceType for BlockSetTypeBuilder {}
unsafe impl ::java_spaghetti::JniType for BlockSetTypeBuilder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::super::java::lang::Object,
    > for BlockSetTypeBuilder
{
}
impl BlockSetTypeBuilder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[BlockSetTypeBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder.html#BlockSetTypeBuilder())
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[openableByHand](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder.html#openableByHand(boolean))
    pub fn openableByHand<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: bool,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, BlockSetTypeBuilder>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"openableByHand" , c"(Z)Lnet/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[openableByWindCharge](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder.html#openableByWindCharge(boolean))
    pub fn openableByWindCharge<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: bool,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, BlockSetTypeBuilder>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"openableByWindCharge" , c"(Z)Lnet/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[buttonActivatedByArrows](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder.html#buttonActivatedByArrows(boolean))
    pub fn buttonActivatedByArrows<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: bool,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, BlockSetTypeBuilder>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"buttonActivatedByArrows" , c"(Z)Lnet/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[copyOf](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder.html#copyOf(net.fabricmc.fabric.api.object.builder.v1.block.type.BlockSetTypeBuilder))
    pub fn copyOf_BlockSetTypeBuilder<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<BlockSetTypeBuilder>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, BlockSetTypeBuilder>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"copyOf" , c"(Lnet/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder;)Lnet/fabricmc/fabric/api/object/builder/v1/block/type/BlockSetTypeBuilder;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [WoodTypeBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/block/type/WoodTypeBuilder.html)
pub enum WoodTypeBuilder {}
unsafe impl ::java_spaghetti::ReferenceType for WoodTypeBuilder {}
unsafe impl ::java_spaghetti::JniType for WoodTypeBuilder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/object/builder/v1/block/type/WoodTypeBuilder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::super::java::lang::Object,
    > for WoodTypeBuilder
{
}
impl WoodTypeBuilder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/object/builder/v1/block/type/WoodTypeBuilder",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[WoodTypeBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/block/type/WoodTypeBuilder.html#WoodTypeBuilder())
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[copyOf](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/block/type/WoodTypeBuilder.html#copyOf(net.fabricmc.fabric.api.object.builder.v1.block.type.WoodTypeBuilder))
    pub fn copyOf_WoodTypeBuilder<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<WoodTypeBuilder>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, WoodTypeBuilder>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"copyOf" , c"(Lnet/fabricmc/fabric/api/object/builder/v1/block/type/WoodTypeBuilder;)Lnet/fabricmc/fabric/api/object/builder/v1/block/type/WoodTypeBuilder;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
