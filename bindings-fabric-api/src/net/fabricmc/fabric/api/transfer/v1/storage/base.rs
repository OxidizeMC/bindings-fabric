///class [BlankVariantView](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/BlankVariantView.html)
pub enum BlankVariantView {}
unsafe impl ::java_spaghetti::ReferenceType for BlankVariantView {}
unsafe impl ::java_spaghetti::JniType for BlankVariantView {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/BlankVariantView")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::StorageView> for BlankVariantView {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for BlankVariantView
{
}
impl BlankVariantView {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/BlankVariantView",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[BlankVariantView](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/BlankVariantView.html#BlankVariantView(net.fabricmc.fabric.api.transfer.v1.storage.TransferVariant,long))
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::TransferVariant>,
        arg1: i64,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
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
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;J)V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[extract](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/BlankVariantView.html#extract(net.fabricmc.fabric.api.transfer.v1.storage.TransferVariant,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn extract<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::TransferVariant>,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"extract" , c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[isResourceBlank](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/BlankVariantView.html#isResourceBlank())
    pub fn isResourceBlank<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"isResourceBlank",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getResource](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/BlankVariantView.html#getResource())
    pub fn getResource<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::TransferVariant>>,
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
                        c"getResource",
                        c"()Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getAmount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/BlankVariantView.html#getAmount())
    pub fn getAmount<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"getAmount",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getCapacity](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/BlankVariantView.html#getCapacity())
    pub fn getCapacity<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"getCapacity",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [CombinedSlottedStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedSlottedStorage.html)
pub enum CombinedSlottedStorage {}
unsafe impl ::java_spaghetti::ReferenceType for CombinedSlottedStorage {}
unsafe impl ::java_spaghetti::JniType for CombinedSlottedStorage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedSlottedStorage")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::SlottedStorage> for CombinedSlottedStorage {}
unsafe impl ::java_spaghetti::AssignableTo<CombinedStorage> for CombinedSlottedStorage {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for CombinedSlottedStorage
{
}
impl CombinedSlottedStorage {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedSlottedStorage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getSlotCount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedSlottedStorage.html#getSlotCount())
    pub fn getSlotCount<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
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
                        c"getSlotCount",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getSlot](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedSlottedStorage.html#getSlot(int))
    pub fn getSlot<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: i32,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SingleSlotStorage>>,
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
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"getSlot",
                        c"(I)Lnet/fabricmc/fabric/api/transfer/v1/storage/base/SingleSlotStorage;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[toString](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedSlottedStorage.html#toString())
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
///class [CombinedStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage.html)
pub enum CombinedStorage {}
unsafe impl ::java_spaghetti::ReferenceType for CombinedStorage {}
unsafe impl ::java_spaghetti::JniType for CombinedStorage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::Storage> for CombinedStorage {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for CombinedStorage
{
}
impl CombinedStorage {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[supportsInsertion](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage.html#supportsInsertion())
    pub fn supportsInsertion<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsInsertion",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[insert](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage.html#insert(java.lang.Object,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn insert<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"insert" , c"(Ljava/lang/Object;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[supportsExtraction](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage.html#supportsExtraction())
    pub fn supportsExtraction<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsExtraction",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[extract](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage.html#extract(java.lang.Object,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn extract<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"extract" , c"(Ljava/lang/Object;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[toString](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage.html#toString())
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
///class [CombinedStorage.CombinedIterator](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage.CombinedIterator.html)
enum CombinedStorage_CombinedIterator {}
unsafe impl ::java_spaghetti::ReferenceType for CombinedStorage_CombinedIterator {}
unsafe impl ::java_spaghetti::JniType for CombinedStorage_CombinedIterator {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage$CombinedIterator",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for CombinedStorage_CombinedIterator
{
}
impl CombinedStorage_CombinedIterator {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage$CombinedIterator")) . as_global () }) . as_raw ()
    }
    ///[hasNext](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage.CombinedIterator.html#hasNext())
    pub fn hasNext<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"hasNext",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[next](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/CombinedStorage.CombinedIterator.html#next())
    pub fn next<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::StorageView>>,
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
                        c"next",
                        c"()Lnet/fabricmc/fabric/api/transfer/v1/storage/StorageView;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [ExtractionOnlyStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ExtractionOnlyStorage.html)
pub enum ExtractionOnlyStorage {}
unsafe impl ::java_spaghetti::ReferenceType for ExtractionOnlyStorage {}
unsafe impl ::java_spaghetti::JniType for ExtractionOnlyStorage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/ExtractionOnlyStorage")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::Storage> for ExtractionOnlyStorage {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for ExtractionOnlyStorage
{
}
impl ExtractionOnlyStorage {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/ExtractionOnlyStorage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[supportsInsertion](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ExtractionOnlyStorage.html#supportsInsertion())
    pub fn supportsInsertion<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsInsertion",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[insert](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ExtractionOnlyStorage.html#insert(java.lang.Object,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn insert<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"insert" , c"(Ljava/lang/Object;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FilteringStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html)
pub enum FilteringStorage {}
unsafe impl ::java_spaghetti::ReferenceType for FilteringStorage {}
unsafe impl ::java_spaghetti::JniType for FilteringStorage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::Storage> for FilteringStorage {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FilteringStorage
{
}
impl FilteringStorage {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[insertOnlyOf](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#insertOnlyOf(net.fabricmc.fabric.api.transfer.v1.storage.Storage))
    pub fn insertOnlyOf<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::Storage>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::Storage>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"insertOnlyOf" , c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;)Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[extractOnlyOf](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#extractOnlyOf(net.fabricmc.fabric.api.transfer.v1.storage.Storage))
    pub fn extractOnlyOf<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::Storage>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::Storage>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"extractOnlyOf" , c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;)Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[readOnlyOf](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#readOnlyOf(net.fabricmc.fabric.api.transfer.v1.storage.Storage))
    pub fn readOnlyOf<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::Storage>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::Storage>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"readOnlyOf" , c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;)Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[of](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#of(net.fabricmc.fabric.api.transfer.v1.storage.Storage,boolean,boolean))
    pub fn of<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::Storage>,
        arg1: bool,
        arg2: bool,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::Storage>>,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"of" , c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;ZZ)Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[FilteringStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#FilteringStorage(net.fabricmc.fabric.api.transfer.v1.storage.Storage))
    pub fn new_Storage<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::Storage>,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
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
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/Storage;)V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[supportsInsertion](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#supportsInsertion())
    pub fn supportsInsertion<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsInsertion",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[insert](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#insert(java.lang.Object,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn insert<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"insert" , c"(Ljava/lang/Object;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[supportsExtraction](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#supportsExtraction())
    pub fn supportsExtraction<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsExtraction",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[extract](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#extract(java.lang.Object,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn extract<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"extract" , c"(Ljava/lang/Object;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getVersion](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#getVersion())
    pub fn getVersion<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"getVersion",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[toString](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.html#toString())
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
///class [FilteringStorage.FilteringStorageView](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.FilteringStorageView.html)
enum FilteringStorage_FilteringStorageView {}
unsafe impl ::java_spaghetti::ReferenceType for FilteringStorage_FilteringStorageView {}
unsafe impl ::java_spaghetti::JniType for FilteringStorage_FilteringStorageView {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage$FilteringStorageView")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::StorageView>
    for FilteringStorage_FilteringStorageView
{
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FilteringStorage_FilteringStorageView
{
}
impl FilteringStorage_FilteringStorageView {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage$FilteringStorageView")) . as_global () }) . as_raw ()
    }
    ///[extract](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.FilteringStorageView.html#extract(java.lang.Object,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn extract<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"extract" , c"(Ljava/lang/Object;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[isResourceBlank](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.FilteringStorageView.html#isResourceBlank())
    pub fn isResourceBlank<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"isResourceBlank",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getResource](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.FilteringStorageView.html#getResource())
    pub fn getResource<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"getResource",
                        c"()Ljava/lang/Object;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getAmount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.FilteringStorageView.html#getAmount())
    pub fn getAmount<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"getAmount",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getCapacity](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.FilteringStorageView.html#getCapacity())
    pub fn getCapacity<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"getCapacity",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getUnderlyingView](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.FilteringStorageView.html#getUnderlyingView())
    pub fn getUnderlyingView<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::StorageView>>,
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
                        c"getUnderlyingView",
                        c"()Lnet/fabricmc/fabric/api/transfer/v1/storage/StorageView;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [FilteringStorage.1](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.1.html)
enum FilteringStorage__1 {}
unsafe impl ::java_spaghetti::ReferenceType for FilteringStorage__1 {}
unsafe impl ::java_spaghetti::JniType for FilteringStorage__1 {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage$1")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<FilteringStorage> for FilteringStorage__1 {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for FilteringStorage__1
{
}
impl FilteringStorage__1 {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage$1",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[supportsInsertion](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.1.html#supportsInsertion())
    pub fn supportsInsertion<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsInsertion",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[supportsExtraction](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/FilteringStorage.1.html#supportsExtraction())
    pub fn supportsExtraction<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsExtraction",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [InsertionOnlyStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/InsertionOnlyStorage.html)
pub enum InsertionOnlyStorage {}
unsafe impl ::java_spaghetti::ReferenceType for InsertionOnlyStorage {}
unsafe impl ::java_spaghetti::JniType for InsertionOnlyStorage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/InsertionOnlyStorage")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::Storage> for InsertionOnlyStorage {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for InsertionOnlyStorage
{
}
impl InsertionOnlyStorage {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/InsertionOnlyStorage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[supportsExtraction](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/InsertionOnlyStorage.html#supportsExtraction())
    pub fn supportsExtraction<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsExtraction",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[extract](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/InsertionOnlyStorage.html#extract(java.lang.Object,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn extract<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"extract" , c"(Ljava/lang/Object;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///final class [ResourceAmount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ResourceAmount.html)
pub enum ResourceAmount {}
unsafe impl ::java_spaghetti::ReferenceType for ResourceAmount {}
unsafe impl ::java_spaghetti::JniType for ResourceAmount {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/ResourceAmount")
    }
}
impl ResourceAmount {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/ResourceAmount",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[ResourceAmount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ResourceAmount.html#ResourceAmount(java.lang.Object,long))
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
        arg1: i64,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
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
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"(Ljava/lang/Object;J)V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[toString](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ResourceAmount.html#toString())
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
    ///[hashCode](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ResourceAmount.html#hashCode())
    pub fn hashCode<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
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
                        c"hashCode",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[equals](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ResourceAmount.html#equals(java.lang.Object))
    pub fn equals<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::Object,
        >,
    ) -> ::std::result::Result<
        bool,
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
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"equals",
                        c"(Ljava/lang/Object;)Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[resource](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ResourceAmount.html#resource())
    pub fn resource<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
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
            let __jni_args = [];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"resource",
                        c"()Ljava/lang/Object;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[amount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/ResourceAmount.html#amount())
    pub fn amount<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"amount",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [SidedStorageBlockEntity](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SidedStorageBlockEntity.html)
pub enum SidedStorageBlockEntity {}
unsafe impl ::java_spaghetti::ReferenceType for SidedStorageBlockEntity {}
unsafe impl ::java_spaghetti::JniType for SidedStorageBlockEntity {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/SidedStorageBlockEntity")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for SidedStorageBlockEntity
{
}
impl SidedStorageBlockEntity {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/SidedStorageBlockEntity",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [SingleSlotStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleSlotStorage.html)
pub enum SingleSlotStorage {}
unsafe impl ::java_spaghetti::ReferenceType for SingleSlotStorage {}
unsafe impl ::java_spaghetti::JniType for SingleSlotStorage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/SingleSlotStorage")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<super::SlottedStorage> for SingleSlotStorage {}
unsafe impl ::java_spaghetti::AssignableTo<super::StorageView> for SingleSlotStorage {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for SingleSlotStorage
{
}
impl SingleSlotStorage {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/SingleSlotStorage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[getSlotCount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleSlotStorage.html#getSlotCount())
    pub fn getSlotCount<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i32,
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
                        c"getSlotCount",
                        c"()I",
                    ))
                })
                .as_raw();
            __jni_env.call_int_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getSlot](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleSlotStorage.html#getSlot(int))
    pub fn getSlot<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: i32,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SingleSlotStorage>>,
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
            let __jni_method = __METHOD
                .get_or_init(|| {
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"getSlot",
                        c"(I)Lnet/fabricmc/fabric/api/transfer/v1/storage/base/SingleSlotStorage;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///class [SingleVariantItemStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html)
pub enum SingleVariantItemStorage {}
unsafe impl ::java_spaghetti::ReferenceType for SingleVariantItemStorage {}
unsafe impl ::java_spaghetti::JniType for SingleVariantItemStorage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<SingleSlotStorage> for SingleVariantItemStorage {}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for SingleVariantItemStorage
{
}
impl SingleVariantItemStorage {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage")) . as_global () }) . as_raw ()
    }
    ///[SingleVariantItemStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#SingleVariantItemStorage(net.fabricmc.fabric.api.transfer.v1.context.ContainerItemContext))
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<super::super::context::ContainerItemContext>,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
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
                    ::java_spaghetti::JMethodID::from_raw(__jni_env.require_method(
                        __jni_class,
                        c"<init>",
                        c"(Lnet/fabricmc/fabric/api/transfer/v1/context/ContainerItemContext;)V",
                    ))
                })
                .as_raw();
            __jni_env.new_object_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[supportsInsertion](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#supportsInsertion())
    pub fn supportsInsertion<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsInsertion",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[insert](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#insert(net.fabricmc.fabric.api.transfer.v1.storage.TransferVariant,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn insert<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::TransferVariant>,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"insert" , c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[supportsExtraction](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#supportsExtraction())
    pub fn supportsExtraction<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"supportsExtraction",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[extract](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#extract(net.fabricmc.fabric.api.transfer.v1.storage.TransferVariant,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn extract<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::TransferVariant>,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"extract" , c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[isResourceBlank](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#isResourceBlank())
    pub fn isResourceBlank<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"isResourceBlank",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getResource](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#getResource())
    pub fn getResource<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::TransferVariant>>,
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
                        c"getResource",
                        c"()Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getAmount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#getAmount())
    pub fn getAmount<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"getAmount",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getCapacity](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#getCapacity())
    pub fn getCapacity<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"getCapacity",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[toString](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantItemStorage.html#toString())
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
///class [SingleVariantStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html)
pub enum SingleVariantStorage {}
unsafe impl ::java_spaghetti::ReferenceType for SingleVariantStorage {}
unsafe impl ::java_spaghetti::JniType for SingleVariantStorage {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage")
    }
}
unsafe impl ::java_spaghetti::AssignableTo<SingleSlotStorage> for SingleVariantStorage {}
unsafe impl ::java_spaghetti::AssignableTo<super::super::transaction::base::SnapshotParticipant>
    for SingleVariantStorage
{
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for SingleVariantStorage
{
}
impl SingleVariantStorage {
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
                        c"net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[SingleVariantStorage](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#SingleVariantStorage())
    pub fn new<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::java_spaghetti::Local<'env, Self>,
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
    ///[insert](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#insert(net.fabricmc.fabric.api.transfer.v1.storage.TransferVariant,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn insert<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::TransferVariant>,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"insert" , c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[extract](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#extract(net.fabricmc.fabric.api.transfer.v1.storage.TransferVariant,long,net.fabricmc.fabric.api.transfer.v1.transaction.TransactionContext))
    pub fn extract<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<super::TransferVariant>,
        arg1: i64,
        arg2: impl ::java_spaghetti::AsArg<super::super::transaction::TransactionContext>,
    ) -> ::std::result::Result<
        i64,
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
                ::java_spaghetti::AsJValue::as_jvalue(&arg2),
            ];
            let __jni_env = self.env();
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"extract" , c"(Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;JLnet/fabricmc/fabric/api/transfer/v1/transaction/TransactionContext;)J"))) . as_raw () ;
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[isResourceBlank](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#isResourceBlank())
    pub fn isResourceBlank<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        bool,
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
                        c"isResourceBlank",
                        c"()Z",
                    ))
                })
                .as_raw();
            __jni_env.call_boolean_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getResource](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#getResource())
    pub fn getResource<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, super::TransferVariant>>,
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
                        c"getResource",
                        c"()Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getAmount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#getAmount())
    pub fn getAmount<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"getAmount",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[getCapacity](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#getCapacity())
    pub fn getCapacity<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::result::Result<
        i64,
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
                        c"getCapacity",
                        c"()J",
                    ))
                })
                .as_raw();
            __jni_env.call_long_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[toString](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#toString())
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
    ///**get** public [variant](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#variant)
    pub fn variant<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, super::TransferVariant>> {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_env = self.env();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_field(
                        __jni_class,
                        c"variant",
                        c"Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;",
                    ))
                })
                .as_raw();
            __jni_env.get_object_field(self.as_raw(), __jni_field)
        }
    }
    ///**set** public [variant](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#variant)
    pub fn set_variant<'env, 'obj>(
        self: &::java_spaghetti::Ref<'env, Self>,
        value: impl ::java_spaghetti::AsArg<super::TransferVariant>,
    ) {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_env = self.env();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_field(
                        __jni_class,
                        c"variant",
                        c"Lnet/fabricmc/fabric/api/transfer/v1/storage/TransferVariant;",
                    ))
                })
                .as_raw();
            __jni_env.set_object_field(self.as_raw(), __jni_field, value);
        }
    }
    ///**get** public [amount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#amount)
    pub fn amount<'env>(self: &::java_spaghetti::Ref<'env, Self>) -> i64 {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_env = self.env();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_field(
                        __jni_class,
                        c"amount",
                        c"J",
                    ))
                })
                .as_raw();
            __jni_env.get_long_field(self.as_raw(), __jni_field)
        }
    }
    ///**set** public [amount](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/transfer/v1/storage/base/SingleVariantStorage.html#amount)
    pub fn set_amount<'env>(self: &::java_spaghetti::Ref<'env, Self>, value: i64) {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_env = self.env();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD
                .get_or_init(|| {
                    ::java_spaghetti::JFieldID::from_raw(__jni_env.require_field(
                        __jni_class,
                        c"amount",
                        c"J",
                    ))
                })
                .as_raw();
            __jni_env.set_long_field(self.as_raw(), __jni_field, value);
        }
    }
}
