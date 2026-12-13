//! The service provider that installs the package in an application.

use laravel::config::{Config as AppConfig, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::config::Config;
use crate::form::Form;
use crate::registry::{self, Forms, Registration};
use crate::routes;

/// Registers the package: its settings, the routes of the remote select search and the wizard
/// step check, and the `erag:install-inertia-forms` and `make:form` commands.
///
/// Register each form that has a wizard or a remote select with [`form`](Self::form), so those
/// routes can build it again from its [`KEY`](Form::KEY):
///
/// ```
/// use erag_inertia_forms::fields;
/// use erag_inertia_forms::fields::TextInput;
/// use erag_inertia_forms::prelude::*;
/// use erag_inertia_forms::InertiaFormsServiceProvider;
/// use laravel::foundation::Application;
///
/// #[derive(Default)]
/// struct OnboardingForm;
///
/// impl Form for OnboardingForm {
///     const KEY: &str = "onboarding";
///
///     fn fields(&self) -> Vec<Item> {
///         fields![TextInput::make("name").required()]
///     }
/// }
///
/// Application::configure().with_providers(|providers| {
///     providers.add(InertiaFormsServiceProvider::new().form::<OnboardingForm>());
/// });
/// ```
#[derive(Clone, Debug, Default)]
pub struct InertiaFormsServiceProvider {
    forms: Vec<Registration>,
}

impl InertiaFormsServiceProvider {
    /// The provider, with no forms registered.
    #[must_use]
    pub const fn new() -> Self {
        Self { forms: Vec::new() }
    }

    /// Registers a form, so the remote select search and the wizard step check can build it
    /// again with [`Form::make`] from the [`KEY`](Form::KEY) in the token they receive. A form
    /// without a wizard or a remote select doesn't need it.
    ///
    /// The application fails to boot when a registered form has no key, or when two registered
    /// forms use the same key.
    #[must_use]
    pub fn form<F: Form + Default>(mut self) -> Self {
        self.forms.push(Registration::of::<F>());
        self
    }
}

impl ServiceProvider for InertiaFormsServiceProvider {
    fn config(&self, config: &mut AppConfig, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));

        let config = app.config().section::<Config>().clone();
        app.instance(Forms::new(self.forms.clone()));
        app.routing().web(move |route| routes::web(route, &config));
    }

    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        registry::check_keys(&self.forms)
    }
}
