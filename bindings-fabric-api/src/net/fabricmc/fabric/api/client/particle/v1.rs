///interface [FabricSpriteProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/particle/v1/FabricSpriteProvider.html)
pub enum FabricSpriteProvider {}
unsafe impl ::java_spaghetti::ReferenceType for FabricSpriteProvider {}
unsafe impl ::java_spaghetti::JniType for FabricSpriteProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/particle/v1/FabricSpriteProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for FabricSpriteProvider
{
}
impl FabricSpriteProvider {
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
                        c"net/fabricmc/fabric/api/client/particle/v1/FabricSpriteProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [ParticleFactoryRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/particle/v1/ParticleFactoryRegistry.html)
pub enum ParticleFactoryRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for ParticleFactoryRegistry {}
unsafe impl ::java_spaghetti::JniType for ParticleFactoryRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/particle/v1/ParticleFactoryRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ParticleFactoryRegistry
{
}
impl ParticleFactoryRegistry {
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
                        c"net/fabricmc/fabric/api/client/particle/v1/ParticleFactoryRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getInstance](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/particle/v1/ParticleFactoryRegistry.html#getInstance())
    pub fn getInstance<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ParticleFactoryRegistry>>,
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
                        c"getInstance",
                        c"()Lnet/fabricmc/fabric/api/client/particle/v1/ParticleFactoryRegistry;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ParticleFactoryRegistry.PendingParticleFactory](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/particle/v1/ParticleFactoryRegistry.PendingParticleFactory.html)
pub enum ParticleFactoryRegistry_PendingParticleFactory {}
unsafe impl ::java_spaghetti::ReferenceType for ParticleFactoryRegistry_PendingParticleFactory {}
unsafe impl ::java_spaghetti::JniType for ParticleFactoryRegistry_PendingParticleFactory {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/client/particle/v1/ParticleFactoryRegistry$PendingParticleFactory")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ParticleFactoryRegistry_PendingParticleFactory
{
}
impl ParticleFactoryRegistry_PendingParticleFactory {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/particle/v1/ParticleFactoryRegistry$PendingParticleFactory")) . as_global () }) . as_raw ()
    }
}
///final class [ParticleRenderEvents](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/particle/v1/ParticleRenderEvents.html)
pub enum ParticleRenderEvents {}
unsafe impl ::java_spaghetti::ReferenceType for ParticleRenderEvents {}
unsafe impl ::java_spaghetti::JniType for ParticleRenderEvents {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/particle/v1/ParticleRenderEvents")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ParticleRenderEvents
{
}
impl ParticleRenderEvents {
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
                        c"net/fabricmc/fabric/api/client/particle/v1/ParticleRenderEvents",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///**get** public static final [ALLOW_BLOCK_DUST_TINT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/particle/v1/ParticleRenderEvents.html#ALLOW_BLOCK_DUST_TINT)
    pub fn ALLOW_BLOCK_DUST_TINT<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::super::super::event::Event>>
    {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"ALLOW_BLOCK_DUST_TINT",
                        c"Lnet/fabricmc/fabric/api/event/Event;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///interface [ParticleRenderEvents.AllowBlockDustTint](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/particle/v1/ParticleRenderEvents.AllowBlockDustTint.html)
pub enum ParticleRenderEvents_AllowBlockDustTint {}
unsafe impl ::java_spaghetti::ReferenceType for ParticleRenderEvents_AllowBlockDustTint {}
unsafe impl ::java_spaghetti::JniType for ParticleRenderEvents_AllowBlockDustTint {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/particle/v1/ParticleRenderEvents$AllowBlockDustTint",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ParticleRenderEvents_AllowBlockDustTint
{
}
impl ParticleRenderEvents_AllowBlockDustTint {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/particle/v1/ParticleRenderEvents$AllowBlockDustTint")) . as_global () }) . as_raw ()
    }
}
///final class [ParticleRendererRegistry](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/particle/v1/ParticleRendererRegistry.html)
pub enum ParticleRendererRegistry {}
unsafe impl ::java_spaghetti::ReferenceType for ParticleRendererRegistry {}
unsafe impl ::java_spaghetti::JniType for ParticleRendererRegistry {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/particle/v1/ParticleRendererRegistry")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ParticleRendererRegistry
{
}
impl ParticleRendererRegistry {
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
                        c"net/fabricmc/fabric/api/client/particle/v1/ParticleRendererRegistry",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
