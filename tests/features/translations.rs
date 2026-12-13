//! The package's messages and labels: English by default, changed in the application's config,
//! and the browser's own text left for the browser packages to translate.

use erag_inertia_forms::fields::{Block, Blocks, Composer, KeyValue, OtpInput, Repeater, TextInput};
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::{Config, Translations};
use laravel::Application;
use serde_json::{Value, json};

use crate::common::forms::OnboardingForm;
use crate::common::{self, errors, form, inline, request};

#[test]
fn the_package_has_english_messages() {
    let translations = Translations::default();

    assert_eq!(translations.composer_required, "Write a message or attach a file.");
    assert_eq!(translations.key_value_key, "Key");
    assert_eq!(translations.otp_numeric, "The :attribute may only contain numbers.");
}

fn german() -> Application {
    common::configure()
        .with_config(|config, _| {
            let translations = &mut config.section_mut::<Config>().translations;
            translations.composer_required = "Schreib eine Nachricht oder hänge eine Datei an.".into();
            translations.key_value_key = "Schlüssel".into();
            translations.key_value_cell_attribute = ":label – :column (Zeile :position)".into();
            translations.key_value_key_required_with =
                "Das Feld :attribute ist erforderlich, wenn ein Wert ausgefüllt ist.".into();
        })
        .create()
}

#[laravel::test(app = german)]
async fn messages_changed_in_the_config_are_used(_app: Application) {
    let composer = errors(
        &form(|| fields![Composer::make("reply").required()]),
        json!({"reply": {"message": ""}}),
    )
    .await;
    let key_value = errors(
        &form(|| fields![KeyValue::make("metadata").label("Metadaten")]),
        json!({"metadata": [{"key": "", "value": "x"}]}),
    )
    .await;

    assert_eq!(composer["reply"][0], "Schreib eine Nachricht oder hänge eine Datei an.");
    assert_eq!(
        key_value["metadata.0.key"][0],
        "Das Feld Metadaten – schlüssel (Zeile 1) ist erforderlich, wenn ein Wert ausgefüllt ist."
    );
}

fn dutch() -> Application {
    common::configure()
        .with_config(|config, _| {
            config.section_mut::<Config>().translations.otp_size =
                "De :attribute moet :length tekens lang zijn.".into();
        })
        .create()
}

#[laravel::test(app = dutch)]
async fn messages_left_unchanged_stay_english(_app: Application) {
    let form = form(|| fields![TextInput::make("name"), OtpInput::make("code").label("Code")]);

    assert_eq!(
        errors(&form, json!({"code": "12"})).await["code"],
        json!(["De Code moet 6 tekens lang zijn."])
    );
    assert_eq!(
        errors(&form, json!({"code": "12345a"})).await["code"],
        json!(["The Code may only contain numbers."])
    );
}

#[laravel::test(app = common::create)]
async fn the_browser_text_is_null_so_the_browser_packages_translate_it(_app: Application) {
    let key_value = KeyValue::make("meta").schema();
    let wizard = OnboardingForm::make().to_props(&request()).await.unwrap()["wizard"].clone();

    assert_eq!(
        Blocks::make("body").blocks(vec![Block::make("section")]).schema()["addActionLabel"],
        Value::Null
    );
    assert_eq!(
        Repeater::make("links").item_label("Link").schema()["addActionLabel"],
        Value::Null
    );
    assert_eq!(key_value["keyLabel"], Value::Null);
    assert_eq!(key_value["valueLabel"], Value::Null);
    assert_eq!(key_value["addActionLabel"], Value::Null);
    assert_eq!(Composer::make("reply").schema()["sendLabel"], Value::Null);
    assert_eq!(wizard["nextLabel"], Value::Null);
    assert_eq!(wizard["backLabel"], Value::Null);
}

#[laravel::test(app = common::create)]
async fn labels_the_developer_sets_are_kept(_app: Application) {
    let key_value = KeyValue::make("meta")
        .key_label("Header")
        .value_label("Content")
        .schema();
    let wizard = OnboardingForm::make()
        .next_label("Next")
        .back_label("Previous")
        .to_props(&request())
        .await
        .unwrap()["wizard"]
        .clone();

    assert_eq!(
        Blocks::make("body").add_action_label("Add section").schema()["addActionLabel"],
        "Add section"
    );
    assert_eq!(
        Repeater::make("links").add_action_label("New link").schema()["addActionLabel"],
        "New link"
    );
    assert_eq!(key_value["keyLabel"], "Header");
    assert_eq!(key_value["valueLabel"], "Content");
    assert_eq!(
        Composer::make("reply").send_label("Reply").schema()["sendLabel"],
        "Reply"
    );
    assert_eq!(wizard["nextLabel"], "Next");
    assert_eq!(wizard["backLabel"], "Previous");
}

#[laravel::test(app = common::create)]
async fn a_form_can_name_its_fields_in_messages(_app: Application) {
    let mut named = inline(|| fields![TextInput::make("email").email().required()]);
    named.attributes = vec![("email".into(), "ईमेल".into())];
    let errors = errors(&erag_inertia_forms::FormInstance::new(named), json!({"email": ""})).await;

    assert!(errors["email"][0].as_str().unwrap().contains("ईमेल"));
    assert_eq!(
        TextInput::make("email").label("E-mail address").label_text(),
        "E-mail address"
    );
    assert_eq!(TextInput::make("phone").label_text(), "Phone");
}

#[test]
fn a_field_without_a_label_has_a_readable_name() {
    assert_eq!(TextInput::make("full_name").label_text(), "Full name");
    assert_eq!(TextInput::make("billing.first_name").label_text(), "First name");
}
