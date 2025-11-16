///interface [ItemApiLookup](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/item/ItemApiLookup.html)
pub enum ItemApiLookup {}
unsafe impl ::java_spaghetti::ReferenceType for ItemApiLookup {}
unsafe impl ::java_spaghetti::JniType for ItemApiLookup {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/lookup/v1/item/ItemApiLookup")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ItemApiLookup
{
}
impl ItemApiLookup {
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
                        .require_class(c"net/fabricmc/fabric/api/lookup/v1/item/ItemApiLookup"),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[registerFallback](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/item/ItemApiLookup.html#registerFallback(net.fabricmc.fabric.api.lookup.v1.item.ItemApiLookup.ItemApiProvider))
    pub fn registerFallback<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<ItemApiLookup_ItemApiProvider>,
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
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"registerFallback" , c"(Lnet/fabricmc/fabric/api/lookup/v1/item/ItemApiLookup$ItemApiProvider;)V"))) . as_raw () ;
            __jni_env.call_void_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ItemApiLookup.ItemApiProvider](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/lookup/v1/item/ItemApiLookup.ItemApiProvider.html)
pub enum ItemApiLookup_ItemApiProvider {}
unsafe impl ::java_spaghetti::ReferenceType for ItemApiLookup_ItemApiProvider {}
unsafe impl ::java_spaghetti::JniType for ItemApiLookup_ItemApiProvider {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/lookup/v1/item/ItemApiLookup$ItemApiProvider")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::java::lang::Object,
    > for ItemApiLookup_ItemApiProvider
{
}
impl ItemApiLookup_ItemApiProvider {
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
                        c"net/fabricmc/fabric/api/lookup/v1/item/ItemApiLookup$ItemApiProvider",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
