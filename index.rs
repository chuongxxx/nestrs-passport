pub mod strategies;

#[path = "auth.guard.rs"]
mod auth_guard;
#[path = "passport.module.rs"]
mod passport_module;

pub use auth_guard::{AuthGuard, AuthenticatedUser, bearer_token};
pub use passport_module::PassportModule;
pub use strategies::{
    AuthCallback, AuthOutcome, AuthStrategyType, PassportError, PassportRegistry, Strategy,
};
