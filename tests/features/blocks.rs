//! Blocks: their schema, bound values, validation of each block and uploads inside them.

use erag_inertia_forms::fields::{Block, Blocks, FileUpload, KeyValue, Radio, TextInput, Textarea};
use erag_inertia_forms::prelude::*;
use laravel::Application;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::common::{self, errors, form, validated};

fn outline() -> Blocks {
    Blocks::make("body")
        .label("Body outline")
        .add_action_label("Add content block")
        .blocks(vec![
            Block::make("section")
                .description("Heading with notes")
                .title_from("heading")
                .fields(fields![
                    TextInput::make("heading").required().max_length(80),
                    Textarea::make("summary"),
                ]),
            Block::make("quote")
                .label("Quote")
                .description("Pull quote")
                .icon("Q")
                .fields(fields![
                    Textarea::make("text").required(),
                    Radio::make("source")
                        .options([("person", "Person"), ("book", "Book")])
                        .default("person"),
                    TextInput::make("author").required().visible_when("source", "person"),
                    KeyValue::make("meta"),
                ]),
        ])
}

#[test]
fn blocks_render_their_fields_icons_and_defaults() {
    let schema = Value::Object(outline().schema());

    assert_eq!(schema["component"], "Blocks");
    assert_eq!(schema["addActionLabel"], "Add content block");
    assert_eq!(schema["reorderable"], true);
    assert_eq!(schema["collapsible"], true);
    assert_eq!(schema["collapsed"], false);

    let section = &schema["blocks"][0];
    assert_eq!(section["name"], "section");
    assert_eq!(section["label"], "Section");
    assert_eq!(section["description"], "Heading with notes");
    assert_eq!(section["icon"], "S");
    assert_eq!(section["titleFrom"], "heading");
    assert_eq!(section["defaults"], json!({"heading": "", "summary": ""}));
    assert_eq!(section["fields"][0]["name"], "heading");
    assert_eq!(schema["blocks"][1]["icon"], "Q");
    assert_eq!(
        schema["blocks"][1]["defaults"],
        json!({"text": "", "source": "person", "author": "", "meta": []})
    );
}

#[test]
fn bound_blocks_are_formatted_and_unknown_types_dropped() {
    let form = form(|| fields![outline()])
        .bind(&json!({"body": [
            {"type": "section", "data": {"heading": "Intro"}},
            {"type": "video", "data": {"url": "x"}},
            {"type": "quote", "data": {"text": "Hi", "meta": {"lang": "en"}}},
        ]}))
        .unwrap();

    assert_eq!(
        form.data()["body"],
        json!([
            {"type": "section", "data": {"heading": "Intro", "summary": ""}},
            {"type": "quote", "data": {
                "text": "Hi",
                "source": "person",
                "author": "",
                "meta": [{"key": "lang", "value": "en"}],
            }},
        ])
    );
}

#[laravel::test(app = common::create)]
async fn each_block_is_validated_with_its_own_fields(_app: Application) {
    let errors = errors(
        &form(|| fields![outline()]),
        json!({"body": [
            {"type": "section", "data": {"heading": "Intro"}},
            {"type": "section", "data": {"heading": ""}},
            {"type": "quote", "data": {"text": "", "source": "person", "author": ""}},
            {"type": "video", "data": []},
        ]}),
    )
    .await;

    for key in [
        "body.1.data.heading",
        "body.2.data.text",
        "body.2.data.author",
        "body.3.type",
    ] {
        assert!(errors.contains_key(key), "{key} has an error");
    }
    assert!(!errors.contains_key("body.0.data.heading"));
    assert_eq!(
        errors["body.1.data.heading"][0],
        "The Heading (Section 2) field is required."
    );
    assert_eq!(
        errors["body.2.data.author"][0],
        "The Author (Quote 3) field is required."
    );
}

#[laravel::test(app = common::create)]
async fn hidden_block_fields_are_skipped_and_blocks_come_back_clean(_app: Application) {
    let values = validated(
        &form(|| fields![outline()]),
        json!({"body": [
            {"type": "quote", "data": {
                "text": "Forms in Rust",
                "source": "book",
                "author": "",
                "meta": [{"key": "page", "value": "12"}, {"key": "", "value": ""}],
                "injected": "dropped",
            }},
            {"type": "section", "data": {"heading": "Intro", "summary": null}},
        ]}),
    )
    .await;

    assert_eq!(
        values["body"],
        json!([
            {"type": "quote", "data": {"text": "Forms in Rust", "source": "book", "meta": {"page": "12"}}},
            {"type": "section", "data": {"heading": "Intro", "summary": null}},
        ])
    );
}

#[laravel::test(app = common::create)]
async fn item_counts_and_required_are_checked(_app: Application) {
    let form = form(|| fields![outline().required().min_items(2).max_items(3)]);
    let section = |heading: &str| json!({"type": "section", "data": {"heading": heading}});

    assert!(errors(&form, json!({"body": []})).await.contains_key("body"));
    assert!(
        errors(&form, json!({"body": [section("One")]}))
            .await
            .contains_key("body")
    );
    assert!(
        errors(&form, json!({"body": [section("One"), section("Two")]}))
            .await
            .is_empty()
    );
}

#[test]
fn a_block_with_a_file_upload_sends_multipart() {
    let gallery = || {
        fields![Blocks::make("gallery").blocks(vec![
            Block::make("image").fields(fields![FileUpload::make("file").image()])
        ])]
    };

    assert!(!form(|| fields![outline()]).has_files());
    assert!(form(gallery).has_files());
}

#[laravel::test(app = common::create)]
async fn uploads_inside_blocks_are_validated(app: Application) {
    app.post("/uploads/gallery")
        .header("accept", "application/json")
        .attach("gallery[0][data][file]", Attachment::fake_image("cover.png", 10, 10))
        .form([("gallery[0][type]", "image"), ("gallery[0][data][caption]", "Cover")])
        .await
        .assert_ok()
        .assert_json(json!({"gallery": [{"type": "image", "data": {"caption": "Cover"}}]}));

    app.post("/uploads/gallery")
        .json(json!({"gallery": [{"type": "image", "data": {"caption": "x"}}]}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["gallery.0.data.file"]);
}
