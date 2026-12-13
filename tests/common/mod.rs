//! Shared test helpers, in the package guide's shape: `configure()` and `create()` build the test
//! application, with the provider registered and two host routes for forms to point at.

#![allow(dead_code)]

pub mod forms;

use std::path::Path;

use erag_inertia_forms::prelude::*;
use erag_inertia_forms::{FormInstance, InertiaFormsServiceProvider};
use forms::{AuthorForm, ContactForm, ForbiddenAuthorForm, OnboardingForm};
use laravel::Application;
use laravel::axum::body::Body;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Request, StatusCode};
use laravel::validation::ValidationError;
use serde_json::{Map, Value, json};

/// The test application: the package's provider with the test forms registered, and the host
/// routes `POST /contacts`, `PUT /contacts/{contact}`, `POST /validate-test` and
/// `POST /uploads/{kind}`.
pub fn configure() -> ApplicationBuilder {
    configure_at(Path::new(env!("CARGO_MANIFEST_DIR")))
}

/// The test application, with `base_path` as the application's folder.
pub fn configure_at(base_path: &Path) -> ApplicationBuilder {
    Application::configure()
        .for_testing(base_path)
        .with_env("APP_URL", "http://localhost")
        .with_providers(|providers| {
            providers.add(
                InertiaFormsServiceProvider::new()
                    .form::<ContactForm>()
                    .form::<AuthorForm>()
                    .form::<ForbiddenAuthorForm>()
                    .form::<OnboardingForm>(),
            );
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/contacts", contacts::store);
                route.put("/contacts/{contact}", contacts::update);
                route.post("/validate-test", contacts::validate);
                route.post("/uploads/{kind}", uploads::store);
            });
        })
}

/// A request with nothing in it, for rendering forms outside a handler.
pub fn request() -> Request {
    Request::from_http(laravel::axum::http::Request::new(Body::empty()))
}

/// A form with the fields `fields` builds, sent to `/x`, with optional custom messages and
/// attribute names.
pub struct Inline {
    fields: Box<dyn Fn() -> Vec<Item> + Send + Sync>,
    pub messages: Vec<(String, String)>,
    pub attributes: Vec<(String, String)>,
}

impl Form for Inline {
    fn fields(&self) -> Vec<Item> {
        (self.fields)()
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/x")
    }

    fn messages(&self) -> Vec<(String, String)> {
        self.messages.clone()
    }

    fn attributes(&self) -> Vec<(String, String)> {
        self.attributes.clone()
    }
}

/// An [`Inline`] form.
pub fn inline(fields: impl Fn() -> Vec<Item> + Send + Sync + 'static) -> Inline {
    Inline {
        fields: Box::new(fields),
        messages: Vec::new(),
        attributes: Vec::new(),
    }
}

/// An [`Inline`] form, ready to validate.
pub fn form(fields: impl Fn() -> Vec<Item> + Send + Sync + 'static) -> FormInstance<Inline> {
    FormInstance::new(inline(fields))
}

/// The result of validating `input` as the contract files record it: `{"validated": …}` or
/// `{"errors": …}`.
pub async fn submit<F: Form>(form: &FormInstance<F>, input: &Value) -> Value {
    let input = input.as_object().cloned().unwrap_or_default();
    match form.validate_input(input).await {
        Ok(validated) => json!({ "validated": validated }),
        Err(ValidationError::Invalid(errors)) => json!({ "errors": errors.errors() }),
        Err(ValidationError::Failed(error)) => panic!("validation failed to run: {error}"),
    }
}

/// The errors of validating `input`, or none when it's valid.
pub async fn errors<F: Form>(form: &FormInstance<F>, input: Value) -> Map<String, Value> {
    submit(form, &input).await["errors"]
        .as_object()
        .cloned()
        .unwrap_or_default()
}

/// The values of validating `input`, which must be valid.
pub async fn validated<F: Form>(form: &FormInstance<F>, input: Value) -> Value {
    let result = submit(form, &input).await;
    assert!(result.get("errors").is_none(), "unexpected errors: {}", pretty(&result));
    result["validated"].clone()
}

#[must_use]
pub fn create() -> Application {
    configure().create()
}

/// The host application's contact handlers, which forms send to.
pub mod contacts {
    use erag_inertia_forms::prelude::*;
    use laravel::http::{Json, Request};
    use serde_json::{Map, Value};

    use super::StatusCode;
    use super::forms::ContactForm;

    pub async fn store() -> StatusCode {
        StatusCode::NO_CONTENT
    }

    pub async fn update() -> StatusCode {
        StatusCode::NO_CONTENT
    }

    /// Validates the contact form and answers with the valid values.
    pub async fn validate(mut request: Request) -> laravel::Result<Json<Map<String, Value>>> {
        Ok(Json(ContactForm::make().validate(&mut request).await?))
    }
}

/// Forms with file uploads, which validate multipart requests.
pub mod uploads {
    use erag_inertia_forms::FormInstance;
    use erag_inertia_forms::fields::{Block, Blocks, Composer, FileUpload, TextInput};
    use erag_inertia_forms::prelude::*;
    use laravel::http::{Json, Request};
    use laravel::routing::Params;
    use serde_json::{Map, Value};

    use super::Inline;

    /// The form named `kind`: `gallery` (blocks with an image), `composer` (a reply with
    /// attachments) or `note` (a reply without them).
    pub fn form(kind: &str) -> FormInstance<Inline> {
        match kind {
            "gallery" => super::form(|| {
                fields![Blocks::make("gallery").blocks(vec![Block::make("image").fields(fields![
                    FileUpload::make("file").image().required(),
                    TextInput::make("caption"),
                ])])]
            }),
            "composer" => super::form(|| fields![composer()]),
            "note" => super::form(|| fields![Composer::make("note")]),
            other => panic!("no upload form named {other}"),
        }
    }

    /// The composer of the `composer` form.
    pub fn composer() -> Composer {
        Composer::make("reply")
            .required()
            .accept(["pdf", "png"])
            .max_files(2)
            .max_size(1024)
            .quick_replies(["Thanks!"])
    }

    /// Validates the form named in the URL and answers with the valid values.
    pub async fn store(
        Params(kind): Params<String>,
        mut request: Request,
    ) -> laravel::Result<Json<Map<String, Value>>> {
        Ok(Json(form(&kind).validate(&mut request).await?))
    }
}

/// A file of the JSON contract in `tests/contract/`, such as `fixtures/contact_form`.
pub fn golden(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/contract")
        .join(format!("{name}.json"));
    let json = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&json).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

/// Asserts that `actual` matches the contract file `name`.
#[track_caller]
pub fn assert_golden(name: &str, actual: &Value) {
    assert_matches(name, actual, &golden(name));
}

/// Asserts that `actual` matches `expected`, ignoring encrypted tokens and the numbers in display
/// field names, and prints both as pretty JSON when they differ.
#[track_caller]
pub fn assert_matches(what: &str, actual: &Value, expected: &Value) {
    let (actual, expected) = (scrub(actual), scrub(expected));
    assert!(
        actual == expected,
        "{what} doesn't match the contract.\n--- actual\n{}\n--- expected\n{}",
        pretty(&actual),
        pretty(&expected),
    );
}

/// The value with encrypted tokens replaced by `<token>`, and the numbers of display fields'
/// names and labels by `N`, since they change from run to run.
pub fn scrub(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| {
                    let value = if key == "token" && value.is_string() {
                        "<token>".into()
                    } else {
                        scrub(value)
                    };
                    (display_name(key), value)
                })
                .collect::<Map<_, _>>(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(scrub).collect()),
        Value::String(text) => Value::String(display_name(text)),
        other => other.clone(),
    }
}

fn display_name(text: &str) -> String {
    for prefix in ["_display_", "Display "] {
        if let Some(rest) = text.strip_prefix(prefix) {
            let digits = rest.chars().take_while(char::is_ascii_digit).count();
            if digits > 0 {
                return format!("{prefix}N{}", &rest[digits..]);
            }
        }
    }
    text.to_owned()
}

pub fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}
