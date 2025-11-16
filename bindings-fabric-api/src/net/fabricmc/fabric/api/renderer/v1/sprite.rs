///interface [FabricErrorCollectingSpriteGetter](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/sprite/FabricErrorCollectingSpriteGetter.html)
pub enum FabricErrorCollectingSpriteGetter {}
unsafe impl ::java_spaghetti::ReferenceType for FabricErrorCollectingSpriteGetter {}
unsafe impl ::java_spaghetti::JniType for FabricErrorCollectingSpriteGetter {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/sprite/FabricErrorCollectingSpriteGetter")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricErrorCollectingSpriteGetter
{
}
impl FabricErrorCollectingSpriteGetter {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/renderer/v1/sprite/FabricErrorCollectingSpriteGetter")) . as_global () }) . as_raw ()
    }
}
///interface [FabricSpriteAtlasTexture](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/sprite/FabricSpriteAtlasTexture.html)
pub enum FabricSpriteAtlasTexture {}
unsafe impl ::java_spaghetti::ReferenceType for FabricSpriteAtlasTexture {}
unsafe impl ::java_spaghetti::JniType for FabricSpriteAtlasTexture {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/sprite/FabricSpriteAtlasTexture")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricSpriteAtlasTexture
{
}
impl FabricSpriteAtlasTexture {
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
                        c"net/fabricmc/fabric/api/renderer/v1/sprite/FabricSpriteAtlasTexture",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[spriteFinder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/sprite/FabricSpriteAtlasTexture.html#spriteFinder())
    pub fn spriteFinder<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::model::SpriteFinder>>,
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
                        c"spriteFinder",
                        c"()Lnet/fabricmc/fabric/api/renderer/v1/model/SpriteFinder;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [FabricStitchResult](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/sprite/FabricStitchResult.html)
pub enum FabricStitchResult {}
unsafe impl ::java_spaghetti::ReferenceType for FabricStitchResult {}
unsafe impl ::java_spaghetti::JniType for FabricStitchResult {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/renderer/v1/sprite/FabricStitchResult")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricStitchResult
{
}
impl FabricStitchResult {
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
                        c"net/fabricmc/fabric/api/renderer/v1/sprite/FabricStitchResult",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[spriteFinder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/renderer/v1/sprite/FabricStitchResult.html#spriteFinder())
    pub fn spriteFinder<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::model::SpriteFinder>>,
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
                        c"spriteFinder",
                        c"()Lnet/fabricmc/fabric/api/renderer/v1/model/SpriteFinder;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
