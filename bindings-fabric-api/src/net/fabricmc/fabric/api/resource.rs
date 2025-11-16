pub mod conditions;
pub mod v1;
///interface [IdentifiableResourceReloadListener](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/IdentifiableResourceReloadListener.html)
#[deprecated]
pub enum IdentifiableResourceReloadListener {}
unsafe impl ::java_spaghetti::ReferenceType for IdentifiableResourceReloadListener {}
unsafe impl ::java_spaghetti::JniType for IdentifiableResourceReloadListener {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/IdentifiableResourceReloadListener")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for IdentifiableResourceReloadListener
{
}
impl IdentifiableResourceReloadListener {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/resource/IdentifiableResourceReloadListener",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getFabricDependencies](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/IdentifiableResourceReloadListener.html#getFabricDependencies())
    pub fn getFabricDependencies<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                super::super::super::super::super::java::util::Collection,
            >,
        >,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"getFabricDependencies",
                        c"()Ljava/util/Collection;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ModResourcePack](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ModResourcePack.html)
pub enum ModResourcePack {}
unsafe impl ::java_spaghetti::ReferenceType for ModResourcePack {}
unsafe impl ::java_spaghetti::JniType for ModResourcePack {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/ModResourcePack")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for ModResourcePack
{
}
impl ModResourcePack {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(c"net/fabricmc/fabric/api/resource/ModResourcePack"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[createOverlay](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ModResourcePack.html#createOverlay(java.lang.String))
    pub fn createOverlay<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::super::super::super::super::java::lang::String>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ModResourcePack>>,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"createOverlay",
                        c"(Ljava/lang/String;)Lnet/fabricmc/fabric/api/resource/ModResourcePack;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ResourceManagerHelper](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourceManagerHelper.html)
pub enum ResourceManagerHelper {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceManagerHelper {}
unsafe impl ::java_spaghetti::JniType for ResourceManagerHelper {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/ResourceManagerHelper")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for ResourceManagerHelper
{
}
impl ResourceManagerHelper {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/fabric/api/resource/ResourceManagerHelper"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[addReloadListener](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourceManagerHelper.html#addReloadListener(net.fabricmc.fabric.api.resource.IdentifiableResourceReloadListener))
    #[deprecated]
    pub fn addReloadListener<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<IdentifiableResourceReloadListener>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"addReloadListener",
                        c"(Lnet/fabricmc/fabric/api/resource/IdentifiableResourceReloadListener;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[registerReloadListener](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourceManagerHelper.html#registerReloadListener(net.fabricmc.fabric.api.resource.IdentifiableResourceReloadListener))
    #[deprecated]
    pub fn registerReloadListener_IdentifiableResourceReloadListener<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<IdentifiableResourceReloadListener>,
    ) -> ::std::result::Result<
        (),
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"registerReloadListener",
                        c"(Lnet/fabricmc/fabric/api/resource/IdentifiableResourceReloadListener;)V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///enum [ResourcePackActivationType](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourcePackActivationType.html)
pub enum ResourcePackActivationType {}
unsafe impl ::java_spaghetti::ReferenceType for ResourcePackActivationType {}
unsafe impl ::java_spaghetti::JniType for ResourcePackActivationType {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/ResourcePackActivationType")
    }
}
impl ResourcePackActivationType {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/resource/ResourcePackActivationType",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[values](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourcePackActivationType.html#values())
    pub fn values<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                ::java_spaghetti::ObjectArray<
                    ResourcePackActivationType,
                    super::super::super::super::super::java::lang::Throwable,
                >,
            >,
        >,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"values",
                        c"()[Lnet/fabricmc/fabric/api/resource/ResourcePackActivationType;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[valueOf](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourcePackActivationType.html#valueOf(java.lang.String))
    pub fn valueOf<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::super::super::super::super::java::lang::String>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, ResourcePackActivationType>>,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
    > {
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::AsJValue::as_jvalue(&arg0)];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"valueOf" , c"(Ljava/lang/String;)Lnet/fabricmc/fabric/api/resource/ResourcePackActivationType;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[isEnabledByDefault](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourcePackActivationType.html#isEnabledByDefault())
    pub fn isEnabledByDefault<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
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
                        c"isEnabledByDefault",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///**get** public static final [NORMAL](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourcePackActivationType.html#NORMAL)
    pub fn NORMAL<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, ResourcePackActivationType>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"NORMAL",
                        c"Lnet/fabricmc/fabric/api/resource/ResourcePackActivationType;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [DEFAULT_ENABLED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourcePackActivationType.html#DEFAULT_ENABLED)
    pub fn DEFAULT_ENABLED<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, ResourcePackActivationType>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"DEFAULT_ENABLED",
                        c"Lnet/fabricmc/fabric/api/resource/ResourcePackActivationType;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [ALWAYS_ENABLED](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourcePackActivationType.html#ALWAYS_ENABLED)
    pub fn ALWAYS_ENABLED<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, ResourcePackActivationType>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_static_field(
                        __jni_class,
                        c"ALWAYS_ENABLED",
                        c"Lnet/fabricmc/fabric/api/resource/ResourcePackActivationType;",
                    ))
                })
                .as_raw();
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
///final class [ResourceReloadListenerKeys](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/ResourceReloadListenerKeys.html)
#[deprecated]
pub enum ResourceReloadListenerKeys {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceReloadListenerKeys {}
unsafe impl ::java_spaghetti::JniType for ResourceReloadListenerKeys {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/ResourceReloadListenerKeys")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for ResourceReloadListenerKeys
{
}
impl ResourceReloadListenerKeys {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/resource/ResourceReloadListenerKeys",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [SimpleResourceReloadListener](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/SimpleResourceReloadListener.html)
#[deprecated]
pub enum SimpleResourceReloadListener {}
unsafe impl ::java_spaghetti::ReferenceType for SimpleResourceReloadListener {}
unsafe impl ::java_spaghetti::JniType for SimpleResourceReloadListener {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/SimpleResourceReloadListener")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<IdentifiableResourceReloadListener>
    for SimpleResourceReloadListener
{
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for SimpleResourceReloadListener
{
}
impl SimpleResourceReloadListener {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/resource/SimpleResourceReloadListener",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [SimpleSynchronousResourceReloadListener](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/resource/SimpleSynchronousResourceReloadListener.html)
#[deprecated]
pub enum SimpleSynchronousResourceReloadListener {}
unsafe impl ::java_spaghetti::ReferenceType for SimpleSynchronousResourceReloadListener {}
unsafe impl ::java_spaghetti::JniType for SimpleSynchronousResourceReloadListener {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/resource/SimpleSynchronousResourceReloadListener")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<IdentifiableResourceReloadListener>
    for SimpleSynchronousResourceReloadListener
{
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for SimpleSynchronousResourceReloadListener
{
}
impl SimpleSynchronousResourceReloadListener {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env.require_class(
                        c"net/fabricmc/fabric/api/resource/SimpleSynchronousResourceReloadListener",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
