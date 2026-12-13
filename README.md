<div align="center">

# Laravel Inertia Forms for Rust

[![CI](https://img.shields.io/github/actions/workflow/status/eramitgupta/laravel-rust-inertia-forms/ci.yml?branch=main&label=CI)](https://github.com/eramitgupta/laravel-rust-inertia-forms/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-MIT-blue)](https://github.com/eramitgupta/laravel-rust-inertia-forms/blob/main/LICENSE.md)
[![Laravel for Rust](https://img.shields.io/badge/Laravel%20for%20Rust-0.3-f9322c)](https://laravel.com/rust)

[![Vue](https://img.shields.io/npm/v/@erag/inertia-forms-vue?label=Vue&color=42b883)](https://www.npmjs.com/package/@erag/inertia-forms-vue)
[![React](https://img.shields.io/npm/v/@erag/inertia-forms-react?label=React&color=61dafb)](https://www.npmjs.com/package/@erag/inertia-forms-react)
[![Svelte](https://img.shields.io/npm/v/@erag/inertia-forms-svelte?label=Svelte&color=ff3e00)](https://www.npmjs.com/package/@erag/inertia-forms-svelte)

**Build forms in [Laravel for Rust](https://laravel.com/rust) and render them in Vue, React, or Svelte with a single `<Form>` component.**

Define your fields, layout, and validation rules in Rust. The package handles rendering and validation, so you don't have to build and maintain the same form logic separately on the frontend.

Whether you're creating a simple contact form or a multi-step wizard, Laravel Inertia Forms helps you build forms with less repetitive code.

This is the Rust port of [erag/inertia-forms](https://github.com/eramitgupta/laravel-Inertia-forms) for PHP Laravel. It uses the same frontend packages, and the same field names and methods, written the Rust way: `TextInput::make("name").label("Name").required()`.

[Documentation](https://erag.in/laravel-inertia-forms/) · [Live Demo](https://erag.in/laravel-inertia-forms/demo.html) · [PHP package](https://github.com/eramitgupta/laravel-Inertia-forms) · [Sponsor](https://github.com/sponsors/eramitgupta)

</div>

---

## Why Laravel Inertia Forms?

Building forms with Laravel for Rust and a JavaScript frontend often means managing the same information in multiple places.

You define the fields in your frontend components, write validation rules in Rust, handle errors, and keep everything in sync whenever something changes.

Laravel Inertia Forms takes a different approach.

You define your form in Rust, and the package takes care of rendering it in Vue, React, or Svelte. Your validation rules stay on the server, and the frontend handles displaying fields, errors, and user interactions.

This makes forms easier to build, update, and maintain, especially as your application grows.

## Features

- 🧩 **Define forms in Rust** — Keep your fields, layout, validation, and submit route together in one form struct.
- 📝 **22 field types** — Includes text, textarea, hidden, combobox, radio, checkbox, checkbox group, toggle, date, date range, time, color, slider, file upload, tags, key-value, repeater, blocks, link, slug, one-time code, chat composer, and submit buttons. You can also add headings, text, callouts, and separators.
- ⚡ **Vue, React, and Svelte support** — Use the same Rust form definition with any of the three frontend frameworks.
- ✅ **Laravel for Rust validation** — Define rules directly on your fields using methods like `required()` and `email()`, and validate requests with `form.validate(&mut request).await?`.
- 👁️ **Conditional fields** — Show or hide fields based on other values using `visible_when()` and `hidden_when()`. Conditions also apply during validation.
- 🔐 **Field authorization** — Control which fields users can access with `authorized_when()`. Unauthorized fields and their validation rules are excluded.
- 🔗 **Model binding** — Use `.bind(&user)?` to populate forms from an existing model, or anything that serializes to JSON.
- 🪜 **Multi-step forms** — Build wizards with a stepper and server-side validation for each step.
- 📐 **Flexible layouts** — Organize forms using fieldsets, grid columns, legends, and icons.
- 🎯 **Multiple form actions** — Add submit buttons with different styles, sizes, icons, and `intent()` values. Use `disable_until_dirty()` when an action should only be available after changes.
- 🎨 **200+ built-in icons** — Use icons without installing a separate icon library. Only the SVG icons you use are sent to the frontend. Custom icons can be registered with `Icon::register()`.
- 🧱 **Custom fields** — Create your own Rust field types by implementing the `Field` trait, with matching Vue, React, or Svelte components.
- 🌗 **Accessible and customizable** — Supports labels, ARIA attributes, focus handling, dark mode, accent colors, and Tailwind CSS 4.
- 🛠️ **Developer tools** — Includes `laravel` commands to install the package and generate form structs.

---

## Installation

**1. Add the crate.** The library is imported as `erag_inertia_forms`.

```sh
cargo add laravel-rust-inertia-forms
```

**2. Register the service provider** in `src/app.rs`. It reads the settings, adds the remote search and wizard step routes, and registers the commands. Register each form that has a remote select or is a wizard, so those routes can find it.

Give each of those forms a `KEY`. The form's encrypted token holds only that key, so renaming or moving the struct doesn't break pages that are already open. The application fails to boot if a registered form has no key, or if two registered forms share one.

```rust
# mod forms {
#     use erag_inertia_forms::prelude::*;
#     #[derive(Default)]
#     pub struct OnboardingForm;
#     impl Form for OnboardingForm {
#         const KEY: &str = "onboarding";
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

**3. Run the installation command.** It publishes the config file to `src/config/inertia_forms.rs` and shows how to load it and how to set up the frontend.

```sh
laravel erag:install-inertia-forms
```

**4. Install the frontend package** for the framework you're using.

**Vue**

```sh
npm install @erag/inertia-forms-vue
```

**React**

```sh
npm install @erag/inertia-forms-react
```

**Svelte**

```sh
npm install @erag/inertia-forms-svelte
```

You only need the frontend package for your chosen framework. Let Tailwind CSS scan it in `resources/css/app.css`:

```css
@source "../../node_modules/@erag/inertia-forms-react/dist";
```

For setup instructions and usage examples, check the [official documentation](https://erag.in/laravel-inertia-forms/).

---

## How It Works

Laravel Inertia Forms connects your Rust form definitions with frontend components.

The general workflow is simple:

1. **Define your form in Rust.** Add the fields, validation rules, layout, and submission details to a form struct.
2. **Render it on the frontend.** Use the `<Form>` component in Vue, React, or Svelte.
3. **Handle user input.** The frontend takes care of displaying the fields and handling interactions.
4. **Validate with Laravel for Rust.** Validation rules defined in your form are used when processing the request.
5. **Display validation errors.** The form can show errors returned from the server without manually rebuilding the validation logic.

```rust
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Select, Submit, TextInput};
use erag_inertia_forms::prelude::*;
use laravel::http::{Redirect, Request};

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

pub async fn store(mut request: Request) -> laravel::Result<Redirect> {
    let contact = ContactForm::make().validate(&mut request).await?;
    // Save `contact`…
    Ok(Redirect::back())
}
```

You can also use the same form definition for editing existing records, conditional fields, and multi-step workflows.

The idea is to keep your form logic in one place while letting your frontend framework handle the user interface.

---

## Built for Different Types of Forms

Not every form is a simple collection of text inputs.

Some forms need searchable dropdowns, file uploads, repeated groups of fields, or multiple steps.

Laravel Inertia Forms supports these use cases without requiring you to write a completely separate form system.

### Conditional Fields

Use `visible_when()` and `hidden_when()` to control which fields appear based on the values entered by the user.

These conditions also affect validation, so hidden fields don't have to be handled separately.

### Multi-Step Forms

Break longer forms into smaller steps using the built-in wizard support.

Each step can be validated on the server before moving forward. Give a wizard form a `KEY` and register it with `.form::<F>()`, as in step 2 of the installation.

### Model Binding

When editing existing data, use `.bind(&user)?` to populate the form from your model.

This allows you to reuse form definitions instead of maintaining separate structures for creating and editing records.

### Custom Fields

If the built-in fields don't cover your requirements, you can create custom field types by implementing the `Field` trait, and their frontend components.

This lets you extend the package while keeping the same form-building approach.

---

## Translations

Text is translated in two places, depending on who renders it.

### Laravel for Rust: package messages

Validation messages and attribute names that the package writes itself (a required Composer, `KeyValue` rows, Link schemes, Slug and OTP formats, and so on) live in the `translations` of the package's config. Change the ones you need in `src/app.rs`; the rest keep their English text:

```rust
use erag_inertia_forms::Config;
use laravel::foundation::ApplicationBuilder;

fn configure(app: ApplicationBuilder) -> ApplicationBuilder {
    app.with_config(|config, _| {
        let text = &mut config.section_mut::<Config>().translations;
        text.composer_required = "Schrijf een bericht of voeg een bestand toe.".into();
    })
}
```

### Frontend: component text

Buttons, placeholders, empty states, aria labels, calendar names and the other text the components render are translated in the browser. Call `setTranslations()` once, for example in your app entry file. It merges your text over the English defaults, and calling it again (say, after the user switches language) updates every rendered form.

```ts
import { setTranslations, type TranslationValue } from '@erag/inertia-forms-react'; // or -vue / -svelte

setTranslations({
    action_cancel: 'Annuleren',
    action_delete: 'Verwijderen',
    file_upload_click_to_upload: 'Klik om te uploaden',
    option_no_results: 'Geen resultaten gevonden',
    repeater_add: ':name toevoegen',
});
```

Replacement tokens work like Laravel's: `:name` is replaced as is, `:Name` with a capital first letter and `:NAME` in upper case. A value can also be a function that receives the parameters, which is handy for number formatting or plural rules:

```ts
const wizardProgress: TranslationValue = ({ current, total }) => {
    const number = new Intl.NumberFormat('nl-NL');
    return `Stap ${number.format(Number(current))} van ${number.format(Number(total))}`;
};

setTranslations({ wizard_progress: wizardProgress });
```

`resetTranslations()` goes back to English, a key you leave out keeps its English default, and a key the package does not know shows the key itself. The full list of keys, their English defaults and parameters is in [`packages/core/TRANSLATION_KEYS.md`](https://github.com/eramitgupta/laravel-Inertia-forms/blob/main/packages/core/TRANSLATION_KEYS.md).

Built-in button text such as the wizard's Continue / Back, the Composer's Send, and the add buttons of Repeater, Blocks and `KeyValue` comes from these frontend keys unless you set your own in Rust (`add_action_label()`, `send_label()`, `Settings::next_label()`).

### Your own copy

Labels, placeholders, help text, step titles and other text you write in the form struct belong to your app. Pass them in from wherever your app keeps its own text.

---

## Commands

| Command | Description |
| --- | --- |
| `laravel erag:install-inertia-forms` | Publishes the config file to `src/config/inertia_forms.rs` and shows the next steps. Add `--force` to replace a published file. |
| `laravel make:form CreateUserForm` | Creates `src/forms/create_user_form.rs` from a stub, with the key `create_user_form`, and adds it to `src/forms/mod.rs`. |

---

## Documentation

The documentation covers installation, form definitions, validation, conditional fields, authorization, layouts, custom components, and more.

**[Read the Official Documentation →](https://erag.in/laravel-inertia-forms/)**

You can also explore the [Live Demo](https://erag.in/laravel-inertia-forms/demo.html) to see the available fields and form features in action.

---

## Support

If Laravel Inertia Forms for Rust is useful in your project, consider giving the repository a star.

It helps other Laravel for Rust developers discover the package and supports its continued development.

⭐ **[Star Laravel Inertia Forms for Rust on GitHub](https://github.com/eramitgupta/laravel-rust-inertia-forms)**

---

## License

MIT License © [eramitgupta](https://github.com/eramitgupta)
