use crate::PassportRegistry;
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{
        ModuleDefinition, ModuleMetadata, NativeModule, NativeProvider,
    },
};
use std::sync::Arc;

#[derive(Default)]
pub struct PassportModule;

impl PassportModule {
    pub fn register(registry: Arc<PassportRegistry>) -> ModuleDefinition {
        let token = InjectionToken::of::<PassportRegistry>();
        let mut module = ModuleMetadata::new::<Self>("PassportModule");
        module.providers.push(NativeProvider::value(
            token.clone(),
            "PassportRegistry",
            registry,
        ));
        module.exports.push(token);
        ModuleDefinition::dynamic_module(module)
    }
}

// NestJS declares @Module({}); only register() adds configured providers.
impl NativeModule for PassportModule {
    fn definition() -> ModuleDefinition {
        ModuleDefinition::static_module(ModuleMetadata::new::<Self>("PassportModule"))
    }
}
