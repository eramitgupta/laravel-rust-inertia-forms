//! Form validation: the rules of visible fields, labels in messages, option, list and file rules,
//! switches, disabled options, visibility, dates and tags.

use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields::{
    Checkbox, CheckboxGroup, DatePicker, FileUpload, Select, TagsInput, TextInput, Toggle,
};
use erag_inertia_forms::prelude::*;
use laravel::Application;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::common::forms::ContactForm;
use crate::common::{self, assert_golden, errors, form, submit, validated};

#[test]
fn only_visible_fields_have_rules() {
    let form = ContactForm::make();
    let rules = form.rules(&json!({"contact_method": "email"}));
    let paths: Vec<&str> = rules.paths().collect();

    for path in ["name", "email", "contact_method", "plan", "terms"] {
        assert!(paths.contains(&path), "{path} has rules");
    }
    assert!(!paths.contains(&"phone"));
    assert_eq!(rules.names("name"), Some(vec!["required", "string", "max_length"]));
    assert_eq!(rules.names("email"), Some(vec!["required", "string", "email"]));
    assert!(form.rules(&json!({"contact_method": "phone"})).names("phone").is_some());
}

#[laravel::test(app = common::create)]
async fn only_the_values_of_visible_fields_come_back(_app: Application) {
    let input = json!({
        "name": "Amit",
        "email": "amit@example.com",
        "contact_method": "email",
        "phone": "ignored while hidden",
        "plan": "team",
        "terms": true,
        "is_admin": true,
    });

    assert_golden(
        "fixtures/contact_form_validated",
        &submit(&ContactForm::make(), &input).await,
    );
}

#[laravel::test(app = common::create)]
async fn messages_use_the_labels(_app: Application) {
    let input = json!({"contact_method": "phone", "plan": "gold"});

    assert_golden(
        "fixtures/contact_form_errors",
        &submit(&ContactForm::make(), &input).await,
    );
}

#[test]
fn options_lists_and_files_have_their_rules() {
    let form = form(|| {
        fields![
            Select::make("tags").multiple().options(["a", "b"]),
            FileUpload::make("avatar").image().max_size(1024),
            FileUpload::make("documents").multiple().accept(["pdf"]).max_files(3),
            TextInput::make("age").number().min(18),
        ]
    });
    let rules = form.rules(&json!({}));

    assert_eq!(rules.names("tags"), Some(vec!["nullable", "array"]));
    assert_eq!(rules.names("tags.*"), Some(vec!["one_of"]));
    assert_eq!(rules.names("avatar"), Some(vec!["nullable", "image", "max_kilobytes"]));
    assert_eq!(rules.names("documents"), Some(vec!["nullable", "array", "max_items"]));
    assert_eq!(rules.names("documents.*"), Some(vec!["file", "extensions"]));
    assert_eq!(rules.names("age"), Some(vec!["nullable", "numeric", "min_value"]));
    assert!(form.has_files());
}

#[laravel::test(app = common::create)]
async fn a_handler_validates_a_form(app: Application) {
    app.post("/validate-test")
        .json(json!({"name": "Amit"}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email", "terms"]);
    app.post("/validate-test")
        .json(json!({"name": "Amit", "email": "amit@example.com", "contact_method": "email", "terms": true}))
        .await
        .assert_ok()
        .assert_json(json!({"name": "Amit", "terms": true}));
}

#[laravel::test(app = common::create)]
async fn required_checkboxes_and_toggles_must_be_on(_app: Application) {
    let form = form(|| {
        fields![
            Checkbox::make("terms").required(),
            Toggle::make("status").true_value("on").false_value("off").required(),
        ]
    });
    let rules = form.rules(&json!({}));

    assert_eq!(rules.names("terms"), Some(vec!["required", "accepted"]));
    assert_eq!(rules.names("status"), Some(vec!["required", "one_of"]));
    assert!(
        errors(&form, json!({"terms": true, "status": "off"}))
            .await
            .contains_key("status")
    );
    assert!(errors(&form, json!({"terms": true, "status": "on"})).await.is_empty());
}

#[laravel::test(app = common::create)]
async fn disabled_options_are_rejected(_app: Application) {
    let form = form(|| {
        fields![Select::make("plan").options([
            SelectOption::new("free", "Free"),
            SelectOption::new("legacy", "Legacy").disabled(true),
        ])]
    });

    assert_eq!(form.rules(&json!({})).names("plan"), Some(vec!["nullable", "one_of"]));
    assert_eq!(
        errors(&form, json!({"plan": "legacy"})).await["plan"][0],
        "The selected Plan is invalid."
    );
    assert!(errors(&form, json!({"plan": "free"})).await.is_empty());
}

#[laravel::test(app = common::create)]
async fn visibility_reads_the_submitted_lists_not_the_bound_ones(_app: Application) {
    let form = form(|| {
        fields![
            CheckboxGroup::make("tags").options(["a", "b", "c"]),
            TextInput::make("reason")
                .required()
                .visible_when("tags", Op::Contains.value("b")),
        ]
    })
    .bind(&json!({"tags": ["a", "b"]}))
    .unwrap();

    assert_eq!(validated(&form, json!({"tags": ["c"]})).await, json!({"tags": ["c"]}));
}

#[laravel::test(app = common::create)]
async fn date_limits_apply_to_dates_with_a_time(_app: Application) {
    let starts_at = || DatePicker::make("starts_at").min_date("2026-01-01T09:30").with_time();
    let form = form(move || fields![starts_at()]);

    assert_eq!(starts_at().schema()["minDate"], "2026-01-01T09:30");
    assert!(
        form.rules(&json!({}))
            .names("starts_at")
            .unwrap()
            .contains(&"after_or_equal")
    );
    assert_eq!(
        errors(&form, json!({"starts_at": "2026-01-01T09:00"})).await["starts_at"][0],
        "The Starts at field must be a date after or equal to 2026-01-01T09:30."
    );
    assert!(errors(&form, json!({"starts_at": "2026-01-01T10:00"})).await.is_empty());
}

#[laravel::test(app = common::create)]
async fn date_ranges_and_tags_are_checked(_app: Application) {
    let form = form(|| {
        fields![
            DatePicker::make("stay").range().required(),
            TagsInput::make("tags").max_tags(2).max_tag_length(10),
        ]
    });

    let invalid = errors(
        &form,
        json!({"stay": {"start": "2026-10-22", "end": "2026-10-18"}, "tags": ["a", "a", "b"]}),
    )
    .await;
    assert!(!invalid.is_empty());

    let valid = json!({"stay": {"start": "2026-10-18", "end": "2026-10-22"}, "tags": ["carry-on", "travel"]});
    assert_eq!(validated(&form, valid.clone()).await, valid);
}
