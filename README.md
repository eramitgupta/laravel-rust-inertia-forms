# Laravel Inertia Forms for Rust

Server-driven forms for [Laravel for Rust](https://github.com/laravel/rust-framework) applications. Describe a form's fields in Rust, and the `@erag/inertia-forms-vue`, `-react` or `-svelte` package renders it, with validation, visibility rules, wizards and remote search.

```rust
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Select, Submit, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
struct ContactForm;

impl Form for ContactForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("name").required().max_length(50),
            TextInput::make("email").email().required(),
            Select::make("topic").options([("sales", "Sales"), ("support", "Support")]),
            Submit::make("Send"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/contact")
    }
}
```

## Installation

**1. Add the crate.** The library is imported as `erag_inertia_forms`.

```sh
cargo add laravel-rust-inertia-forms
```

**2. Register the service provider** in `src/app.rs`. It reads the settings, adds the remote search and wizard step routes, and registers the commands. Register each form that has a remote select or is a wizard, so those routes can find it.

```rust
# mod forms {
#     use erag_inertia_forms::prelude::*;
#     #[derive(Default)]
#     pub struct OnboardingForm;
#     impl Form for OnboardingForm {
#         fn fields(&self) -> Vec<Item> { Vec::new() }
#     }
# }
use erag_inertia_forms::InertiaFormsServiceProvider;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use forms::OnboardingForm;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(InertiaFormsServiceProvider::new().form::<OnboardingForm>());
        })
}
```

**3. Publish the config file** to `src/config/inertia_forms.rs`. The command also shows how to load it and how to set up the frontend.

```sh
laravel erag:install-inertia-forms
```

**4. Install the frontend package** for your stack, `@erag/inertia-forms-vue`, `-react` or `-svelte`, and let Tailwind CSS scan it in `resources/css/app.css`:

```css
@source "../../node_modules/@erag/inertia-forms-react/dist";
```

## Commands

| Command | Description |
| --- | --- |
| `laravel erag:install-inertia-forms` | Publishes the config file to `src/config/inertia_forms.rs` and shows the next steps. Add `--force` to replace a published file. |
| `laravel make:form CreateUserForm` | Creates `src/forms/create_user_form.rs` from a stub and adds it to `src/forms/mod.rs`. |
