pub mod wrapper;
///interface [BlockStateResolver](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/BlockStateResolver.html)
pub enum BlockStateResolver {}
unsafe impl ::java_spaghetti::ReferenceType for BlockStateResolver {}
unsafe impl ::java_spaghetti::JniType for BlockStateResolver {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/BlockStateResolver")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for BlockStateResolver
{
}
impl BlockStateResolver {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/BlockStateResolver",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[resolveBlockStates](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/BlockStateResolver.html#resolveBlockStates(net.fabricmc.fabric.api.client.model.loading.v1.BlockStateResolver.Context))
    pub fn resolveBlockStates<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<BlockStateResolver_Context>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"resolveBlockStates" , c"(Lnet/fabricmc/fabric/api/client/model/loading/v1/BlockStateResolver$Context;)V"))) . as_raw () ;
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [BlockStateResolver.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/BlockStateResolver.Context.html)
pub enum BlockStateResolver_Context {}
unsafe impl ::java_spaghetti::ReferenceType for BlockStateResolver_Context {}
unsafe impl ::java_spaghetti::JniType for BlockStateResolver_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/BlockStateResolver$Context")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for BlockStateResolver_Context
{
}
impl BlockStateResolver_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/BlockStateResolver$Context")) . as_global () }) . as_raw ()
    }
}
///interface [CompositeBlockStateModel](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/CompositeBlockStateModel.html)
pub enum CompositeBlockStateModel {}
unsafe impl ::java_spaghetti::ReferenceType for CompositeBlockStateModel {}
unsafe impl ::java_spaghetti::JniType for CompositeBlockStateModel {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/CompositeBlockStateModel")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for CompositeBlockStateModel
{
}
impl CompositeBlockStateModel {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/CompositeBlockStateModel",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [CompositeBlockStateModel.Unbaked](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/CompositeBlockStateModel.Unbaked.html)
pub enum CompositeBlockStateModel_Unbaked {}
unsafe impl ::java_spaghetti::ReferenceType for CompositeBlockStateModel_Unbaked {}
unsafe impl ::java_spaghetti::JniType for CompositeBlockStateModel_Unbaked {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/model/loading/v1/CompositeBlockStateModel$Unbaked",
        )
    }
}
unsafe impl ::java_spaghetti::AssignableTo<CustomUnbakedBlockStateModel>
    for CompositeBlockStateModel_Unbaked
{
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for CompositeBlockStateModel_Unbaked
{
}
impl CompositeBlockStateModel_Unbaked {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/CompositeBlockStateModel$Unbaked")) . as_global () }) . as_raw ()
    }
}
///interface [CustomUnbakedBlockStateModel](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/CustomUnbakedBlockStateModel.html)
pub enum CustomUnbakedBlockStateModel {}
unsafe impl ::java_spaghetti::ReferenceType for CustomUnbakedBlockStateModel {}
unsafe impl ::java_spaghetti::JniType for CustomUnbakedBlockStateModel {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/CustomUnbakedBlockStateModel")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for CustomUnbakedBlockStateModel
{
}
impl CustomUnbakedBlockStateModel {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/CustomUnbakedBlockStateModel")) . as_global () }) . as_raw ()
    }
}
///final class [ExtraModelKey](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ExtraModelKey.html)
pub enum ExtraModelKey {}
unsafe impl ::java_spaghetti::ReferenceType for ExtraModelKey {}
unsafe impl ::java_spaghetti::JniType for ExtraModelKey {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ExtraModelKey")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ExtraModelKey
{
}
impl ExtraModelKey {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/ExtraModelKey",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[create](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ExtraModelKey.html#create())
    pub fn create<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ExtraModelKey>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
                        c"create",
                        c"()Lnet/fabricmc/fabric/api/client/model/loading/v1/ExtraModelKey;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[toString](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ExtraModelKey.html#toString())
    pub fn toString<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::super::java::lang::String,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
}
///interface [FabricBakedModelManager](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/FabricBakedModelManager.html)
pub enum FabricBakedModelManager {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBakedModelManager {}
unsafe impl ::java_spaghetti::JniType for FabricBakedModelManager {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/FabricBakedModelManager")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FabricBakedModelManager
{
}
impl FabricBakedModelManager {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/FabricBakedModelManager",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getModel](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/FabricBakedModelManager.html#getModel(net.fabricmc.fabric.api.client.model.loading.v1.ExtraModelKey))
    pub fn getModel<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<ExtraModelKey>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"getModel" , c"(Lnet/fabricmc/fabric/api/client/model/loading/v1/ExtraModelKey;)Ljava/lang/Object;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ModelLoadingPlugin](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.html)
pub enum ModelLoadingPlugin {}
unsafe impl ::java_spaghetti::ReferenceType for ModelLoadingPlugin {}
unsafe impl ::java_spaghetti::JniType for ModelLoadingPlugin {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelLoadingPlugin
{
}
impl ModelLoadingPlugin {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[register](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.html#register(net.fabricmc.fabric.api.client.model.loading.v1.ModelLoadingPlugin))
    pub fn register<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<ModelLoadingPlugin>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
                        c"register",
                        c"(Lnet/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_static_void_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[initialize](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.html#initialize(net.fabricmc.fabric.api.client.model.loading.v1.ModelLoadingPlugin.Context))
    pub fn initialize<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<ModelLoadingPlugin_Context>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"initialize" , c"(Lnet/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin$Context;)V"))) . as_raw () ;
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ModelLoadingPlugin.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.Context.html)
pub enum ModelLoadingPlugin_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ModelLoadingPlugin_Context {}
unsafe impl ::java_spaghetti::JniType for ModelLoadingPlugin_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin$Context")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelLoadingPlugin_Context
{
}
impl ModelLoadingPlugin_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin$Context")) . as_global () }) . as_raw ()
    }
    ///[addModel](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.Context.html#addModel(net.fabricmc.fabric.api.client.model.loading.v1.ExtraModelKey,net.fabricmc.fabric.api.client.model.loading.v1.UnbakedExtraModel))
    pub fn addModel<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<ExtraModelKey>,
        arg1: impl ::java_spaghetti::AsArg<UnbakedExtraModel>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"addModel" , c"(Lnet/fabricmc/fabric/api/client/model/loading/v1/ExtraModelKey;Lnet/fabricmc/fabric/api/client/model/loading/v1/UnbakedExtraModel;)V"))) . as_raw () ;
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[modifyModelOnLoad](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.Context.html#modifyModelOnLoad())
    pub fn modifyModelOnLoad<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
                        c"modifyModelOnLoad",
                        c"()Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[modifyBlockModelOnLoad](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.Context.html#modifyBlockModelOnLoad())
    pub fn modifyBlockModelOnLoad<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
                        c"modifyBlockModelOnLoad",
                        c"()Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[modifyBlockModelBeforeBake](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.Context.html#modifyBlockModelBeforeBake())
    pub fn modifyBlockModelBeforeBake<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
                        c"modifyBlockModelBeforeBake",
                        c"()Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[modifyBlockModelAfterBake](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.Context.html#modifyBlockModelAfterBake())
    pub fn modifyBlockModelAfterBake<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
                        c"modifyBlockModelAfterBake",
                        c"()Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[modifyItemModelBeforeBake](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.Context.html#modifyItemModelBeforeBake())
    pub fn modifyItemModelBeforeBake<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
                        c"modifyItemModelBeforeBake",
                        c"()Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[modifyItemModelAfterBake](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin.Context.html#modifyItemModelAfterBake())
    pub fn modifyItemModelAfterBake<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::super::event::Event>,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
                        c"modifyItemModelAfterBake",
                        c"()Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [ModelModifier](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.html)
pub enum ModelModifier {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier {}
unsafe impl ::java_spaghetti::JniType for ModelModifier {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier
{
}
impl ModelModifier {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ModelModifier.AfterBakeBlock](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.AfterBakeBlock.html)
pub enum ModelModifier_AfterBakeBlock {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_AfterBakeBlock {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_AfterBakeBlock {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$AfterBakeBlock")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_AfterBakeBlock
{
}
impl ModelModifier_AfterBakeBlock {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$AfterBakeBlock")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.AfterBakeBlock.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.AfterBakeBlock.Context.html)
pub enum ModelModifier_AfterBakeBlock_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_AfterBakeBlock_Context {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_AfterBakeBlock_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$AfterBakeBlock$Context",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_AfterBakeBlock_Context
{
}
impl ModelModifier_AfterBakeBlock_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$AfterBakeBlock$Context")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.AfterBakeItem](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.AfterBakeItem.html)
pub enum ModelModifier_AfterBakeItem {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_AfterBakeItem {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_AfterBakeItem {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$AfterBakeItem")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_AfterBakeItem
{
}
impl ModelModifier_AfterBakeItem {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$AfterBakeItem")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.AfterBakeItem.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.AfterBakeItem.Context.html)
pub enum ModelModifier_AfterBakeItem_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_AfterBakeItem_Context {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_AfterBakeItem_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$AfterBakeItem$Context",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_AfterBakeItem_Context
{
}
impl ModelModifier_AfterBakeItem_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$AfterBakeItem$Context")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.BeforeBakeBlock](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.BeforeBakeBlock.html)
pub enum ModelModifier_BeforeBakeBlock {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_BeforeBakeBlock {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_BeforeBakeBlock {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$BeforeBakeBlock")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_BeforeBakeBlock
{
}
impl ModelModifier_BeforeBakeBlock {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$BeforeBakeBlock")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.BeforeBakeBlock.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.BeforeBakeBlock.Context.html)
pub enum ModelModifier_BeforeBakeBlock_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_BeforeBakeBlock_Context {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_BeforeBakeBlock_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$BeforeBakeBlock$Context")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_BeforeBakeBlock_Context
{
}
impl ModelModifier_BeforeBakeBlock_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$BeforeBakeBlock$Context")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.BeforeBakeItem](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.BeforeBakeItem.html)
pub enum ModelModifier_BeforeBakeItem {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_BeforeBakeItem {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_BeforeBakeItem {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$BeforeBakeItem")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_BeforeBakeItem
{
}
impl ModelModifier_BeforeBakeItem {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$BeforeBakeItem")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.BeforeBakeItem.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.BeforeBakeItem.Context.html)
pub enum ModelModifier_BeforeBakeItem_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_BeforeBakeItem_Context {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_BeforeBakeItem_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$BeforeBakeItem$Context",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_BeforeBakeItem_Context
{
}
impl ModelModifier_BeforeBakeItem_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$BeforeBakeItem$Context")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.OnLoad](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.OnLoad.html)
pub enum ModelModifier_OnLoad {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_OnLoad {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_OnLoad {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$OnLoad")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_OnLoad
{
}
impl ModelModifier_OnLoad {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$OnLoad",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ModelModifier.OnLoadBlock](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.OnLoadBlock.html)
pub enum ModelModifier_OnLoadBlock {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_OnLoadBlock {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_OnLoadBlock {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$OnLoadBlock")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_OnLoadBlock
{
}
impl ModelModifier_OnLoadBlock {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$OnLoadBlock")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.OnLoadBlock.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.OnLoadBlock.Context.html)
pub enum ModelModifier_OnLoadBlock_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_OnLoadBlock_Context {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_OnLoadBlock_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$OnLoadBlock$Context",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_OnLoadBlock_Context
{
}
impl ModelModifier_OnLoadBlock_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$OnLoadBlock$Context")) . as_global () }) . as_raw ()
    }
}
///interface [ModelModifier.OnLoad.Context](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier.OnLoad.Context.html)
pub enum ModelModifier_OnLoad_Context {}
unsafe impl ::java_spaghetti::ReferenceType for ModelModifier_OnLoad_Context {}
unsafe impl ::java_spaghetti::JniType for ModelModifier_OnLoad_Context {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$OnLoad$Context")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ModelModifier_OnLoad_Context
{
}
impl ModelModifier_OnLoad_Context {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/ModelModifier$OnLoad$Context")) . as_global () }) . as_raw ()
    }
}
///interface [PreparableModelLoadingPlugin](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin.html)
pub enum PreparableModelLoadingPlugin {}
unsafe impl ::java_spaghetti::ReferenceType for PreparableModelLoadingPlugin {}
unsafe impl ::java_spaghetti::JniType for PreparableModelLoadingPlugin {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for PreparableModelLoadingPlugin
{
}
impl PreparableModelLoadingPlugin {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin")) . as_global () }) . as_raw ()
    }
    ///[register](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin.html#register(net.fabricmc.fabric.api.client.model.loading.v1.PreparableModelLoadingPlugin.DataLoader,net.fabricmc.fabric.api.client.model.loading.v1.PreparableModelLoadingPlugin))
    pub fn register<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<PreparableModelLoadingPlugin_DataLoader>,
        arg1: impl ::java_spaghetti::AsArg<PreparableModelLoadingPlugin>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"register" , c"(Lnet/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin$DataLoader;Lnet/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin;)V"))) . as_raw () ;
            __jni_env.call_static_void_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[initialize](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin.html#initialize(java.lang.Object,net.fabricmc.fabric.api.client.model.loading.v1.ModelLoadingPlugin.Context))
    pub fn initialize<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: impl ::java_spaghetti::AsArg<ModelLoadingPlugin_Context>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"initialize" , c"(Ljava/lang/Object;Lnet/fabricmc/fabric/api/client/model/loading/v1/ModelLoadingPlugin$Context;)V"))) . as_raw () ;
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [PreparableModelLoadingPlugin.DataLoader](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin.DataLoader.html)
pub enum PreparableModelLoadingPlugin_DataLoader {}
unsafe impl ::java_spaghetti::ReferenceType for PreparableModelLoadingPlugin_DataLoader {}
unsafe impl ::java_spaghetti::JniType for PreparableModelLoadingPlugin_DataLoader {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin$DataLoader")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for PreparableModelLoadingPlugin_DataLoader
{
}
impl PreparableModelLoadingPlugin_DataLoader {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin$DataLoader")) . as_global () }) . as_raw ()
    }
}
///interface [PreparableModelLoadingPlugin.Holder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin.Holder.html)
pub enum PreparableModelLoadingPlugin_Holder {}
unsafe impl ::java_spaghetti::ReferenceType for PreparableModelLoadingPlugin_Holder {}
unsafe impl ::java_spaghetti::JniType for PreparableModelLoadingPlugin_Holder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin$Holder",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for PreparableModelLoadingPlugin_Holder
{
}
impl PreparableModelLoadingPlugin_Holder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin$Holder")) . as_global () }) . as_raw ()
    }
    ///[loader](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin.Holder.html#loader())
    pub fn loader<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, PreparableModelLoadingPlugin_DataLoader>,
        >,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"loader" , c"()Lnet/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin$DataLoader;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[plugin](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin.Holder.html#plugin())
    pub fn plugin<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, PreparableModelLoadingPlugin>>,
        ::java_spaghetti::Local<
            'env,
            super::super::super::super::super::super::super::super::java::lang::Throwable,
        >,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"plugin" , c"()Lnet/fabricmc/fabric/api/client/model/loading/v1/PreparableModelLoadingPlugin;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [SimpleUnbakedExtraModel](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/SimpleUnbakedExtraModel.html)
pub enum SimpleUnbakedExtraModel {}
unsafe impl ::java_spaghetti::ReferenceType for SimpleUnbakedExtraModel {}
unsafe impl ::java_spaghetti::JniType for SimpleUnbakedExtraModel {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/SimpleUnbakedExtraModel")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<UnbakedExtraModel> for SimpleUnbakedExtraModel {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for SimpleUnbakedExtraModel
{
}
impl SimpleUnbakedExtraModel {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/SimpleUnbakedExtraModel",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [UnbakedExtraModel](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/UnbakedExtraModel.html)
pub enum UnbakedExtraModel {}
unsafe impl ::java_spaghetti::ReferenceType for UnbakedExtraModel {}
unsafe impl ::java_spaghetti::JniType for UnbakedExtraModel {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/UnbakedExtraModel")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for UnbakedExtraModel
{
}
impl UnbakedExtraModel {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/UnbakedExtraModel",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [UnbakedModelDeserializer](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/model/loading/v1/UnbakedModelDeserializer.html)
pub enum UnbakedModelDeserializer {}
unsafe impl ::java_spaghetti::ReferenceType for UnbakedModelDeserializer {}
unsafe impl ::java_spaghetti::JniType for UnbakedModelDeserializer {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/model/loading/v1/UnbakedModelDeserializer")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for UnbakedModelDeserializer
{
}
impl UnbakedModelDeserializer {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/client/model/loading/v1/UnbakedModelDeserializer",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
