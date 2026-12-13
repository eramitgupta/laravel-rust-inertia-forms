//! Repeaters, submit buttons, display helpers, links, slugs, one-time codes and the composer.

use erag_inertia_forms::fields::{
    Callout, Heading, Html, IconPosition, Link, OtpInput, Repeater, Separator, Slug, Spacing, Submit, Text, TextInput,
};
use erag_inertia_forms::prelude::*;
use laravel::Application;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::common::{self, errors, form, request, uploads, validated};

fn links() -> Repeater {
    Repeater::make("links")
        .item_label("Link")
        .title_from("label")
        .columns(2)
        .min_items(1)
        .fields(fields![
            TextInput::make("label").required(),
            TextInput::make("url").url()
        ])
}

#[laravel::test(app = common::create)]
async fn a_repeater_repeats_a_group_of_fields_as_plain_rows(_app: Application) {
    let schema = Value::Object(links().schema());

    assert_eq!(schema["component"], "Repeater");
    assert_eq!(schema["addActionLabel"], Value::Null);
    assert_eq!(schema["blocks"].as_array().unwrap().len(), 1);
    assert_eq!(schema["blocks"][0]["label"], "Link");
    assert_eq!(schema["blocks"][0]["titleFrom"], "label");
    assert_eq!(schema["blocks"][0]["columns"], 2);

    let form = form(|| fields![links().default(json!([{"label": "Docs"}]))]);

    assert_eq!(form.data()["links"], json!([{"label": "Docs", "url": ""}]));

    let values = validated(
        &form,
        json!({"links": [{"label": "Docs", "url": "https://erag.in", "extra": "x"}]}),
    )
    .await;
    let errors_of = |input| errors(&form, input);

    assert_eq!(values, json!({"links": [{"label": "Docs", "url": "https://erag.in"}]}));
    assert_eq!(
        errors_of(json!({"links": [{"label": "Docs"}, {"label": ""}]})).await["links.1.label"][0],
        "The Label (Link 2) field is required."
    );
    assert!(errors_of(json!({"links": []})).await.contains_key("links"));
}

fn publish() -> Submit {
    Submit::make("Publish")
        .danger()
        .large()
        .full_width()
        .icon("send")
        .icon_position(IconPosition::Right)
        .intent("publish")
}

#[laravel::test(app = common::create)]
async fn submit_buttons_render_their_variants_and_intents_are_checked(_app: Application) {
    let schema = Value::Object(publish().schema());

    assert_eq!(schema["variant"], "danger");
    assert_eq!(schema["size"], "lg");
    assert_eq!(schema["fullWidth"], true);
    assert_eq!(schema["icon"], "send");
    assert_eq!(schema["iconPosition"], "right");
    assert_eq!(schema["intent"], json!({"key": "intent", "value": "publish"}));

    let form = form(|| {
        fields![
            TextInput::make("title"),
            Submit::make("Save draft").secondary().intent("draft"),
            publish(),
        ]
    });

    assert_eq!(
        validated(&form, json!({"title": "Hi", "intent": "publish"})).await,
        json!({"title": "Hi", "intent": "publish"})
    );
    assert!(
        errors(&form, json!({"title": "Hi", "intent": "delete"}))
            .await
            .contains_key("intent")
    );
}

#[test]
fn a_submit_button_can_wait_until_the_form_changes() {
    assert_eq!(Submit::make("Save changes").schema()["disableUntilDirty"], false);
    assert_eq!(
        Submit::make("Save changes").disable_until_dirty().schema()["disableUntilDirty"],
        true
    );
}

#[laravel::test(app = common::create)]
async fn display_helpers_render_without_data_or_rules(_app: Application) {
    let form = form(|| {
        fields![
            Heading::make("Billing details").level(2),
            Text::make("Use the legal entity name."),
            Html::make("<strong>Trusted</strong> copy"),
            Separator::make().spacing(Spacing::Lg),
            Callout::make("Review required")
                .body("Confirm the billing contact.")
                .warning(),
            TextInput::make("company").required(),
        ]
    });
    let props = form.to_props(&request()).await.unwrap();
    let fields = props["fieldsets"][0]["fields"].as_array().unwrap();
    let components: Vec<&str> = fields
        .iter()
        .map(|field| field["component"].as_str().unwrap())
        .collect();
    let mut names: Vec<&str> = fields.iter().map(|field| field["name"].as_str().unwrap()).collect();
    names.dedup();

    assert_eq!(
        components,
        ["Heading", "Text", "Html", "Separator", "Callout", "TextInput"]
    );
    assert_eq!(fields[0]["text"], "Billing details");
    assert_eq!(fields[0]["level"], 2);
    assert_eq!(fields[0]["columnSpan"], 12);
    assert_eq!(fields[3]["spacing"], "lg");
    assert_eq!(fields[4]["title"], "Review required");
    assert_eq!(fields[4]["body"], "Confirm the billing contact.");
    assert_eq!(fields[4]["tone"], "warning");
    assert_eq!(names.len(), 6);
    assert_eq!(form.data(), json!({"company": ""}));
    assert_eq!(form.rules(&form.data()).paths().collect::<Vec<_>>(), ["company"]);
}

#[laravel::test(app = common::create)]
async fn plain_and_structured_links_are_checked(_app: Application) {
    let plain = form(|| fields![Link::make("url")]);

    assert_eq!(
        validated(&plain, json!({"url": "example.test/docs"})).await,
        json!({"url": "example.test/docs"})
    );
    assert_eq!(
        errors(&plain, json!({"url": "javascript:alert(1)"})).await["url"][0],
        "The Url must use http or https."
    );
    assert!(errors(&plain, json!({"url": "not a url"})).await.contains_key("url"));

    let secure = form(|| fields![Link::make("url").require_scheme().allowed_schemes(["https"])]);

    assert_eq!(
        errors(&secure, json!({"url": "example.test"})).await["url"][0],
        "The Url must start with https://."
    );
    assert!(
        errors(&secure, json!({"url": "http://example.test"}))
            .await
            .contains_key("url")
    );
    assert!(errors(&secure, json!({"url": "https://example.test"})).await.is_empty());

    let cta = || Link::make("cta").with_label().with_target().required();

    assert_eq!(cta().empty_value(), json!({"url": "", "label": "", "target": ""}));
    assert_eq!(
        cta().format_value(json!("https://erag.in")),
        json!({"url": "https://erag.in", "label": "", "target": ""})
    );

    let structured = form(move || fields![cta()]);
    let link = json!({"url": "https://erag.in", "label": "Docs", "target": "_blank"});

    assert_eq!(
        validated(&structured, json!({ "cta": link })).await,
        json!({ "cta": link })
    );
    let errors = errors(&structured, json!({"cta": {"url": "", "target": "_parent"}})).await;
    assert!(errors.contains_key("cta.url") && errors.contains_key("cta.target"));
}

#[laravel::test(app = common::create)]
async fn slugs_are_checked(_app: Application) {
    let slug = || Slug::make("slug").from("title").prefix("erag.in/blog/");
    let schema = slug().schema();

    assert_eq!(schema["from"], "title");
    assert_eq!(schema["separator"], "-");
    assert_eq!(schema["lowercase"], true);
    assert_eq!(schema["prefix"], "erag.in/blog/");

    let form = form(move || fields![slug()]);

    assert!(errors(&form, json!({"slug": "hello-world-2"})).await.is_empty());
    assert_eq!(
        errors(&form, json!({"slug": "Hello World"})).await["slug"][0],
        "The Slug may only contain lower-case letters, numbers and single dashes."
    );
    assert!(errors(&form, json!({"slug": "a--b"})).await.contains_key("slug"));
}

#[laravel::test(app = common::create)]
async fn one_time_codes_are_checked(_app: Application) {
    let numeric = form(|| fields![OtpInput::make("code").length(6).required()]);
    let alpha = form(|| {
        fields![
            OtpInput::make("code")
                .length(4)
                .alphanumeric()
                .password()
                .group_size(2)
                .auto_submit()
        ]
    });

    assert_eq!(
        validated(&numeric, json!({"code": "123456"})).await,
        json!({"code": "123456"})
    );
    assert_eq!(
        errors(&numeric, json!({"code": "12345"})).await["code"][0],
        "The Code must be 6 characters."
    );
    assert_eq!(
        errors(&numeric, json!({"code": "12a456"})).await["code"][0],
        "The Code may only contain numbers."
    );
    assert_eq!(
        validated(&alpha, json!({"code": "ab12"})).await,
        json!({"code": "AB12"})
    );

    let schema = OtpInput::make("code").password().group_size(3).auto_submit().schema();
    assert_eq!(schema["masked"], true);
    assert_eq!(schema["groupSize"], 3);
    assert_eq!(schema["autoSubmit"], true);
    assert_eq!(schema["length"], 6);
}

#[laravel::test(app = common::create)]
async fn the_composer_takes_a_message_and_attachments(app: Application) {
    let form = uploads::form("composer");
    let schema = uploads::composer().schema();

    assert!(form.has_files());
    assert_eq!(form.data()["reply"], json!({"message": "", "attachments": []}));
    assert_eq!(schema["attachments"], true);
    assert_eq!(schema["submitOnEnter"], true);
    assert_eq!(schema["sendLabel"], Value::Null);
    assert_eq!(schema["quickReplies"], json!(["Thanks!"]));

    assert_eq!(
        validated(&form, json!({"reply": {"message": "  Hello  "}})).await["reply"],
        json!({"message": "Hello", "attachments": []})
    );
    assert_eq!(
        errors(&form, json!({"reply": {"message": ""}})).await["reply"][0],
        "Write a message or attach a file."
    );

    let send = |uri: &'static str, field: &'static str, file: Attachment| {
        app.post(uri)
            .header("accept", "application/json")
            .attach(field, file)
            .form([("reply[message]", ""), ("note[message]", "x")])
    };

    send(
        "/uploads/composer",
        "reply[attachments][0]",
        Attachment::fake("brief.pdf", 10),
    )
    .await
    .assert_ok()
    .assert_json(json!({"reply": {"message": ""}}));
    send(
        "/uploads/composer",
        "reply[attachments][0]",
        Attachment::fake("run.exe", 10),
    )
    .await
    .assert_unprocessable()
    .assert_invalid(&["reply.attachments.0"]);
    send("/uploads/note", "note[attachments][0]", Attachment::fake("a.pdf", 1))
        .await
        .assert_unprocessable()
        .assert_invalid(&["note.attachments"]);
}
