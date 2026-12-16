use nest_core::{
    Injectable, Module, NestFactory, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken,
    interfaces::{ModuleDefinition, NativeModule},
};
use nest_passport::{PassportError, PassportModule, PassportRegistry};
use std::sync::Arc;

#[Module(imports = [PassportModule])]
#[derive(Default)]
struct BareImport;

struct Consumer(Arc<PassportRegistry>);

#[Injectable]
impl Consumer {
    fn new(registry: Arc<PassportRegistry>) -> Self {
        Self(registry)
    }
}

#[Module(imports = [PassportModule::register(Arc::new(PassportRegistry::new()))],
    providers = [Consumer])]
#[derive(Default)]
struct ConfiguredImport;

#[tokio::test]
async fn bare_passport_module_import_has_no_configured_registry() {
    let ModuleDefinition::Static(module) = <PassportModule as NativeModule>::definition() else {
        panic!("bare PassportModule must be static");
    };
    assert!(module.providers.is_empty());
    assert!(module.exports.is_empty());
    let app = NestFactory::createApplicationContext(
        &BareImport::definition(),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    app.close(None).await.unwrap();
}

#[tokio::test]
async fn configured_passport_import_still_exports_the_registry() {
    let app = NestFactory::createApplicationContext(
        &ConfiguredImport::definition(),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let consumer = app
        .get(&InjectionToken::of::<Consumer>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Consumer>()
        .unwrap();
    assert!(matches!(
        consumer
            .0
            .authenticate("unregistered", &serde_json::Value::Null),
        Err(PassportError::UnknownStrategy(_))
    ));
    app.close(None).await.unwrap();
}
