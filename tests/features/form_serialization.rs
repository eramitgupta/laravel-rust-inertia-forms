//! What a form renders: its action, method, fieldsets and data, bound values, options and
//! labels, and the empty form a request may not see.

use erag_inertia_forms::fields::{
    CheckboxGroup, DatePicker, Fieldset, Radio, Select, TagsInput, TextInput, TimePicker, Toggle,
};
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::{Config, FormInstance, SelectOption};
use laravel::Application;
use laravel::time::civil::date;
use serde::Serialize;
use serde_json::{Value, json};

use crate::common::forms::{ContactForm, Plan};
use crate::common::{self, contacts, form};

async fn props<F: Form>(form: &FormInstance<F>) -> Value {
    form.to_props(&common::request()).await.expect("the form renders")
}

fn names(fields: &Value) -> Vec<&str> {
    fields
        .as_array()
        .unwrap()
        .iter()
        .map(|field| field["name"].as_str().unwrap())
        .collect()
}

#[laravel::test(app = common::create)]
async fn the_action_method_fieldsets_and_data_render(_app: Application) {
    let form = props(&ContactForm::make()).await;

    assert_eq!(form["action"], "http://localhost/contacts");
    assert_eq!(form["method"], "post");
    assert_eq!(form["hasFiles"], false);
    assert_eq!(form["fieldsets"].as_array().unwrap().len(), 3);
    assert_eq!(form["fieldsets"][0]["legend"], Value::Null);
    assert_eq!(names(&form["fieldsets"][0]["fields"]), ["name", "email"]);
    assert_eq!(form["fieldsets"][1]["legend"], "Preferences");
    assert_eq!(form["fieldsets"][1]["columns"], 2);
    assert_eq!(form["fieldsets"][2]["fields"][0]["component"], "Submit");
    assert_eq!(
        form["data"],
        json!({
            "name": "",
            "email": "",
            "contact_method": "email",
            "phone": "",
            "plan": null,
            "terms": false,
        })
    );
}

#[test]
fn fields_nobody_may_see_are_left_out_everywhere() {
    let form = ContactForm::make();

    assert!(form.data().get("salary").is_none());
    assert!(form.rules(&form.data()).names("salary").is_none());
    assert!(form.field("salary").is_none());
}

#[test]
fn labels_come_from_field_names() {
    assert_eq!(TextInput::make("first_name").label_text(), "First name");
    assert_eq!(TextInput::make("billing.postal_code").label_text(), "Postal code");
    assert_eq!(TextInput::make("email").label("Work email").label_text(), "Work email");
}

#[test]
fn options_come_from_lists_pairs_rows_and_choices() {
    let option = |select: Select, index: usize| serde_json::to_value(&select.option_list()[index]).unwrap();

    assert_eq!(
        option(Select::make("plan").options(Plan::options()), 0),
        json!({"value": "free", "label": "Free plan", "description": null, "disabled": false})
    );
    assert_eq!(option(Select::make("size").options(["S", "M"]), 1)["value"], "M");
    assert_eq!(
        option(
            Select::make("role").options([SelectOption::new(1, "Admin").disabled(true)]),
            0
        ),
        json!({"value": 1, "label": "Admin", "description": null, "disabled": true})
    );
    assert_eq!(
        option(
            Select::make("role").options(json!([{"value": 1, "label": "Admin", "disabled": true}])),
            0
        ),
        json!({"value": 1, "label": "Admin", "description": null, "disabled": true})
    );
}

#[laravel::test(app = common::create)]
fn a_form_can_be_sent_to_a_route_or_a_url_with_any_method(_app: Application) {
    let routed = form(|| fields![TextInput::make("name")])
        .route(contacts::update, 5)
        .put();

    assert_eq!(
        routed.settings().action().unwrap().as_deref(),
        Some("http://localhost/contacts/5")
    );
    assert_eq!(routed.settings().method_name(), "put");

    let patched = form(|| fields![TextInput::make("name")]).url("/api/contacts").patch();

    assert_eq!(patched.settings().method_name(), "patch");
}

/// A record a form can be bound to.
#[derive(Serialize)]
struct Account {
    name: &'static str,
    active: bool,
}

#[test]
fn values_bind_from_maps_and_records() {
    let fields = || {
        fields![
            TextInput::make("name"),
            TextInput::make("address.city"),
            DatePicker::make("starts_at"),
            Toggle::make("active"),
            CheckboxGroup::make("tags").options(["a", "b"]),
        ]
    };
    let bound = form(fields)
        .bind(&json!({
            "name": "Amit",
            "address": {"city": "Delhi"},
            "starts_at": date(2026, 9, 27).at(10, 30, 0, 0),
            "active": 1,
            "tags": ["b"],
        }))
        .unwrap();

    assert_eq!(
        bound.data(),
        json!({
            "name": "Amit",
            "address": {"city": "Delhi"},
            "starts_at": "2026-09-27",
            "active": true,
            "tags": ["b"],
        })
    );

    let record = form(fields)
        .bind(&Account {
            name: "Record name",
            active: false,
        })
        .unwrap();

    assert_eq!(record.data()["name"], "Record name");
    assert_eq!(record.data()["active"], false);
}

#[laravel::test(app = common::create)]
async fn a_form_that_isnt_authorized_renders_empty(_app: Application) {
    let form = props(&ContactForm::make().authorize(false)).await;

    assert_eq!(form["fieldsets"], json!([]));
    assert_eq!(form["action"], Value::Null);
}

fn throwing() -> Application {
    common::configure()
        .with_config(|config, _| {
            config.section_mut::<Config>().throw_on_unauthorized = true;
        })
        .create()
}

#[laravel::test(app = throwing)]
async fn a_form_that_isnt_authorized_can_fail_instead(_app: Application) {
    let result = ContactForm::make().authorize(false).to_props(&common::request()).await;

    assert!(result.is_err());
}

#[laravel::test(app = common::create)]
async fn fieldset_visibility_and_field_props_render(_app: Application) {
    let form = form(|| {
        fields![
            Fieldset::make("Company")
                .visible_when("type", "business")
                .fields(fields![
                    TextInput::make("vat").prefix("EU").max_length(12).column_span(2)
                ])
        ]
    });
    let props = props(&form).await;
    let fieldset = &props["fieldsets"][0];

    assert_eq!(
        fieldset["visibility"][0],
        json!({"field": "type", "operator": "=", "value": "business", "negate": false})
    );
    let vat = &fieldset["fields"][0];
    assert_eq!(vat["prefix"], "EU");
    assert_eq!(vat["maxLength"], 12);
    assert_eq!(vat["columnSpan"], 2);
    assert_eq!(vat["type"], "text");
}

#[laravel::test(app = common::create)]
async fn display_options_render(_app: Application) {
    let form = form(|| {
        fields![
            TextInput::make("name").clearable(),
            Radio::make("status").options(["draft", "live"]).buttons(),
            TimePicker::make("at").minute_step(15),
            DatePicker::make("stay").range().first_day_of_week(1),
            TagsInput::make("tags").suggestions(["a", "b"]).max_tags(5),
        ]
    })
    .accent("#e11d48");
    let props = props(&form).await;
    let fields = &props["fieldsets"][0]["fields"];

    assert_eq!(props["accent"], "#e11d48");
    assert_eq!(fields[0]["clearable"], true);
    assert_eq!(fields[1]["buttons"], true);
    assert_eq!(fields[2]["minuteStep"], 15);
    assert_eq!(fields[3]["range"], true);
    assert_eq!(fields[3]["months"], 2);
    assert_eq!(fields[3]["firstDayOfWeek"], 1);
    assert_eq!(fields[4]["component"], "TagsInput");
    assert_eq!(fields[4]["suggestions"], json!(["a", "b"]));
    assert_eq!(fields[4]["maxTags"], 5);
    assert_eq!(props["data"]["stay"], json!({"start": "", "end": ""}));
    assert_eq!(props["data"]["tags"], json!([]));
}

#[test]
fn date_ranges_and_tag_text_bind() {
    let form = form(|| fields![DatePicker::make("stay").range(), TagsInput::make("tags")])
        .bind(&json!({
            "stay": [date(2026, 10, 18), "2026-10-22"],
            "tags": "carry-on, water-resistant",
        }))
        .unwrap();

    assert_eq!(
        form.data(),
        json!({
            "stay": {"start": "2026-10-18", "end": "2026-10-22"},
            "tags": ["carry-on", "water-resistant"],
        })
    );
}

#[test]
fn a_step_is_sent_as_a_number_or_as_the_text_written() {
    let step = |input: TextInput| input.schema()["step"].clone();

    assert_eq!(step(TextInput::make("price").number().step(0.25)), json!(0.25));
    assert_eq!(step(TextInput::make("price").number().step("0.01")), json!("0.01"));
    assert_eq!(step(TextInput::make("weight").number().step("any")), json!("any"));
    assert_eq!(step(TextInput::make("weight").number()), Value::Null);
}
