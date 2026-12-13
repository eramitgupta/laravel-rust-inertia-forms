//! The forms the remote search and wizard endpoints can build again from a request's token.

use std::any::type_name;

use laravel::http::Request;
use laravel::validation::ValidationError;
use serde_json::{Map, Value};

use crate::fields::{BoxFuture, Field};
use crate::form::{Form, FormInstance};

/// Builds a registered form, ready for an endpoint.
pub(crate) type Factory = fn() -> Box<dyn Registered>;

/// The factory of `F`: its [`Form::make`].
pub(crate) fn factory<F: Form + Default>() -> (&'static str, Factory) {
    (type_name::<F>(), || Box::new(F::make()))
}

/// The registered forms, a container service the endpoints inject.
#[derive(Debug)]
pub(crate) struct Forms {
    factories: Vec<(&'static str, Factory)>,
}

impl Forms {
    pub(crate) const fn new(factories: Vec<(&'static str, Factory)>) -> Self {
        Self { factories }
    }

    /// The form a token names, when the token is valid and the form is registered.
    pub(crate) fn find(&self, token: &str) -> Option<Box<dyn Registered>> {
        let name = laravel::crypt::decrypt_string(token).ok()?;
        self.factories
            .iter()
            .find(|(registered, _)| *registered == name)
            .map(|(_, make)| make())
    }
}

/// What the endpoints need from a form, whatever its type.
pub(crate) trait Registered: Send + Sync {
    fn is_authorized<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, laravel::Result<bool>>;

    fn is_wizard(&self) -> bool;

    fn field(&self, name: &str) -> Option<Box<dyn Field>>;

    fn validate_step(&self, step: usize, data: Map<String, Value>) -> BoxFuture<'_, Result<(), ValidationError>>;
}

impl<F: Form> Registered for FormInstance<F> {
    fn is_authorized<'a>(&'a self, request: &'a Request) -> BoxFuture<'a, laravel::Result<bool>> {
        Box::pin(Self::is_authorized(self, request))
    }

    fn is_wizard(&self) -> bool {
        self.settings().is_wizard()
    }

    fn field(&self, name: &str) -> Option<Box<dyn Field>> {
        Self::field(self, name)
    }

    fn validate_step(&self, step: usize, data: Map<String, Value>) -> BoxFuture<'_, Result<(), ValidationError>> {
        Box::pin(Self::validate_step(self, step, data))
    }
}
