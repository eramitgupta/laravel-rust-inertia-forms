//! The forms the remote search and wizard endpoints can build again from a request's token.

use std::any::type_name;

use laravel::http::Request;
use laravel::validation::ValidationError;
use serde_json::{Map, Value};

use crate::fields::{BoxFuture, Field};
use crate::form::{Form, FormInstance};

/// Builds a registered form, ready for an endpoint.
pub(crate) type Factory = fn() -> Box<dyn Registered>;

/// A form registered with the provider: its key, its type's name for error messages, and how to
/// build it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Registration {
    key: &'static str,
    form: &'static str,
    make: Factory,
}

impl Registration {
    /// The registration of `F`, built with [`Form::make`].
    pub(crate) fn of<F: Form + Default>() -> Self {
        Self {
            key: F::KEY,
            form: type_name::<F>(),
            make: || Box::new(F::make()),
        }
    }
}

/// Checks that every registered form has a key and that no two forms share one.
///
/// # Errors
///
/// Names the form without a key, or the two forms that use the same key.
pub(crate) fn check_keys(registrations: &[Registration]) -> laravel::Result<()> {
    for (position, registration) in registrations.iter().enumerate() {
        if registration.key.is_empty() {
            return Err(laravel::Error::msg(format!(
                "`{}` is registered but has no key: add `const KEY: &str = \"…\";` to its `impl Form`, \
                 with a name that stays the same when the form is renamed or moved.",
                registration.form
            )));
        }
        let duplicate = registrations[..position]
            .iter()
            .find(|earlier| earlier.key == registration.key && earlier.form != registration.form);
        if let Some(earlier) = duplicate {
            return Err(laravel::Error::msg(format!(
                "`{}` and `{}` both use the form key `{}`: give each registered form its own `Form::KEY`.",
                earlier.form, registration.form, registration.key
            )));
        }
    }
    Ok(())
}

/// The registered forms, a container service the endpoints inject.
#[derive(Debug)]
pub(crate) struct Forms {
    registrations: Vec<Registration>,
}

impl Forms {
    pub(crate) const fn new(registrations: Vec<Registration>) -> Self {
        Self { registrations }
    }

    /// The form whose key a token holds, when the token is valid and the form is registered.
    pub(crate) fn find(&self, token: &str) -> Option<Box<dyn Registered>> {
        let key = laravel::crypt::decrypt_string(token).ok()?;
        self.registrations
            .iter()
            .find(|registration| !registration.key.is_empty() && registration.key == key)
            .map(|registration| (registration.make)())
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

#[cfg(test)]
mod tests {
    use super::{Registration, check_keys};
    use crate::fields::Item;
    use crate::form::Form;

    #[derive(Default)]
    struct Invoice;

    impl Form for Invoice {
        const KEY: &str = "invoice";

        fn fields(&self) -> Vec<Item> {
            Vec::new()
        }
    }

    #[derive(Default)]
    struct Billing;

    impl Form for Billing {
        const KEY: &str = "invoice";

        fn fields(&self) -> Vec<Item> {
            Vec::new()
        }
    }

    #[derive(Default)]
    struct Keyless;

    impl Form for Keyless {
        fn fields(&self) -> Vec<Item> {
            Vec::new()
        }
    }

    #[test]
    fn distinct_keys_pass_and_the_same_form_may_be_registered_twice() {
        let forms = [Registration::of::<Invoice>(), Registration::of::<Invoice>()];

        assert!(check_keys(&forms).is_ok());
    }

    #[test]
    fn two_forms_with_the_same_key_name_both_forms() {
        let error = check_keys(&[Registration::of::<Invoice>(), Registration::of::<Billing>()])
            .unwrap_err()
            .to_string();

        assert!(error.contains("Invoice`"), "{error}");
        assert!(error.contains("Billing`"), "{error}");
        assert!(error.contains("both use the form key `invoice`"), "{error}");
    }

    #[test]
    fn a_form_without_a_key_names_the_form() {
        let error = check_keys(&[Registration::of::<Keyless>()]).unwrap_err().to_string();

        assert!(error.contains("Keyless` is registered but has no key"), "{error}");
    }
}
