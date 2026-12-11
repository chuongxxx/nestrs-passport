use crate::{AuthStrategyType, PassportRegistry};
use nest_core::{HttpError, adapters::HttpRequest};
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct AuthenticatedUser(pub Value);

pub struct AuthGuard {
    registry: Arc<PassportRegistry>,
    strategy: AuthStrategyType,
}

impl AuthGuard {
    pub fn new(registry: Arc<PassportRegistry>, strategy: impl Into<AuthStrategyType>) -> Self {
        Self {
            registry,
            strategy: strategy.into(),
        }
    }

    pub fn authenticate(&self, request: &HttpRequest) -> Result<AuthenticatedUser, HttpError> {
        let input = json!({
            "method": request.method,
            "path": request.path,
            "headers": request.headers,
        });
        let strategies = match &self.strategy {
            AuthStrategyType::One(strategy) => std::slice::from_ref(strategy),
            AuthStrategyType::Many(strategies) => strategies,
        };
        for strategy in strategies {
            if let Ok((user, _, _)) = self.registry.authenticate(strategy, &input)
                && !user.is_null()
                && user != Value::Bool(false)
            {
                let user = AuthenticatedUser(user);
                request.extensions.insert(user.clone());
                return Ok(user);
            }
        }
        Err(HttpError::new(401, "Unauthorized"))
    }
}

/// Accept exactly one Authorization header line and one bearer credential.
pub fn bearer_token(headers: &Value) -> Option<&str> {
    let object = headers.as_object()?;
    let mut authorization = object
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("authorization"));
    let (_, lines) = authorization.next()?;
    let [line] = lines.as_array()?.as_slice() else {
        return None;
    };
    if authorization.next().is_some() {
        return None;
    }
    let (scheme, token) = line.as_str()?.trim().split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("bearer")
        && !token.is_empty()
        && !token.contains(',')
        && !token.bytes().any(|byte| byte.is_ascii_whitespace()))
    .then_some(token)
}
