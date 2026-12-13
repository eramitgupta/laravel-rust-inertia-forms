//! Form keys: the token holds only the form's key, so a renamed form keeps working, and the
//! application refuses to boot with a registered form that has no key or shares one.

use std::path::Path;

use erag_inertia_forms::InertiaFormsServiceProvider;
use erag_inertia_forms::prelude::*;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::common::forms::OnboardingForm;
use crate::common::{self, request};

const STEP: &str = "/_inertia-forms/validate-step";

/// The sign-up wizard as an older release of the application named it.
mod before {
    use erag_inertia_forms::fields;
    use erag_inertia_forms::fields::TextInput;
    use erag_inertia_forms::prelude::*;

    #[derive(Default)]
    pub struct SignupWizard;

    impl Form for SignupWizard {
        const KEY: &str = "signup";

        fn fields(&self) -> Vec<Item> {
            fields![TextInput::make("name").required()]
        }

        fn settings(&self) -> Settings {
            Settings::new().url("/signup").wizard(true)
        }
    }
}

/// The same wizard, renamed and moved to another module, with its key kept.
mod after {
    pub mod accounts {
        use erag_inertia_forms::fields;
        use erag_inertia_forms::fields::TextInput;
        use erag_inertia_forms::prelude::*;

        #[derive(Default)]
        pub struct RegistrationWizard;

        impl Form for RegistrationWizard {
            const KEY: &str = "signup";

            fn fields(&self) -> Vec<Item> {
                fields![TextInput::make("name").required()]
            }

            fn settings(&self) -> Settings {
                Settings::new().url("/signup").wizard(true)
            }
        }
    }
}

/// A wizard that has no key.
#[derive(Default)]
struct KeylessWizard;

impl Form for KeylessWizard {
    fn fields(&self) -> Vec<Item> {
        erag_inertia_forms::fields![erag_inertia_forms::fields::TextInput::make("name")]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/keyless").wizard(true)
    }
}

/// A test application with only `provider` registered.
fn configure_with(provider: InertiaFormsServiceProvider) -> ApplicationBuilder {
    Application::configure()
        .for_testing(Path::new(env!("CARGO_MANIFEST_DIR")))
        .with_env("APP_URL", "http://localhost")
        .with_providers(|providers| {
            providers.add(provider);
        })
}

/// The application after the rename: only the renamed wizard is registered.
fn renamed() -> Application {
    configure_with(InertiaFormsServiceProvider::new().form::<after::accounts::RegistrationWizard>()).create()
}

#[laravel::test(app = common::create)]
async fn the_token_holds_only_the_form_key(_app: Application) {
    let props = OnboardingForm::make().to_props(&request()).await.unwrap();
    let token = props["wizard"]["token"].as_str().unwrap();

    assert_eq!(laravel::crypt::decrypt_string(token).unwrap(), "onboarding");
    assert!(!token.contains("OnboardingForm"));
}

#[laravel::test(app = renamed)]
async fn a_renamed_and_moved_form_keeps_its_token_working(app: Application) {
    // The page was rendered before the rename, so it still holds the old struct's token…
    let token = before::SignupWizard::make().token().unwrap();
    let check = |name: &str| {
        app.post(STEP)
            .json(json!({"form": token, "step": 0, "data": {"name": name}}))
    };

    check("").await.assert_unprocessable().assert_invalid(&["name"]);
    check("Jane").await.assert_no_content();
}

#[laravel::test]
async fn two_forms_with_the_same_key_stop_the_application_from_booting() {
    let provider = InertiaFormsServiceProvider::new()
        .form::<before::SignupWizard>()
        .form::<after::accounts::RegistrationWizard>();

    let error = configure_with(provider)
        .create()
        .boot()
        .await
        .expect_err("booting should fail")
        .to_string();

    assert!(error.contains("both use the form key `signup`"), "{error}");
    assert!(error.contains("SignupWizard`"), "{error}");
    assert!(error.contains("RegistrationWizard`"), "{error}");
}

#[laravel::test]
async fn a_registered_form_without_a_key_stops_the_application_from_booting() {
    let error = configure_with(InertiaFormsServiceProvider::new().form::<KeylessWizard>())
        .create()
        .boot()
        .await
        .expect_err("booting should fail")
        .to_string();

    assert!(error.contains("KeylessWizard` is registered but has no key"), "{error}");
}

#[laravel::test]
async fn registering_the_same_form_twice_still_boots() {
    let provider = InertiaFormsServiceProvider::new()
        .form::<OnboardingForm>()
        .form::<OnboardingForm>();

    configure_with(provider)
        .create()
        .boot()
        .await
        .expect("booting should succeed");
}

#[laravel::test(app = common::create)]
async fn a_wizard_without_a_key_fails_to_render_with_a_clear_error(_app: Application) {
    let error = KeylessWizard::make()
        .to_props(&request())
        .await
        .unwrap_err()
        .to_string();

    assert!(
        error.contains("KeylessWizard` has a wizard or a remote select but no key"),
        "{error}"
    );
}
