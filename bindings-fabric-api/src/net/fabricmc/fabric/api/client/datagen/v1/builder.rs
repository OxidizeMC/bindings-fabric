///interface [SoundTypeBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.html)
pub enum SoundTypeBuilder {}
unsafe impl ::java_spaghetti::ReferenceType for SoundTypeBuilder {}
unsafe impl ::java_spaghetti::JniType for SoundTypeBuilder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for SoundTypeBuilder
{
}
impl SoundTypeBuilder {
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
                        c"net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
    ///[of](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.html#of())
    pub fn of<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder>>,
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
                        c"of",
                        c"()Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder;",
                    ))
                })
                .as_raw();
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[subtitle](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.html#subtitle(java.lang.String))
    pub fn subtitle<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"subtitle" , c"(Ljava/lang/String;)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[sound](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.html#sound(net.fabricmc.fabric.api.client.datagen.v1.builder.SoundTypeBuilder.EntryBuilder))
    pub fn sound_EntryBuilder<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<SoundTypeBuilder_EntryBuilder>,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"sound" , c"(Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder;)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[sound](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.html#sound(net.fabricmc.fabric.api.client.datagen.v1.builder.SoundTypeBuilder.EntryBuilder,int))
    pub fn sound_EntryBuilder_int<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: impl ::java_spaghetti::AsArg<SoundTypeBuilder_EntryBuilder>,
        arg1: i32,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"sound" , c"(Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder;I)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
}
///interface [SoundTypeBuilder.EntryBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html)
pub enum SoundTypeBuilder_EntryBuilder {}
unsafe impl ::java_spaghetti::ReferenceType for SoundTypeBuilder_EntryBuilder {}
unsafe impl ::java_spaghetti::JniType for SoundTypeBuilder_EntryBuilder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for SoundTypeBuilder_EntryBuilder
{
}
impl SoundTypeBuilder_EntryBuilder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder")) . as_global () }) . as_raw ()
    }
    ///[volume](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#volume(float))
    pub fn volume<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: f32,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder_EntryBuilder>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"volume" , c"(F)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[pitch](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#pitch(float))
    pub fn pitch<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: f32,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder_EntryBuilder>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"pitch" , c"(F)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[attenuationDistance](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#attenuationDistance(int))
    pub fn attenuationDistance<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: i32,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder_EntryBuilder>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"attenuationDistance" , c"(I)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[weight](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#weight(int))
    pub fn weight<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: i32,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder_EntryBuilder>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"weight" , c"(I)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[stream](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#stream(boolean))
    pub fn stream<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: bool,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder_EntryBuilder>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"stream" , c"(Z)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///[preload](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#preload(boolean))
    pub fn preload<'env>(
        self: &::java_spaghetti::Ref<'env, Self>,
        arg0: bool,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder_EntryBuilder>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_method (__jni_class , c"preload" , c"(Z)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$EntryBuilder;"))) . as_raw () ;
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///public static final [DEFAULT_VOLUME](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#DEFAULT_VOLUME)
    pub const DEFAULT_VOLUME: f32 = 1f32;
    ///public static final [DEFAULT_PITCH](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#DEFAULT_PITCH)
    pub const DEFAULT_PITCH: f32 = 1f32;
    ///public static final [DEFAULT_WEIGHT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#DEFAULT_WEIGHT)
    pub const DEFAULT_WEIGHT: i32 = 1;
    ///public static final [DEFAULT_ATTENUATION_DISTANCE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.EntryBuilder.html#DEFAULT_ATTENUATION_DISTANCE)
    pub const DEFAULT_ATTENUATION_DISTANCE: i32 = 16;
}
///enum [SoundTypeBuilder.RegistrationType](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.RegistrationType.html)
pub enum SoundTypeBuilder_RegistrationType {}
unsafe impl ::java_spaghetti::ReferenceType for SoundTypeBuilder_RegistrationType {}
unsafe impl ::java_spaghetti::JniType for SoundTypeBuilder_RegistrationType {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$RegistrationType",
        )
    }
}
impl SoundTypeBuilder_RegistrationType {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$RegistrationType")) . as_global () }) . as_raw ()
    }
    ///[values](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.RegistrationType.html#values())
    pub fn values<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::result::Result<
        ::std::option::Option<
            ::java_spaghetti::Local<
                'env,
                ::java_spaghetti::ObjectArray<
                    SoundTypeBuilder_RegistrationType,
                    super::super::super::super::super::super::super::super::java::lang::Throwable,
                >,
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
            let __jni_class = Self::__class_global_ref(__jni_env);
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"values" , c"()[Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$RegistrationType;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[valueOf](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.RegistrationType.html#valueOf(java.lang.String))
    pub fn valueOf<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
        arg0: impl ::java_spaghetti::AsArg<
            super::super::super::super::super::super::super::super::java::lang::String,
        >,
    ) -> ::std::result::Result<
        ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder_RegistrationType>>,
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
            let __jni_method = __METHOD . get_or_init (| | :: java_spaghetti :: JMethodID :: from_raw (__jni_env . require_static_method (__jni_class , c"valueOf" , c"(Ljava/lang/String;)Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$RegistrationType;"))) . as_raw () ;
            __jni_env.call_static_object_method_a(__jni_class, __jni_method, __jni_args.as_ptr())
        }
    }
    ///[method_15434](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.RegistrationType.html#method_15434())
    pub fn method_15434<'env>(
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
                        c"method_15434",
                        c"()Ljava/lang/String;",
                    ))
                })
                .as_raw();
            __jni_env.call_object_method_a(self.as_raw(), __jni_method, __jni_args.as_ptr())
        }
    }
    ///**get** public static final [FILE](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.RegistrationType.html#FILE)
    pub fn FILE<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder_RegistrationType>>
    {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD . get_or_init (| | :: java_spaghetti :: JFieldID :: from_raw (__jni_env . require_static_field (__jni_class , c"FILE" , c"Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$RegistrationType;"))) . as_raw () ;
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
    ///**get** public static final [SOUND_EVENT](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder.RegistrationType.html#SOUND_EVENT)
    pub fn SOUND_EVENT<'env>(
        __jni_env: ::java_spaghetti::Env<'env>,
    ) -> ::std::option::Option<::java_spaghetti::Local<'env, SoundTypeBuilder_RegistrationType>>
    {
        static __FIELD: ::std::sync::OnceLock<::java_spaghetti::JFieldID> =
            ::std::sync::OnceLock::new();
        let __jni_class = Self::__class_global_ref(__jni_env);
        unsafe {
            let __jni_field = __FIELD . get_or_init (| | :: java_spaghetti :: JFieldID :: from_raw (__jni_env . require_static_field (__jni_class , c"SOUND_EVENT" , c"Lnet/fabricmc/fabric/api/client/datagen/v1/builder/SoundTypeBuilder$RegistrationType;"))) . as_raw () ;
            __jni_env.get_static_object_field(__jni_class, __jni_field)
        }
    }
}
