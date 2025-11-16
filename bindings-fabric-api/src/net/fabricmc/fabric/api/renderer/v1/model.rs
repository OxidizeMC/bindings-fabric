///interface [FabricBlockModelPart](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/FabricBlockModelPart.html)
pub enum FabricBlockModelPart {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlockModelPart {}
unsafe impl ::java_spaghetti::JniType for FabricBlockModelPart {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/FabricBlockModelPart")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricBlockModelPart
{
}
impl FabricBlockModelPart {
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
                        c"net/fabricmc/fabric/api/renderer/v1/model/FabricBlockModelPart",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricBlockModels](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/FabricBlockModels.html)
pub enum FabricBlockModels {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlockModels {}
unsafe impl ::java_spaghetti::JniType for FabricBlockModels {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/FabricBlockModels")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricBlockModels
{
}
impl FabricBlockModels {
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
                        c"net/fabricmc/fabric/api/renderer/v1/model/FabricBlockModels",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [FabricBlockStateModel](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/FabricBlockStateModel.html)
pub enum FabricBlockStateModel {}
unsafe impl ::java_spaghetti::ReferenceType for FabricBlockStateModel {}
unsafe impl ::java_spaghetti::JniType for FabricBlockStateModel {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/FabricBlockStateModel")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricBlockStateModel
{
}
impl FabricBlockStateModel {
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
                        c"net/fabricmc/fabric/api/renderer/v1/model/FabricBlockStateModel",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [MeshBakedGeometry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/MeshBakedGeometry.html)
pub enum MeshBakedGeometry {}
unsafe impl ::java_spaghetti::ReferenceType for MeshBakedGeometry {}
unsafe impl ::java_spaghetti::JniType for MeshBakedGeometry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/MeshBakedGeometry")
    }
}
impl MeshBakedGeometry {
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
                        c"net/fabricmc/fabric/api/renderer/v1/model/MeshBakedGeometry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[MeshBakedGeometry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/MeshBakedGeometry.html#MeshBakedGeometry(net.fabricmc.fabric.api.renderer.v1.mesh.Mesh))
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::mesh::Mesh>,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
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
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"(Lnet/fabricmc/fabric/api/renderer/v1/mesh/Mesh;)V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getMesh](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/MeshBakedGeometry.html#getMesh())
    pub fn getMesh<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::mesh::Mesh>>,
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
                        c"getMesh",
                        c"()Lnet/fabricmc/fabric/api/renderer/v1/mesh/Mesh;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [ModelBakeSettingsHelper](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper.html)
pub enum ModelBakeSettingsHelper {}
unsafe impl ::java_spaghetti::ReferenceType for ModelBakeSettingsHelper {}
unsafe impl ::java_spaghetti::JniType for ModelBakeSettingsHelper {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ModelBakeSettingsHelper
{
}
impl ModelBakeSettingsHelper {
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
                        c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [ModelBakeSettingsHelper.1](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper.1.html)
enum ModelBakeSettingsHelper__1 {}
unsafe impl ::java_spaghetti::ReferenceType for ModelBakeSettingsHelper__1 {}
unsafe impl ::java_spaghetti::JniType for ModelBakeSettingsHelper__1 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper$1")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ModelBakeSettingsHelper__1
{
}
impl ModelBakeSettingsHelper__1 {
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
                        c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper$1",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [ModelBakeSettingsHelper.2](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper.2.html)
enum ModelBakeSettingsHelper__2 {}
unsafe impl ::java_spaghetti::ReferenceType for ModelBakeSettingsHelper__2 {}
unsafe impl ::java_spaghetti::JniType for ModelBakeSettingsHelper__2 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper$2")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ModelBakeSettingsHelper__2
{
}
impl ModelBakeSettingsHelper__2 {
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
                        c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper$2",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [ModelBakeSettingsHelper.3](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper.3.html)
enum ModelBakeSettingsHelper__3 {}
unsafe impl ::java_spaghetti::ReferenceType for ModelBakeSettingsHelper__3 {}
unsafe impl ::java_spaghetti::JniType for ModelBakeSettingsHelper__3 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper$3")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ModelBakeSettingsHelper__3
{
}
impl ModelBakeSettingsHelper__3 {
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
                        c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper$3",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///class [ModelBakeSettingsHelper.4](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper.4.html)
enum ModelBakeSettingsHelper__4 {}
unsafe impl ::java_spaghetti::ReferenceType for ModelBakeSettingsHelper__4 {}
unsafe impl ::java_spaghetti::JniType for ModelBakeSettingsHelper__4 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper$4")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ModelBakeSettingsHelper__4
{
}
impl ModelBakeSettingsHelper__4 {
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
                        c"net/fabricmc/fabric/api/renderer/v1/model/ModelBakeSettingsHelper$4",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///final class [ModelHelper](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/ModelHelper.html)
pub enum ModelHelper {}
unsafe impl ::java_spaghetti::ReferenceType for ModelHelper {}
unsafe impl ::java_spaghetti::JniType for ModelHelper {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/ModelHelper")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ModelHelper
{
}
impl ModelHelper {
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
                        .require_class(c"net/fabricmc/fabric/api/renderer/v1/model/ModelHelper"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///public static final [NULL_FACE_ID](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/ModelHelper.html#NULL_FACE_ID)
    pub const NULL_FACE_ID: i32 = 6;
}
///interface [SpriteFinder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/model/SpriteFinder.html)
pub enum SpriteFinder {}
unsafe impl ::java_spaghetti::ReferenceType for SpriteFinder {}
unsafe impl ::java_spaghetti::JniType for SpriteFinder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/model/SpriteFinder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for SpriteFinder
{
}
impl SpriteFinder {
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
                        .require_class(c"net/fabricmc/fabric/api/renderer/v1/model/SpriteFinder"),
                )
                .as_global()
            })
            .as_raw()
    }
}
