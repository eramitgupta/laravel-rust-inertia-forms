//! Wizards: their settings, the steps a submission shows, and the step check endpoint.

use erag_inertia_forms::prelude::*;
use laravel::Application;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::common::forms::OnboardingForm;
use crate::common::{self, request};

const STEP: &str = "/_inertia-forms/validate-step";

#[laravel::test(app = common::create)]
async fn wizard_settings_and_step_icons_render(_app: Application) {
    let props = OnboardingForm::make().to_props(&request()).await.unwrap();

    assert_eq!(
        props["wizard"],
        json!({
            "nextLabel": null,
            "backLabel": null,
            "validateUrl": "http://localhost/_inertia-forms/validate-step",
            "token": props["wizard"]["token"],
        })
    );
    assert_eq!(props["fieldsets"][0]["icon"], "user");

    let without = OnboardingForm::make().wizard(false).to_props(&request()).await.unwrap();
    assert_eq!(without["wizard"], Value::Null);
}

#[test]
fn the_steps_are_the_visible_fieldsets_with_fields() {
    let form = OnboardingForm::make();
    let legends: Vec<Value> = form
        .wizard_steps(&json!({}))
        .iter()
        .map(|fieldset| fieldset.schema()["legend"].clone())
        .collect();

    assert_eq!(legends, [json!("Account"), json!("Profile")]);
    assert_eq!(form.wizard_steps(&json!({"company": "Acme"})).len(), 3);
}

#[laravel::test(app = common::create)]
async fn each_step_is_checked_through_the_endpoint(app: Application) {
    let token = OnboardingForm::make().token().unwrap();
    let check = |step: i64, data: Value| app.post(STEP).json(json!({"form": token, "step": step, "data": data}));

    check(0, json!({"name": "Jane"}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"])
        .assert_valid(&["company"]);
    check(0, json!({"name": "Jane", "email": "jane@example.test"}))
        .await
        .assert_no_content();
    // Fields that send files wait for the final submit.
    check(1, json!({"company": "Acme"})).await.assert_no_content();
    check(2, json!({"company": "Acme", "bio": "x".repeat(30)}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["bio"]);
    app.post(STEP)
        .json(json!({"form": "tampered", "step": 0}))
        .await
        .assert_not_found();
}
