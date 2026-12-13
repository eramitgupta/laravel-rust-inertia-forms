//! The JSON the browser packages read: every form, field, visibility rule and icon matches the
//! files in `tests/contract/`.

mod common;

use common::forms::{AuthorForm, ContactForm, OnboardingForm, Plan};
use common::{assert_golden, assert_matches, contacts, golden};
use erag_inertia_forms::fields::{
    Block, Blocks, Callout, Checkbox, CheckboxGroup, ColorPicker, Combobox, Composer, DatePicker, Fieldset, FileUpload,
    Heading, Hidden, Html, IconPosition, KeyValue, Link, OtpInput, Radio, Repeater, Select, Separator, Slider, Slug,
    Spacing, Submit, TagsInput, Text, TextInput, Textarea, TimePicker, Toggle,
};
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::{FormInstance, Icon, SelectOption};
use laravel::Application;
use laravel::validation::Rule;
use serde_json::{Value, json};

async fn props<F: Form>(form: FormInstance<F>) -> Value {
    form.to_props(&common::request()).await.expect("the form renders")
}

#[laravel::test(app = common::create)]
async fn the_contact_form_renders(_app: Application) {
    assert_golden("fixtures/contact_form", &props(ContactForm::make()).await);
}

#[laravel::test(app = common::create)]
async fn the_contact_form_renders_bound_values(_app: Application) {
    let bound = ContactForm::make()
        .bind(&json!({
            "name": "Amit",
            "email": "amit@example.com",
            "contact_method": "phone",
            "phone": "555",
            "plan": Plan::Team,
            "terms": 1,
        }))
        .expect("the values bind");

    assert_golden("fixtures/contact_form_bound", &props(bound).await);
}

#[laravel::test(app = common::create)]
async fn an_unauthorized_form_renders_empty(_app: Application) {
    assert_golden(
        "fixtures/contact_form_unauthorized",
        &props(ContactForm::make().authorize(false)).await,
    );
}

#[laravel::test(app = common::create)]
async fn remote_selects_render_their_search_endpoint(_app: Application) {
    assert_golden("fixtures/author_form", &props(AuthorForm::make()).await);
}

#[laravel::test(app = common::create)]
async fn remote_selects_load_the_options_of_bound_values(_app: Application) {
    let bound = AuthorForm::make()
        .bind(&json!({"author_id": 3, "reviewers": [1, 2]}))
        .expect("the values bind");

    assert_golden("fixtures/author_form_bound", &props(bound).await);
}

#[laravel::test(app = common::create)]
async fn a_wizard_renders_its_step_endpoint(_app: Application) {
    assert_golden("fixtures/onboarding_form", &props(OnboardingForm::make()).await);
}

#[laravel::test(app = common::create)]
async fn a_wizard_renders_its_button_labels(_app: Application) {
    let form = OnboardingForm::make().next_label("Next").back_label("Previous");

    assert_golden("fixtures/onboarding_form_labels", &props(form).await);
}

#[laravel::test(app = common::create)]
async fn a_wizard_can_be_turned_off(_app: Application) {
    assert_golden(
        "fixtures/onboarding_form_no_wizard",
        &props(OnboardingForm::make().wizard(false)).await,
    );
}

#[test]
fn choice_enums_become_options() {
    assert_golden("fixtures/plan_options", &serde_json::to_value(Plan::options()).unwrap());
}

/// A form with the given fields, sent to `/x`.
struct InlineForm(fn() -> Vec<Item>);

impl Form for InlineForm {
    fn fields(&self) -> Vec<Item> {
        (self.0)()
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/x")
    }
}

fn name_field() -> Vec<Item> {
    fields![TextInput::make("name")]
}

#[laravel::test(app = common::create)]
async fn a_form_can_be_sent_to_a_route_with_another_method(_app: Application) {
    let form = FormInstance::new(InlineForm(name_field))
        .route(contacts::update, 5)
        .put();
    let props = props(form).await;

    assert_golden(
        "fixtures/form_put_route",
        &json!({"action": props["action"], "method": props["method"]}),
    );
}

#[laravel::test(app = common::create)]
async fn form_settings_render(_app: Application) {
    let form = FormInstance::new(InlineForm(name_field))
        .class("max-w-xl")
        .accent("#e11d48")
        .scroll_to_first_error(false)
        .reset_on_success(true)
        .patch();

    assert_golden("fixtures/form_options", &props(form).await);
}

/// Asserts that each variant's schema and starting value match the contract file
/// `fields/{name}`, and that every variant in the file is checked.
#[track_caller]
fn assert_fields(name: &str, variants: Vec<(&str, Box<dyn Field>)>) {
    let golden = golden(&format!("fields/{name}"));
    let expected: Vec<&String> = golden.as_object().expect("an object of variants").keys().collect();
    let actual: Vec<&str> = variants.iter().map(|(variant, _)| *variant).collect();
    assert_eq!(actual, expected, "the variants of fields/{name}");

    for (variant, field) in variants {
        let what = format!("fields/{name} {variant}");
        assert_matches(
            &format!("{what} schema"),
            &Value::Object(field.schema()),
            &golden[variant]["schema"],
        );
        assert_matches(
            &format!("{what} initialValue"),
            &field.initial_value(),
            &golden[variant]["initialValue"],
        );
    }
}

macro_rules! variants {
    ($($variant:literal => $field:expr),+ $(,)?) => {
        vec![$(($variant, Box::new($field) as Box<dyn Field>)),+]
    };
}

#[test]
fn text_inputs() {
    assert_fields(
        "text_input",
        variants![
            "default" => TextInput::make("name"),
            "email" => TextInput::make("email").email().required().autofocus(),
            "password" => TextInput::make("password").password().min_length(8),
            "number" => TextInput::make("age").number().min(18).max(99).step(1),
            "full" => TextInput::make("website")
                .url()
                .label("Website")
                .help("Your site")
                .placeholder("https://")
                .default("https://erag.in")
                .required()
                .disabled()
                .readonly()
                .column_span(6)
                .class("w-full")
                .clear_when_hidden()
                .clearable()
                .prefix("https://")
                .suffix(".com")
                .autocomplete("url")
                .min_length(3)
                .max_length(80)
                .rules([Rule::starts_with(["https"]), Rule::lowercase()])
                .rule(Rule::url(["https"]))
                .visible_when("kind", "site")
                .hidden_when("archived", Op::Truthy),
            "tel" => TextInput::make("phone").tel(),
            "search" => TextInput::make("q").search().step("any"),
            "decimal" => TextInput::make("price").number().min(0.5).max(10.25).step(0.25),
        ],
    );
}

#[test]
fn textareas() {
    assert_fields(
        "textarea",
        variants![
            "default" => Textarea::make("bio"),
            "full" => Textarea::make("bio")
                .rows(6)
                .auto_resize()
                .min_length(10)
                .max_length(500)
                .show_character_count()
                .required(),
        ],
    );
}

#[test]
fn selects() {
    assert_fields(
        "select",
        variants![
            "default" => Select::make("plan").options([("free", "Free"), ("team", "Team")]),
            "list" => Select::make("size").options(["S", "M", "L"]).default("M"),
            "enum" => Select::make("plan").options(Plan::options()).default(Plan::Team),
            "rows" => Select::make("role").options(json!([
                {"value": 1, "label": "Admin", "description": "Everything", "disabled": true},
                {"id": 2, "name": "Editor"},
                {"key": "viewer"},
            ])),
            "multiple" => Select::make("tags").multiple().searchable().options(["a", "b"]).default(["b"]).required(),
        ],
    );
    assert_fields(
        "combobox",
        variants!["default" => Combobox::make("city").options([("delhi", "Delhi")])],
    );
}

#[test]
fn radios() {
    assert_fields(
        "radio",
        variants![
            "default" => Radio::make("status").options(["draft", "live"]),
            "full" => Radio::make("status")
                .options([("draft", "Draft"), ("live", "Live")])
                .inline()
                .buttons()
                .columns(2)
                .required()
                .default("live"),
        ],
    );
}

#[test]
fn checkboxes_and_toggles() {
    assert_fields(
        "checkbox",
        variants![
            "default" => Checkbox::make("terms"),
            "required" => Checkbox::make("terms").label("I agree").required(),
            "custom" => Checkbox::make("newsletter").true_value("yes").false_value("no").default("yes"),
        ],
    );
    assert_fields(
        "checkbox_group",
        variants![
            "default" => CheckboxGroup::make("tags").options(["a", "b", "c"]),
            "full" => CheckboxGroup::make("tags")
                .options([("a", "A"), ("b", "B")])
                .inline()
                .buttons()
                .columns(3)
                .required()
                .default(["a"]),
        ],
    );
    assert_fields(
        "toggle",
        variants![
            "default" => Toggle::make("active"),
            "full" => Toggle::make("status").true_value("on").false_value("off").on_label("On").off_label("Off").required(),
            "int" => Toggle::make("enabled").true_value(1).false_value(0),
        ],
    );
}

#[test]
fn pickers() {
    assert_fields(
        "date_picker",
        variants![
            "default" => DatePicker::make("starts_at"),
            "with_time" => DatePicker::make("starts_at").with_time().min_date("2026-01-01T09:30").max_date("2026-12-31T18:00"),
            "range" => DatePicker::make("stay").range().first_day_of_week(1).required(),
            "range_optional" => DatePicker::make("stay").range().months(1).min_date("2026-01-01"),
            "full" => DatePicker::make("day")
                .months(2)
                .first_day_of_week(6)
                .min_date("2026-01-01")
                .max_date("2026-12-31")
                .default("2026-05-01"),
        ],
    );
    assert_fields(
        "time_picker",
        variants![
            "default" => TimePicker::make("at"),
            "full" => TimePicker::make("at")
                .with_seconds()
                .min_time("09:00:00")
                .max_time("17:30:00")
                .minute_step(15)
                .default("10:00:00"),
            "clamped" => TimePicker::make("at").minute_step(90),
        ],
    );
    assert_fields(
        "color_picker",
        variants![
            "default" => ColorPicker::make("color"),
            "full" => ColorPicker::make("color").swatches(["#e11d48", "#2563eb"]).default("#e11d48").required(),
        ],
    );
    assert_fields(
        "slider",
        variants![
            "default" => Slider::make("volume"),
            "full" => Slider::make("opacity").min(0.5).max(1.5).step(0.1).show_value(false).suffix("%"),
        ],
    );
}

#[test]
fn uploads() {
    assert_fields(
        "file_upload",
        variants![
            "default" => FileUpload::make("avatar"),
            "image" => FileUpload::make("avatar").image().max_size(1024).required(),
            "multiple" => FileUpload::make("documents").multiple().accept([".pdf", "docx"]).max_files(3).max_size(2048),
            "accept_string" => FileUpload::make("cv").accept(["pdf"]),
        ],
    );
    assert_fields(
        "composer",
        variants![
            "default" => Composer::make("reply"),
            "full" => Composer::make("reply")
                .required()
                .accept(["PDF, .png"])
                .max_files(2)
                .max_size(1024)
                .max_length(500)
                .submit_on_enter(false)
                .send_label("Reply")
                .rows(3)
                .quick_replies(["Thanks!", "7"]),
            "attachments" => Composer::make("note").attachments().max_files(None),
        ],
    );
}

#[test]
fn lists() {
    assert_fields(
        "tags_input",
        variants![
            "default" => TagsInput::make("tags"),
            "full" => TagsInput::make("tags")
                .suggestions(["a", "2"])
                .max_tags(5)
                .max_tag_length(10)
                .reorderable(false)
                .required()
                .default("x, y"),
        ],
    );
    assert_fields(
        "key_value",
        variants![
            "default" => KeyValue::make("metadata"),
            "full" => KeyValue::make("headers")
                .label("Headers")
                .key_label("Header")
                .value_label("Content")
                .key_placeholder("X-Key")
                .value_placeholder("value")
                .add_action_label("Add header")
                .reorderable(false)
                .addable(false)
                .deletable(false)
                .editable_keys(false)
                .max_items(5)
                .max_key_length(40)
                .max_value_length(200)
                .required()
                .default(json!({"a": "b"})),
        ],
    );
}

#[test]
fn blocks_and_repeaters() {
    assert_fields(
        "blocks",
        variants![
            "default" => Blocks::make("body").blocks(vec![Block::make("section").fields(fields![TextInput::make("heading")])]),
            "full" => Blocks::make("body")
                .label("Body outline")
                .add_action_label("Add content block")
                .reorderable(false)
                .addable(false)
                .deletable(false)
                .collapsible(false)
                .collapsed()
                .min_items(1)
                .max_items(3)
                .required()
                .blocks(vec![
                    Block::make("section").description("Heading with notes").title_from("heading").columns(2).fields(fields![
                        TextInput::make("heading").required().max_length(80),
                        Textarea::make("summary"),
                    ]),
                    Block::make("quote").label("Quote").description("Pull quote").icon("Q").columns(9).fields(fields![
                        Textarea::make("text").required(),
                        Radio::make("source").options([("person", "Person"), ("book", "Book")]).default("person"),
                        TextInput::make("author").required().visible_when("source", "person"),
                        KeyValue::make("meta"),
                        Heading::make("Notes"),
                    ]),
                ]),
        ],
    );
    assert_fields(
        "repeater",
        variants![
            "default" => Repeater::make("links").fields(fields![TextInput::make("url")]),
            "full" => Repeater::make("links")
                .item_label("Link")
                .title_from("label")
                .columns(2)
                .min_items(1)
                .max_items(4)
                .add_action_label("New link")
                .collapsed()
                .fields(fields![TextInput::make("label").required(), TextInput::make("url").url()])
                .default(json!([{"label": "Docs"}])),
        ],
    );
}

#[test]
fn links_slugs_and_codes() {
    assert_fields(
        "link",
        variants![
            "default" => Link::make("url"),
            "full" => Link::make("cta")
                .with_label()
                .label_placeholder("Link text")
                .with_target()
                .require_scheme()
                .allowed_schemes(["https", "mailto:"])
                .required(),
            "structured" => Link::make("cta").structured(),
            "label_only" => Link::make("cta").with_label(),
            "plain" => Link::make("cta").with_label().plain(),
        ],
    );
    assert_fields(
        "slug",
        variants![
            "default" => Slug::make("slug"),
            "full" => Slug::make("slug").from("title").separator('_').keep_case().max_length(60).prefix("erag.in/blog/").required(),
            "no_max" => Slug::make("slug").max_length(None).separator('x'),
        ],
    );
    assert_fields(
        "otp_input",
        variants![
            "default" => OtpInput::make("code"),
            "full" => OtpInput::make("code").length(4).alphanumeric().password().group_size(2).auto_submit().required(),
            "clamped" => OtpInput::make("code").length(20).group_size(0),
        ],
    );
    assert_fields("hidden", variants!["default" => Hidden::make("user_id").default(5)]);
}

#[test]
fn display_fields() {
    assert_fields(
        "heading",
        variants![
            "default" => Heading::make("Billing details"),
            "full" => Heading::make("Billing details").level(9).class("mt-4").column_span(6),
        ],
    );
    assert_fields("text", variants!["default" => Text::make("Use the legal entity name.")]);
    assert_fields(
        "html",
        variants!["default" => Html::make("<strong>Trusted</strong> copy")],
    );
    assert_fields(
        "separator",
        variants![
            "default" => Separator::make(),
            "full" => Separator::make().spacing(Spacing::Lg),
            "unknown" => Separator::make().spacing(Spacing::default()),
        ],
    );
    assert_fields(
        "callout",
        variants![
            "default" => Callout::make("Heads up"),
            "full" => Callout::make("Review required").body("Confirm the billing contact.").warning().icon("bell"),
            "built_in_icon" => Callout::make("Saved").success().icon("circleCheck"),
            "unknown_tone" => Callout::make("X").info(),
        ],
    );
}

#[test]
fn submit_buttons() {
    assert_fields(
        "submit",
        variants![
            "default" => Submit::make("Save"),
            "full" => Submit::make("Publish")
                .label("Publish now")
                .processing_label("Publishing…")
                .danger()
                .large()
                .full_width()
                .icon("rocket")
                .icon_position(IconPosition::Right)
                .intent_with_key("action", "publish")
                .disable_until_dirty(),
            "built_in_icon" => Submit::make("Send").icon("send"),
        ],
    );
}

#[test]
fn fieldsets() {
    let golden = golden("fields/fieldset");
    let variants = [
        ("default", Fieldset::new().fields(fields![TextInput::make("a")])),
        (
            "full",
            Fieldset::make("Shipping")
                .description("Where to send it")
                .icon("truck")
                .columns(3)
                .id("shipping")
                .class("border")
                .visible_when("ship", Op::Truthy)
                .fields(fields![
                    TextInput::make("city"),
                    TextInput::make("salary").authorize(false)
                ]),
        ),
        ("built_in_icon", Fieldset::make("Account").icon("user").columns(0)),
    ];
    for (variant, fieldset) in variants {
        assert_matches(
            &format!("fields/fieldset {variant}"),
            &Value::Object(fieldset.schema()),
            &golden[variant],
        );
    }
}

#[test]
fn visibility_conditions() {
    let golden = golden("visibility/conditions");
    let variants = variants![
        "eq" => TextInput::make("a").visible_when("type", "business"),
        "op" => TextInput::make("a").visible_when("age", Op::Gte.value(18)),
        "in" => TextInput::make("a").visible_when("country", ["IN", "US"]),
        "valueless" => TextInput::make("a").visible_when("bio", Op::NotEmpty),
        "bool" => TextInput::make("a").visible_when("active", true),
        "enum" => TextInput::make("a").visible_when("plan", Plan::Team),
        "negate" => TextInput::make("a").hidden_when("tags", Op::Contains.value("vip")),
        "many" => TextInput::make("a")
            .visible_when("a", Op::Truthy)
            .visible_when("b", Op::NotEq.value("x"))
            .hidden_when("c", Op::Empty),
        "null" => TextInput::make("a").visible_when("x", Value::Null),
    ];
    for (variant, field) in variants {
        assert_matches(
            &format!("visibility/conditions {variant}"),
            &field.schema()["visibility"],
            &golden[variant],
        );
    }
}

#[test]
fn icons() {
    let set: serde_json::Map<String, Value> = Icon::set().map(|(name, path)| (name.to_owned(), path.into())).collect();
    assert_golden("icons/set", &Value::Object(set));

    let grouped: serde_json::Map<String, Value> = Icon::grouped()
        .into_iter()
        .map(|(category, icons)| (category.to_owned(), json!(icons)))
        .collect();
    assert_golden("icons/grouped", &Value::Object(grouped));

    assert_golden("icons/built_in", &json!(Icon::BUILT_IN.to_vec()));
    assert_golden(
        "icons/svg",
        &json!({
            "rocket": Icon::svg(Some("rocket")),
            "shopping-cart": Icon::svg(Some("shopping-cart")),
            "shopping_cart": Icon::svg(Some("shopping_cart")),
            "ShoppingCart": Icon::svg(Some("ShoppingCart")),
            "user": Icon::svg(Some("user")),
            "missing": Icon::svg(Some("does-not-exist")),
        }),
    );
    assert_golden("icons/names_count", &json!(Icon::names().len()));
}

#[test]
fn select_options_serialize_in_the_contract_order() {
    let option = SelectOption::new(1, "Admin").description("Everything").disabled(true);

    assert_eq!(
        serde_json::to_string(&option).unwrap(),
        r#"{"value":1,"label":"Admin","description":"Everything","disabled":true}"#
    );
}
