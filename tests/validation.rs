//! Submitted values give the errors and valid values in `tests/contract/validation/`: every field's
//! rules, the labels in their messages, visibility, intents and blocks.

mod common;

use common::{assert_matches, golden, inline, submit};
use erag_inertia_forms::FormInstance;
use erag_inertia_forms::fields::{
    Block, Blocks, Checkbox, CheckboxGroup, ColorPicker, Composer, DatePicker, FileUpload, Hidden, KeyValue, Link,
    OtpInput, Radio, Repeater, Select, Slider, Slug, Submit, TagsInput, TextInput, Textarea, TimePicker, Toggle,
};
use erag_inertia_forms::prelude::*;
use laravel::Application;
use laravel::validation::{Field as Input, InputValue, Message, Rule, RuleError, ValidationRule};
use serde_json::json;

/// A whole number, or text that is one.
struct Integer;

impl ValidationRule for Integer {
    async fn validate(&self, field: &Input<'_>) -> Result<(), RuleError> {
        let whole = match field.value {
            Some(value) => match value.as_number() {
                Some(number) => number.as_i64().is_some(),
                None => value.as_str().is_some_and(|text| text.parse::<i64>().is_ok()),
            },
            None => false,
        };
        if whole {
            Ok(())
        } else {
            Err(field.reject("The :attribute field must be an integer."))
        }
    }
}

/// Text of exactly this many characters.
struct Size(usize);

impl ValidationRule for Size {
    async fn validate(&self, field: &Input<'_>) -> Result<(), RuleError> {
        match field.value.and_then(InputValue::as_str) {
            Some(text) if text.chars().count() != self.0 => Err(field.reject(
                Message::new("The :attribute field must be :size characters.").with("size", self.0.to_string()),
            )),
            _ => Ok(()),
        }
    }
}

/// Asserts that validating the case's input gives the errors or valid values the contract
/// records for it.
async fn check(name: &str, fields: fn() -> Vec<Item>) {
    let case = &golden("validation/cases")[name];
    let form = FormInstance::new(inline(fields));
    let mut expected = json!({});
    for key in ["errors", "validated"] {
        if let Some(value) = case.get(key) {
            // An empty map is written as an empty list.
            expected[key] = if value == &json!([]) { json!({}) } else { value.clone() };
        }
    }

    assert_matches(name, &submit(&form, &case["input"]).await, &expected);
}

macro_rules! cases {
    ($($name:ident => [$($field:expr),* $(,)?]),* $(,)?) => {
        $(
            #[laravel::test(app = common::create)]
            async fn $name(_app: Application) {
                check(stringify!($name).trim_start_matches("r#"), || fields![$($field),*]).await;
            }
        )*

        /// The cases above, to check that none of the contract's is missing.
        const CASES: &[&str] = &[$(stringify!($name)),*];
    };
}

#[test]
fn every_case_is_checked() {
    let recorded = golden("validation/cases");
    let mut recorded: Vec<&str> = recorded.as_object().unwrap().keys().map(String::as_str).collect();
    let mut checked: Vec<&str> = CASES.iter().map(|name| name.trim_start_matches("r#")).collect();
    recorded.sort_unstable();
    checked.sort_unstable();

    assert_eq!(checked, recorded);
}

cases! {
    required_text => [TextInput::make("first_name").required()],
    email => [TextInput::make("email").email()],
    url => [TextInput::make("site").url()],
    min_string => [TextInput::make("name").min_length(3)],
    max_string => [TextInput::make("name").max_length(3)],
    numeric => [TextInput::make("age").number()],
    min_numeric => [TextInput::make("age").number().min(18)],
    max_numeric => [TextInput::make("age").number().max(99)],
    string => [TextInput::make("name")],
    r#in => [Select::make("plan").options(["a", "b"])],
    multiple_array => [Select::make("tags").multiple().options(["a", "b"])],
    multiple_in => [Select::make("tags").multiple().options(["a", "b"])],
    radio_in => [Radio::make("status").options(["draft", "live"])],
    checkbox_accepted => [Checkbox::make("terms").label("I agree").required()],
    checkbox_boolean => [Checkbox::make("terms")],
    toggle_custom => [Toggle::make("status").true_value("on").false_value("off").required()],
    toggle_custom_optional => [Toggle::make("status").true_value("on").false_value("off")],
    checkbox_group => [CheckboxGroup::make("tags").options(["a"]).required()],
    date => [DatePicker::make("day")],
    date_limits => [DatePicker::make("day").min_date("2026-01-01").max_date("2026-12-31")],
    date_max => [DatePicker::make("day").max_date("2026-12-31")],
    date_range => [DatePicker::make("stay").range().required()],
    date_range_missing_end => [DatePicker::make("stay").range()],
    date_range_required => [DatePicker::make("stay").range().required()],
    time => [TimePicker::make("at")],
    time_limits => [TimePicker::make("at").min_time("09:00").max_time("17:00")],
    time_max => [TimePicker::make("at").max_time("17:00")],
    time_seconds => [TimePicker::make("at").with_seconds()],
    color => [ColorPicker::make("color")],
    slider => [Slider::make("volume").min(10).max(20)],
    slider_min => [Slider::make("volume").min(10).max(20)],
    tags_max => [TagsInput::make("tags").max_tags(2).max_tag_length(3)],
    tags_array => [TagsInput::make("tags")],
    key_value => [KeyValue::make("metadata").label("Invoice metadata")],
    key_value_required => [KeyValue::make("metadata").label("Invoice metadata").required()],
    key_value_max => [KeyValue::make("metadata").max_items(1)],
    key_value_shape => [KeyValue::make("metadata")],
    key_value_lengths => [KeyValue::make("metadata").max_key_length(2).max_value_length(2)],
    link_scheme => [Link::make("url")],
    link_invalid => [Link::make("url")],
    link_require => [Link::make("url").require_scheme().allowed_schemes(["https"])],
    link_http => [Link::make("url").require_scheme().allowed_schemes(["https"])],
    link_two_schemes => [Link::make("url").allowed_schemes(["https", "ftp"])],
    link_ok => [Link::make("url")],
    link_mailto => [Link::make("url").allowed_schemes(["mailto"])],
    link_structured => [Link::make("cta").with_label().with_target().required()],
    link_structured_extra => [Link::make("cta").with_label()],
    link_max => [Link::make("url")],
    slug => [Slug::make("slug")],
    slug_underscores => [Slug::make("slug").separator('_')],
    slug_keep_case => [Slug::make("slug").keep_case()],
    slug_keep_case_underscores => [Slug::make("slug").keep_case().separator('_')],
    otp_size => [OtpInput::make("code").required()],
    otp_numeric => [OtpInput::make("code")],
    otp_alpha => [OtpInput::make("code").length(4).alphanumeric()],
    otp_ok => [OtpInput::make("code").length(4).alphanumeric()],
    composer_required => [Composer::make("reply").required()],
    composer_max => [Composer::make("reply").max_length(3)],
    composer_trim => [Composer::make("reply")],
    composer_prohibited => [Composer::make("reply")],
    composer_shape => [Composer::make("reply")],
    file => [FileUpload::make("avatar").required()],
    file_not_file => [FileUpload::make("avatar").image()],
    files_max => [FileUpload::make("docs").multiple().max_files(1)],
    blocks => [Blocks::make("body").blocks(vec![
        Block::make("section").fields(fields![TextInput::make("heading").required()]),
        Block::make("quote").label("Quote").fields(fields![
            Textarea::make("text").required(),
            Radio::make("source").options([("person", "Person"), ("book", "Book")]).default("person"),
            TextInput::make("author").required().visible_when("source", "person"),
        ]),
    ])],
    blocks_min => [Blocks::make("body").required().min_items(2).blocks(vec![Block::make("section")])],
    blocks_max => [Blocks::make("body").max_items(1).blocks(vec![Block::make("section")])],
    blocks_validated => [Blocks::make("body").blocks(vec![
        Block::make("quote").fields(fields![
            Textarea::make("text").required(),
            Radio::make("source").options([("person", "Person"), ("book", "Book")]).default("person"),
            TextInput::make("author").required().visible_when("source", "person"),
            KeyValue::make("meta"),
        ]),
        Block::make("section").fields(fields![TextInput::make("heading"), Textarea::make("summary")]),
    ])],
    repeater => [Repeater::make("links").item_label("Link").min_items(1).fields(fields![
        TextInput::make("label").required(),
        TextInput::make("url").url(),
    ])],
    repeater_validated => [Repeater::make("links").fields(fields![
        TextInput::make("label").required(),
        TextInput::make("url").url(),
    ])],
    repeater_default_label => [Repeater::make("links").fields(fields![TextInput::make("label").required()])],
    intent => [
        TextInput::make("title"),
        Submit::make("Save draft").intent("draft"),
        Submit::make("Publish").intent("publish"),
        Submit::make("Again").intent("publish"),
    ],
    intent_ok => [TextInput::make("title"), Submit::make("Save draft").intent("draft")],
    custom_rules => [TextInput::make("code").rules([Rule::alpha(), Rule::custom(Size(3))]).rule(Rule::uppercase())],
    nested_name => [TextInput::make("address.city").required(), TextInput::make("address.zip")],
    hidden_field => [Hidden::make("user_id").rule(Rule::custom(Integer))],
    visible_contains => [
        CheckboxGroup::make("tags").options(["a", "b", "c"]),
        TextInput::make("reason").required().visible_when("tags", Op::Contains.value("b")),
    ],
    unknown_dropped => [TextInput::make("name")],
    nullable_missing => [TextInput::make("name"), Textarea::make("bio"), Select::make("plan").options(["a"])],
}

/// A form with its own messages and attribute names.
#[laravel::test(app = common::create)]
async fn custom_messages_and_attributes_replace_the_defaults(_app: Application) {
    let mut form = inline(|| {
        fields![
            TextInput::make("email").email().required(),
            TextInput::make("name").required()
        ]
    });
    form.messages = vec![("email.required".into(), "We need your :attribute.".into())];
    form.attributes = vec![("name".into(), "full name".into())];

    assert_matches(
        "custom messages",
        &submit(&FormInstance::new(form), &json!({})).await,
        &golden("validation/custom_messages"),
    );
}
