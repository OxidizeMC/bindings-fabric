///final class [TradeOfferHelper](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/trade/TradeOfferHelper.html)
pub enum TradeOfferHelper {}
unsafe impl ::java_spaghetti::ReferenceType for TradeOfferHelper {}
unsafe impl ::java_spaghetti::JniType for TradeOfferHelper {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(c"net/fabricmc/fabric/api/object/builder/v1/trade/TradeOfferHelper")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for TradeOfferHelper
{
}
impl TradeOfferHelper {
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
                        c"net/fabricmc/fabric/api/object/builder/v1/trade/TradeOfferHelper",
                    ),
                )
                .as_global()
            })
            .as_raw()
    }
}
///interface [TradeOfferHelper.VillagerOffersAdder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/trade/TradeOfferHelper.VillagerOffersAdder.html)
pub enum TradeOfferHelper_VillagerOffersAdder {}
unsafe impl ::java_spaghetti::ReferenceType for TradeOfferHelper_VillagerOffersAdder {}
unsafe impl ::java_spaghetti::JniType for TradeOfferHelper_VillagerOffersAdder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback(
            c"net/fabricmc/fabric/api/object/builder/v1/trade/TradeOfferHelper$VillagerOffersAdder",
        )
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for TradeOfferHelper_VillagerOffersAdder
{
}
impl TradeOfferHelper_VillagerOffersAdder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/object/builder/v1/trade/TradeOfferHelper$VillagerOffersAdder")) . as_global () }) . as_raw ()
    }
}
///interface [TradeOfferHelper.WanderingTraderOffersBuilder](https://maven.fabricmc.net/docs/fabric-api-0.136.0+1.21.10/net/fabricmc/fabric/api/object/builder/v1/trade/TradeOfferHelper.WanderingTraderOffersBuilder.html)
pub enum TradeOfferHelper_WanderingTraderOffersBuilder {}
unsafe impl ::java_spaghetti::ReferenceType for TradeOfferHelper_WanderingTraderOffersBuilder {}
unsafe impl ::java_spaghetti::JniType for TradeOfferHelper_WanderingTraderOffersBuilder {
    fn static_with_jni_type<R>(callback: impl FnOnce(&::std::ffi::CStr) -> R) -> R {
        callback (c"net/fabricmc/fabric/api/object/builder/v1/trade/TradeOfferHelper$WanderingTraderOffersBuilder")
    }
}
unsafe impl
    ::java_spaghetti::AssignableTo<
        super::super::super::super::super::super::super::super::java::lang::Object,
    > for TradeOfferHelper_WanderingTraderOffersBuilder
{
}
impl TradeOfferHelper_WanderingTraderOffersBuilder {
    fn __class_global_ref(__jni_env: ::java_spaghetti::Env) -> ::java_spaghetti::sys::jobject {
        static __CLASS: ::std::sync::OnceLock<
            ::java_spaghetti::Global<
                super::super::super::super::super::super::super::super::java::lang::Object,
            >,
        > = ::std::sync::OnceLock::new();
        __CLASS . get_or_init (| | unsafe { :: java_spaghetti :: Local :: from_raw (__jni_env , __jni_env . require_class (c"net/fabricmc/fabric/api/object/builder/v1/trade/TradeOfferHelper$WanderingTraderOffersBuilder")) . as_global () }) . as_raw ()
    }
}
