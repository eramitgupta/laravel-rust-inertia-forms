//! Icons: the set sent as SVG, the icons the browser draws, and icons added in code or config.

use std::sync::{Mutex, MutexGuard, PoisonError};

use erag_inertia_forms::fields::{Callout, Fieldset, Submit, TextInput};
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::{Config, Icon};
use laravel::Application;
use serde_json::Value;

use crate::common;

/// Registered icons are shared by every test, so the tests that read or change them take turns.
static ICONS: Mutex<()> = Mutex::new(());

fn icons() -> MutexGuard<'static, ()> {
    ICONS.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn set_icons_are_sent_as_svg_and_built_in_ones_left_to_the_browser() {
    let _icons = icons();

    assert!(Icon::svg(Some("rocket")).unwrap().starts_with(r#"<path d="M"#));
    assert_eq!(Icon::svg(Some("user")), None);
    assert_eq!(Icon::svg(Some("does-not-exist")), None);
    assert_eq!(Icon::svg(None), None);
    assert!(Icon::exists("user"));
    assert!(Icon::exists("rocket"));
    assert!(!Icon::exists("does-not-exist"));
}

#[test]
fn kebab_snake_and_pascal_case_names_are_accepted() {
    assert_eq!(Icon::svg(Some("shopping-cart")), Icon::svg(Some("shoppingCart")));
    assert_eq!(Icon::svg(Some("shopping_cart")), Icon::svg(Some("shoppingCart")));
    assert!(Icon::svg(Some("ShoppingCart")).is_some());
    assert!(Icon::exists("map-pin"));
}

#[test]
fn more_than_200_icons_ship_without_overlapping_the_built_in_ones() {
    let _icons = icons();

    assert!(Icon::set().all(|(name, _)| !Icon::BUILT_IN.contains(&name)));
    assert!(Icon::names().len() > 200);
}

#[test]
fn every_icon_in_the_set_has_a_path_and_a_category() {
    for (name, path) in Icon::set() {
        assert!(path.starts_with('M'), "{name} starts with a move");
    }
    let grouped = Icon::grouped();
    assert!(grouped.iter().any(|(category, _)| *category == "People"));
    assert!(grouped.iter().all(|(category, _)| !category.is_empty()));

    let grouped: Vec<&str> = grouped.into_iter().flat_map(|(_, names)| names).collect();
    let set: Vec<&str> = Icon::set().map(|(name, _)| name).collect();
    assert_eq!(grouped, set);

    let (_, rocket) = Icon::set().find(|(name, _)| *name == "rocket").unwrap();
    assert_eq!(Icon::svg(Some("rocket")).unwrap(), format!(r#"<path d="{rocket}"/>"#));
}

fn with_brand_mark() -> Application {
    common::configure()
        .with_config(|config, _| {
            config
                .section_mut::<Config>()
                .icons
                .push(("brand-mark".into(), r#"<path d="M4 4h16"/>"#.into()));
        })
        .create()
}

#[laravel::test(app = with_brand_mark)]
fn icons_from_code_and_config_replace_package_icons(_app: Application) {
    let _icons = icons();
    Icon::register("bolt", r#"<path d="M13 2 4 14h7l-1 8 9-12h-7z"/>"#).unwrap();
    Icon::register("dot", "M12 12h.01").unwrap();
    Icon::register(
        "box",
        r#"<svg viewBox="0 0 24 24" fill="none"><rect x="3" y="3" width="18" height="18"/></svg>"#,
    )
    .unwrap();
    Icon::register("user", r#"<circle cx="12" cy="12" r="4"/>"#).unwrap();

    let svg = |name| Icon::svg(Some(name)).unwrap_or_default();
    let checks = [
        (svg("bolt"), r#"<path d="M13 2 4 14h7l-1 8 9-12h-7z"/>"#),
        (svg("dot"), r#"<path d="M12 12h.01"/>"#),
        (svg("box"), r#"<rect x="3" y="3" width="18" height="18"/>"#),
        (svg("user"), r#"<circle cx="12" cy="12" r="4"/>"#),
        (svg("brandMark"), r#"<path d="M4 4h16"/>"#),
    ];
    let names = Icon::names();
    Icon::flush_registered();

    for (actual, expected) in checks {
        assert_eq!(actual, expected);
    }
    assert!(names.contains(&"bolt".to_owned()));
    assert!(names.contains(&"brandMark".to_owned()));
}

fn with_unsafe_icon() -> Application {
    common::configure()
        .with_config(|config, _| {
            config
                .section_mut::<Config>()
                .icons
                .push(("bad-mark".into(), "<script>alert(1)</script>".into()));
        })
        .create()
}

#[derive(Default)]
struct LaunchForm;

impl Form for LaunchForm {
    fn fields(&self) -> Vec<Item> {
        fields![Fieldset::make("Launch").fields(fields![
            TextInput::make("name"),
            Submit::make("Launch").icon("bad-mark"),
        ])]
    }
}

#[derive(Default)]
struct SendForm;

impl Form for SendForm {
    fn fields(&self) -> Vec<Item> {
        fields![Submit::make("Send").icon("rocket")]
    }
}

// The lock keeps another test from registering `bad-mark` while this one renders.
#[allow(clippy::await_holding_lock)]
#[laravel::test(app = with_unsafe_icon)]
async fn a_form_using_an_unsafe_icon_from_config_fails_to_render(_app: Application) {
    let _icons = icons();
    let request = common::request();

    let error = LaunchForm::make()
        .to_props(&request)
        .await
        .expect_err("the unsafe icon fails the render");
    assert!(error.to_string().contains("plain SVG shapes"), "{error}");
    assert_eq!(Icon::svg(Some("bad-mark")), None);
    assert!(
        SendForm::make().to_props(&request).await.is_ok(),
        "an unsafe icon that no form uses is never checked"
    );
}

// The lock keeps other tests from changing the registered icons while the form renders. Each test
// runs on its own runtime, so it can't deadlock.
#[allow(clippy::await_holding_lock)]
#[laravel::test(app = with_unsafe_icon)]
async fn a_registered_icon_is_used_before_an_unsafe_one_from_config(_app: Application) {
    let _icons = icons();
    Icon::register("bad-mark", r#"<path d="M4 4h16"/>"#).unwrap();
    let props = LaunchForm::make().to_props(&common::request()).await;
    Icon::flush_registered();

    let props = props.expect("the registered icon renders");
    let submit = &props["fieldsets"][0]["fields"][1];
    assert_eq!(submit["iconSvg"], r#"<path d="M4 4h16"/>"#);
}

#[test]
fn icons_with_scripts_event_handlers_or_external_references_are_rejected() {
    for svg in [
        "<script>alert(1)</script>",
        r#"<path d="M0 0" onload="alert(1)"/>"#,
        r#"<use href="https://example.com/icons.svg#x"/>"#,
    ] {
        assert!(Icon::register("bad", svg).is_err(), "{svg} is rejected");
    }
}

#[test]
fn submit_buttons_fieldsets_and_callouts_carry_the_svg() {
    let _icons = icons();
    let icon_svg = |schema: serde_json::Map<String, Value>| schema["iconSvg"].clone();
    let starts_with_path = |svg: Value| svg.as_str().is_some_and(|svg| svg.starts_with("<path"));

    assert!(starts_with_path(icon_svg(
        Submit::make("Launch").icon("rocket").schema()
    )));
    assert_eq!(icon_svg(Submit::make("Invite").icon("user").schema()), Value::Null);
    assert!(starts_with_path(
        Fieldset::make("Shipping")
            .icon("truck")
            .fields(fields![TextInput::make("city")])
            .schema()["iconSvg"]
            .clone()
    ));
    assert!(starts_with_path(icon_svg(
        Callout::make("Heads up").icon("bell").schema()
    )));
    assert_eq!(icon_svg(Callout::make("Heads up").schema()), Value::Null);
}
