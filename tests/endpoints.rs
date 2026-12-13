//! The remote select search, the wizard step check and a form validated in a handler answer as
//! the files in `tests/contract/endpoints/` record.

mod common;

use common::forms::{AuthorForm, ContactForm, ForbiddenAuthorForm, OnboardingForm};
use common::{assert_matches, golden};
use erag_inertia_forms::prelude::*;
use laravel::Application;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Map, Value, json};

const SEARCH: &str = "/_inertia-forms/search";
const STEP: &str = "/_inertia-forms/validate-step";

/// The response as the contract records it: its status, content type and body. The message of a
/// `403` or `404` is left out, since the browser packages only read the status.
fn record(response: &TestResponse) -> Value {
    let status = response.status().as_u16();
    let body = match status {
        204 => Value::Null,
        _ => response.json(),
    };
    without_message(&json!({
        "status": status,
        "contentType": response.header("content-type"),
        "body": body,
    }))
}

fn without_message(response: &Value) -> Value {
    let mut response = response.clone();
    if matches!(response["status"].as_u64(), Some(403 | 404)) {
        response["body"] = Value::Null;
    }
    response
}

/// The recorded request with its placeholders filled in: the form's token, the token of
/// something that isn't a form, and a 256-character search.
fn request(recorded: &Value, token: &str) -> Value {
    let Some(input) = recorded.as_object() else {
        return json!({});
    };
    let input: Map<String, Value> = input
        .iter()
        .map(|(key, value)| {
            let value = match value.as_str() {
                Some("<token>") => token.into(),
                Some("<token of a type that is not a form>") => {
                    laravel::crypt::encrypt_string("not-a-registered-form").unwrap().into()
                }
                Some("<ContactForm token>") => ContactForm::make().token().unwrap().into(),
                Some("256 x") => "x".repeat(256).into(),
                _ => value.clone(),
            };
            (key.clone(), value)
        })
        .collect();
    Value::Object(input)
}

/// Sends each recorded request to `uri` and checks its response.
async fn check_all(app: &Application, uri: &str, file: &str, token: &str) {
    for (name, case) in golden(file).as_object().unwrap() {
        let response = app.post(uri).json(request(&case["request"], token)).await;

        assert_matches(
            &format!("{file} {name}"),
            &record(&response),
            &without_message(&case["response"]),
        );
    }
}

#[laravel::test(app = common::create)]
async fn forms_point_at_the_routes(_app: Application) {
    let request = common::request();
    let author = AuthorForm::make().to_props(&request).await.unwrap();
    let onboarding = OnboardingForm::make().to_props(&request).await.unwrap();
    let routes = json!({
        "search": author["fieldsets"][0]["fields"][0]["search"]["url"],
        "validateStep": onboarding["wizard"]["validateUrl"],
    });

    assert_matches("routes", &routes, &golden("endpoints/routes"));
}

#[laravel::test(app = common::create)]
async fn remote_selects_search_their_options(app: Application) {
    let token = AuthorForm::make().token().unwrap();

    check_all(&app, SEARCH, "endpoints/search", &token).await;
}

#[laravel::test(app = common::create)]
async fn a_form_that_isnt_authorized_cant_be_searched(app: Application) {
    let token = ForbiddenAuthorForm::make().token().unwrap();
    let response = app
        .post(SEARCH)
        .json(json!({"form": token, "field": "author_id"}))
        .await;

    assert_matches(
        "search forbidden",
        &record(&response),
        &without_message(&golden("endpoints/search_forbidden")),
    );
}

#[laravel::test(app = common::create)]
async fn wizard_steps_are_checked(app: Application) {
    let token = OnboardingForm::make().token().unwrap();

    check_all(&app, STEP, "endpoints/validate_step", &token).await;
}

#[laravel::test(app = common::create)]
async fn a_handler_validates_a_form(app: Application) {
    let recorded = golden("endpoints/validate_attribute");
    let invalid = app.post("/validate-test").json(json!({"name": "Amit"})).await;
    let valid = app
        .post("/validate-test")
        .json(json!({"name": "Amit", "email": "amit@example.com", "contact_method": "email", "terms": true}))
        .await;

    assert_matches("invalid", &record(&invalid), &recorded["invalid_json"]);
    assert_matches("valid", &record(&valid), &recorded["valid_json"]);
}

#[laravel::test(app = common::create)]
async fn a_browser_form_redirects_back_with_errors(app: Application) {
    app.post("/validate-test")
        .form([("name", "Amit")])
        .await
        .assert_redirect()
        .assert_invalid(&["email", "terms"]);
}
