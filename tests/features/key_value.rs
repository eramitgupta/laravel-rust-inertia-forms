//! Key-value lists: their schema, the values they accept, and their validation.

use erag_inertia_forms::FormInstance;
use erag_inertia_forms::fields::KeyValue;
use erag_inertia_forms::prelude::*;
use laravel::Application;
use serde_json::{Value, json};

use crate::common::{self, Inline, errors, form, validated};

fn key_value_form(field: fn() -> KeyValue) -> FormInstance<Inline> {
    form(move || fields![field()])
}

#[test]
fn options_render_with_defaults() {
    let schema = Value::Object(KeyValue::make("metadata").label("Invoice metadata").schema());

    assert_eq!(schema["component"], "KeyValue");
    for (key, expected) in [
        ("keyLabel", Value::Null),
        ("valueLabel", Value::Null),
        ("addActionLabel", Value::Null),
        ("reorderable", json!(true)),
        ("addable", json!(true)),
        ("deletable", json!(true)),
        ("editableKeys", json!(true)),
        ("maxItems", Value::Null),
    ] {
        assert_eq!(schema[key], expected, "{key}");
    }

    let headers = KeyValue::make("headers")
        .key_label("Header")
        .add_action_label("Add header")
        .reorderable(false)
        .schema();
    assert_eq!(headers["keyLabel"], "Header");
    assert_eq!(headers["addActionLabel"], "Add header");
    assert_eq!(headers["reorderable"], false);
}

#[test]
fn maps_json_and_rows_become_rows_for_the_browser() {
    let field = KeyValue::make("metadata");
    let rows = json!([{"key": "region", "value": "EMEA"}, {"key": "cost_center", "value": "OPS-204"}]);

    assert_eq!(
        field.format_value(json!({"region": "EMEA", "cost_center": "OPS-204"})),
        rows
    );
    assert_eq!(
        field.format_value(json!(r#"{"region":"EMEA","cost_center":"OPS-204"}"#)),
        rows
    );
    assert_eq!(field.format_value(rows.clone()), rows);
    assert_eq!(field.format_value(Value::Null), json!([]));
    assert_eq!(
        field.format_value(json!({"seats": 5, "tags": ["a"]})),
        json!([{"key": "seats", "value": "5"}, {"key": "tags", "value": r#"["a"]"#}])
    );
    assert_eq!(
        key_value_form(|| KeyValue::make("metadata").default(json!({"region": "EMEA"}))).data()["metadata"],
        json!([{"key": "region", "value": "EMEA"}])
    );
}

#[laravel::test(app = common::create)]
async fn valid_rows_become_a_map_without_empty_rows(_app: Application) {
    let values = validated(
        &key_value_form(|| KeyValue::make("metadata")),
        json!({"metadata": [
            {"key": "region", "value": "EMEA"},
            {"key": "", "value": ""},
            {"key": "cost_center", "value": "OPS-204"},
        ]}),
    )
    .await;

    assert_eq!(
        values,
        json!({"metadata": {"region": "EMEA", "cost_center": "OPS-204"}})
    );
}

#[laravel::test(app = common::create)]
async fn every_value_needs_a_key_and_keys_are_unique(_app: Application) {
    let errors = errors(
        &key_value_form(|| KeyValue::make("metadata").label("Invoice metadata")),
        json!({"metadata": [
            {"key": "region", "value": "EMEA"},
            {"key": "Region", "value": "APAC"},
            {"key": "", "value": "orphan value"},
        ]}),
    )
    .await;

    for key in ["metadata.0.key", "metadata.1.key", "metadata.2.key"] {
        assert!(errors.contains_key(key), "{key} has an error");
    }
    assert_eq!(
        errors["metadata.2.key"][0],
        "The Invoice metadata key (row 3) field is required when a value is filled in."
    );
    assert_eq!(
        errors["metadata.1.key"][0],
        "The Invoice metadata key (row 2) is used more than once."
    );
}

#[laravel::test(app = common::create)]
async fn a_required_list_needs_an_entry_and_max_items_is_kept(_app: Application) {
    let required = key_value_form(|| KeyValue::make("metadata").label("Invoice metadata").required());

    assert_eq!(
        errors(&required, json!({"metadata": [{"key": "", "value": ""}]})).await["metadata"][0],
        "The Invoice metadata field needs at least one entry."
    );
    assert!(
        errors(&required, json!({"metadata": []}))
            .await
            .contains_key("metadata")
    );

    let limited = key_value_form(|| KeyValue::make("metadata").max_items(1));
    let two = json!({"metadata": [{"key": "a", "value": "1"}, {"key": "b", "value": "2"}]});

    assert!(errors(&limited, two).await.contains_key("metadata"));
}

#[laravel::test(app = common::create)]
async fn rows_with_other_keys_are_rejected(_app: Application) {
    let errors = errors(
        &key_value_form(|| KeyValue::make("metadata")),
        json!({"metadata": [{"key": "a", "value": "1", "extra": "x"}]}),
    )
    .await;

    assert!(errors.contains_key("metadata.0"));
}
