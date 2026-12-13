//! Remote selects: what they render, the search endpoint, and validation against real records.

use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields::Select;
use erag_inertia_forms::prelude::*;
use laravel::Application;
use laravel::testing::prelude::*;
use laravel::validation::Rule;
use serde_json::{Value, json};

use crate::common::forms::{AuthorForm, ForbiddenAuthorForm};
use crate::common::{self, assert_golden, errors, form, request, submit, validated};

const SEARCH: &str = "/_inertia-forms/search";

fn morgan() -> Value {
    json!({"value": 3, "label": "Morgan Vale", "description": "morgan@example.test", "disabled": false})
}

#[laravel::test(app = common::create)]
async fn the_search_endpoint_and_only_the_selected_option_render(_app: Application) {
    let bound = AuthorForm::make().bind(&json!({"author_id": 3})).unwrap();
    let props = bound.to_props(&request()).await.unwrap();
    let field = &props["fieldsets"][0]["fields"][0];
    let token = field["search"]["token"].as_str().unwrap();

    assert_eq!(field["searchable"], true);
    assert_eq!(field["search"]["url"], "http://localhost/_inertia-forms/search");
    assert_eq!(field["search"]["field"], "author_id");
    assert_eq!(laravel::crypt::decrypt_string(token).unwrap(), AuthorForm::KEY);
    assert_eq!(field["options"], json!([morgan()]));

    let unbound = AuthorForm::make().to_props(&request()).await.unwrap();
    assert_eq!(unbound["fieldsets"][0]["fields"][0]["options"], json!([]));
}

#[test]
fn local_selects_are_unchanged() {
    let schema = Select::make("plan").options([("a", "A")]).schema();

    assert_eq!(schema["search"], Value::Null);
    assert_eq!(
        schema["options"],
        json!([{"value": "a", "label": "A", "description": null, "disabled": false}])
    );
}

#[laravel::test(app = common::create)]
async fn the_search_endpoint_returns_matching_options(app: Application) {
    let token = AuthorForm::make().token().unwrap();

    let matching = app
        .post(SEARCH)
        .json(json!({"form": token, "field": "author_id", "search": "mor"}))
        .await;
    matching.assert_ok();
    assert_eq!(matching.json(), json!({"options": [morgan()]}));

    let all = app
        .post(SEARCH)
        .json(json!({"form": token, "field": "author_id"}))
        .await;
    all.assert_ok();
    assert_eq!(all.json()["options"].as_array().unwrap().len(), 3);
}

#[laravel::test(app = common::create)]
async fn bad_tokens_unknown_keys_unknown_fields_and_forbidden_forms_are_rejected(app: Application) {
    let token = AuthorForm::make().token().unwrap();
    let other = laravel::crypt::encrypt_string("not-a-registered-form").unwrap();
    let type_name = laravel::crypt::encrypt_string(std::any::type_name::<AuthorForm>()).unwrap();
    let search = |input: Value| app.post(SEARCH).json(input);

    search(json!({"form": "tampered", "field": "author_id"}))
        .await
        .assert_not_found();
    search(json!({"form": other, "field": "author_id"}))
        .await
        .assert_not_found();
    search(json!({"form": type_name, "field": "author_id"}))
        .await
        .assert_not_found();
    search(json!({"form": token, "field": "missing"}))
        .await
        .assert_not_found();
    search(json!({ "form": token })).await.assert_unprocessable();

    let forbidden = ForbiddenAuthorForm::make().token().unwrap();
    search(json!({"form": forbidden, "field": "author_id"}))
        .await
        .assert_forbidden();
}

#[laravel::test(app = common::create)]
async fn submitted_values_are_checked_against_the_real_records(_app: Application) {
    let form = AuthorForm::make();

    assert_eq!(validated(&form, json!({"author_id": "2"})).await["author_id"], "2");
    assert_eq!(
        errors(&form, json!({"author_id": 99})).await["author_id"][0],
        "The selected Author is invalid."
    );
    assert_golden(
        "fixtures/author_form_errors",
        &submit(&form, &json!({"author_id": 99})).await,
    );
}

#[test]
fn a_remote_select_without_selected_options_has_no_options_rule() {
    let form = form(|| {
        fields![
            Select::make("tag")
                .search_using(|_search: String| async { Vec::<SelectOption>::new() })
                .rule(Rule::alpha_num())
        ]
    });

    assert_eq!(form.rules(&json!({})).names("tag"), Some(vec!["nullable", "custom"]));
}
