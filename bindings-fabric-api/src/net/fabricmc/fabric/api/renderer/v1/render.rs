///interface [BlockVertexConsumerProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/render/BlockVertexConsumerProvider.html)
pub enum BlockVertexConsumerProvider {}
unsafe impl ::java_spaghetti::ReferenceType for BlockVertexConsumerProvider {}
unsafe impl ::java_spaghetti::JniType for BlockVertexConsumerProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/render/BlockVertexConsumerProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for BlockVertexConsumerProvider
{
}
impl BlockVertexConsumerProvider {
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
                        c"net/fabricmc/fabric/api/renderer/v1/render/BlockVertexConsumerProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricBlockModelRenderer](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/render/FabricBlockModelRenderer.html)
pub enum FabricBlockModelRenderer {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlockModelRenderer {}
unsafe impl ::java_spaghetti::JniType for FabricBlockModelRenderer {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/render/FabricBlockModelRenderer")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricBlockModelRenderer
{
}
impl FabricBlockModelRenderer {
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
                        c"net/fabricmc/fabric/api/renderer/v1/render/FabricBlockModelRenderer",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricBlockRenderManager](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/render/FabricBlockRenderManager.html)
pub enum FabricBlockRenderManager {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlockRenderManager {}
unsafe impl ::java_spaghetti::JniType for FabricBlockRenderManager {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/render/FabricBlockRenderManager")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricBlockRenderManager
{
}
impl FabricBlockRenderManager {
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
                        c"net/fabricmc/fabric/api/renderer/v1/render/FabricBlockRenderManager",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricLayerRenderState](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/render/FabricLayerRenderState.html)
pub enum FabricLayerRenderState {}
unsafe impl ::java_spaghetti::ReferenceType for FabricLayerRenderState {}
unsafe impl ::java_spaghetti::JniType for FabricLayerRenderState {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/render/FabricLayerRenderState")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricLayerRenderState
{
}
impl FabricLayerRenderState {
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
                        c"net/fabricmc/fabric/api/renderer/v1/render/FabricLayerRenderState",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[emitter](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/render/FabricLayerRenderState.html#emitter())
    pub fn emitter<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::mesh::QuadEmitter>>,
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
                        c"emitter",
                        c"()Lnet/fabricmc/fabric/api/renderer/v1/mesh/QuadEmitter;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [FabricRenderCommandQueue](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/render/FabricRenderCommandQueue.html)
pub enum FabricRenderCommandQueue {}
unsafe impl ::java_spaghetti::ReferenceType for FabricRenderCommandQueue {}
unsafe impl ::java_spaghetti::JniType for FabricRenderCommandQueue {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/render/FabricRenderCommandQueue")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricRenderCommandQueue
{
}
impl FabricRenderCommandQueue {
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
                        c"net/fabricmc/fabric/api/renderer/v1/render/FabricRenderCommandQueue",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [RenderLayerHelper](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/render/RenderLayerHelper.html)
pub enum RenderLayerHelper {}
unsafe impl ::java_spaghetti::ReferenceType for RenderLayerHelper {}
unsafe impl ::java_spaghetti::JniType for RenderLayerHelper {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/render/RenderLayerHelper")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for RenderLayerHelper
{
}
impl RenderLayerHelper {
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
                        c"net/fabricmc/fabric/api/renderer/v1/render/RenderLayerHelper",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [RenderLayerHelper.1](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/render/RenderLayerHelper.1.html)
enum RenderLayerHelper__1 {}
unsafe impl ::java_spaghetti::ReferenceType for RenderLayerHelper__1 {}
unsafe impl ::java_spaghetti::JniType for RenderLayerHelper__1 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/render/RenderLayerHelper$1")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for RenderLayerHelper__1
{
}
impl RenderLayerHelper__1 {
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
                        c"net/fabricmc/fabric/api/renderer/v1/render/RenderLayerHelper$1",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
