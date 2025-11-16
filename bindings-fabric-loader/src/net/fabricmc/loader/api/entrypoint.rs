///interface [EntrypointContainer](https://maven.fabricmc.net/docs/fabric-loader-0.17.3/net/fabricmc/loader/api/entrypoint/EntrypointContainer.html)
pub enum EntrypointContainer {}
unsafe impl ::java_spaghetti::ReferenceType for EntrypointContainer {}
unsafe impl ::java_spaghetti::JniType for EntrypointContainer {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/loader/api/entrypoint/EntrypointContainer")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for EntrypointContainer
{
}
impl EntrypointContainer {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/loader/api/entrypoint/EntrypointContainer"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getEntrypoint](https://maven.fabricmc.net/docs/fabric-loader-0.17.3/net/fabricmc/loader/api/entrypoint/EntrypointContainer.html#getEntrypoint())
    pub fn getEntrypoint<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Object>,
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
                        c"getEntrypoint",
                        c"()Ljava/lang/Object;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getProvider](https://maven.fabricmc.net/docs/fabric-loader-0.17.3/net/fabricmc/loader/api/entrypoint/EntrypointContainer.html#getProvider())
    pub fn getProvider<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::ModContainer>>,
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
                        c"getProvider",
                        c"()Lnet/fabricmc/loader/api/ModContainer;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getDefinition](https://maven.fabricmc.net/docs/fabric-loader-0.17.3/net/fabricmc/loader/api/entrypoint/EntrypointContainer.html#getDefinition())
    pub fn getDefinition<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::String>,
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
                        c"getDefinition",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [PreLaunchEntrypoint](https://maven.fabricmc.net/docs/fabric-loader-0.17.3/net/fabricmc/loader/api/entrypoint/PreLaunchEntrypoint.html)
pub enum PreLaunchEntrypoint {}
unsafe impl ::java_spaghetti::ReferenceType for PreLaunchEntrypoint {}
unsafe impl ::java_spaghetti::JniType for PreLaunchEntrypoint {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/loader/api/entrypoint/PreLaunchEntrypoint")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::super::super::super::super::java::lang::Object>
    for PreLaunchEntrypoint
{
}
impl PreLaunchEntrypoint {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        __CLASS
            .get_or_init(|| unsafe {
                ::java_spaghetti::Local::from_raw(
                    __jni_env,
                    __jni_env
                        .require_class(c"net/fabricmc/loader/api/entrypoint/PreLaunchEntrypoint"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[onPreLaunch](https://maven.fabricmc.net/docs/fabric-loader-0.17.3/net/fabricmc/loader/api/entrypoint/PreLaunchEntrypoint.html#onPreLaunch())
    pub fn onPreLaunch<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        (),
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
                        c"onPreLaunch",
                        c"()V",
                    ))
                })
                .as_raw();
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_github_pitchblacknights_oxidizemc_proxy_net_fabricmc_loader_api_entrypoint_PreLaunchEntrypoint_native_1onPreLaunch__J<
    'env,
>(
    __jni_env: ::java_spaghetti::Env<'env>,
    _class: *mut (),
    ptr: i64,
) -> () {
    let ptr: *const std::sync::Arc<dyn PreLaunchEntrypointProxy> =
        ::std::ptr::with_exposed_provenance(ptr as usize);
    unsafe { (*ptr).onPreLaunch(__jni_env) }
}
pub trait PreLaunchEntrypointProxy: ::std::marker::Send + ::std::marker::Sync + 'static {
    fn onPreLaunch<'env>(&self, env: ::java_spaghetti::Env<'env>) -> ();
}
#[unsafe(no_mangle)]
extern "system" fn Java_com_github_pitchblacknights_oxidizemc_proxy_net_fabricmc_loader_api_entrypoint_PreLaunchEntrypoint_native_1finalize__J(
    __jni_env: ::java_spaghetti::Env<'_>,
    _class: *mut (),
    ptr: i64,
) {
    let ptr: *mut std::sync::Arc<dyn PreLaunchEntrypointProxy> =
        ::std::ptr::with_exposed_provenance_mut(ptr as usize);
    let _ = unsafe { Box::from_raw(ptr) };
}
impl PreLaunchEntrypoint {
    pub fn new_proxy<'env>(
        env: ::java_spaghetti::Env<'env>,
        proxy: ::std::sync::Arc<dyn PreLaunchEntrypointProxy>,
    ) -> Result<
        ::java_spaghetti::Local<'env, Self>,
        ::java_spaghetti::Local<'env, super::super::super::super::super::java::lang::Throwable>,
    > {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<super::super::super::super::super::java::lang::Object>,
        > = ::std::sync::OnceLock::new();
        let __jni_class = __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (env , env . require_class (c"com/github/pitchblacknights/oxidizemc/proxy/net/fabricmc/loader/api/entrypoint/PreLaunchEntrypoint") ,) . as_global () }) . as_raw () ;
        let b = ::std::boxed::Box::new(proxy);
        let ptr = ::std::boxed::Box::into_raw(b);
        static __METHOD: ::std::sync::OnceLock<::java_spaghetti::JMethodID> =
            ::std::sync::OnceLock::new();
        unsafe {
            let __jni_args = [::java_spaghetti::sys::jvalue {
                j: ptr.expose_provenance() as i64,
            }];
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(env.require_method(
                        __jni_class,
                        c"<init>",
                        c"(J)V",
                    ))
                })
                .as_raw();
            env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
}
