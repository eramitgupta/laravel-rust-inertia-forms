//! The `erag:install-inertia-forms` and `make:form` commands, and the files they write. Each test
//! runs in an empty application folder of its own.

mod common;

#[path = "../stubs/inertia_forms.rs"]
mod config_stub;
#[path = "../stubs/form.rs"]
mod form_stub;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use common::forms::AuthorForm;
use erag_inertia_forms::Config;
use erag_inertia_forms::prelude::*;
use laravel::Application;
use laravel::config::Env;
use laravel::testing::{MakesConsoleRequests, TestCommandResult};
use serde_json::json;

const CONFIG: &str = "src/config/inertia_forms.rs";

static FOLDERS: AtomicUsize = AtomicUsize::new(0);

/// A test application in a new, empty folder.
fn fresh() -> Application {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("console")
        .join(FOLDERS.fetch_add(1, Ordering::Relaxed).to_string());
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    common::configure_at(&folder).create()
}

fn base_path() -> PathBuf {
    laravel::config().app.base_path.clone()
}

fn read(path: &str) -> String {
    fs::read_to_string(base_path().join(path)).unwrap_or_else(|error| panic!("read {path}: {error}"))
}

/// Everything the command printed, on either stream.
fn printed(result: &TestCommandResult) -> String {
    format!("{}{}", result.output(), result.error_output())
}

/// The files in the application's folder, from it, with `/` between folders on every platform.
fn files(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            let relative = path.strip_prefix(base_path()).unwrap();
            let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
            found.push(parts.join("/"));
        }
    }
    found
}

#[laravel::test(app = fresh)]
async fn install_publishes_only_the_config(app: Application) {
    let result = app.command("erag:install-inertia-forms").await;

    result.assert_successful();
    assert!(printed(&result).contains("PUBLISHED"));
    assert_eq!(read(CONFIG), include_str!("../stubs/inertia_forms.rs"));
    assert_eq!(files(&base_path()), [CONFIG]);
}

#[laravel::test(app = fresh)]
async fn install_keeps_the_published_config_unless_forced(app: Application) {
    fs::create_dir_all(base_path().join("src/config")).unwrap();
    fs::write(base_path().join(CONFIG), "// mine\n").unwrap();

    let kept = app.command("erag:install-inertia-forms").await;
    kept.assert_successful();
    assert!(printed(&kept).contains("SKIPPED"));
    assert_eq!(read(CONFIG), "// mine\n");

    app.command("erag:install-inertia-forms --force")
        .await
        .assert_successful();
    assert!(read(CONFIG).contains("search_uri"));
}

#[laravel::test(app = fresh)]
async fn install_shows_the_frontend_packages_and_the_next_steps(app: Application) {
    let result = app.command("erag:install-inertia-forms").await;
    let printed = printed(&result);

    result.assert_successful();
    for expected in [
        "pub mod inertia_forms;",
        "config.set(crate::config::inertia_forms::inertia_forms(env));",
        "npm install @erag/inertia-forms-vue",
        "npm install @erag/inertia-forms-react",
        "npm install @erag/inertia-forms-svelte",
        r#"@source "../../node_modules/@erag/inertia-forms-vue/dist";"#,
        "laravel make:form CreateUserForm",
        "https://erag.in/laravel-inertia-forms/",
    ] {
        assert!(printed.contains(expected), "the output shows {expected}:\n{printed}");
    }
}

#[laravel::test(app = fresh)]
async fn make_form_writes_a_form_from_the_stub(app: Application) {
    let result = app.command("make:form CreateUserForm").await;

    result.assert_successful();
    assert!(printed(&result).contains("Form [src/forms/create_user_form.rs] created successfully."));
    assert!(printed(&result).contains("pub mod forms;"));
    assert!(printed(&result).contains("InertiaFormsServiceProvider::new().form::<CreateUserForm>()"));
    assert_eq!(
        read("src/forms/create_user_form.rs"),
        include_str!("../stubs/form.rs")
            .replace("DummyForm", "CreateUserForm")
            .replace("dummy_form", "create_user_form")
    );
    assert_eq!(read("src/forms/mod.rs"), "pub mod create_user_form;\n");
}

#[laravel::test(app = fresh)]
async fn make_form_names_the_form_and_adds_it_to_the_forms_module(app: Application) {
    fs::create_dir_all(base_path().join("src/forms")).unwrap();
    fs::write(base_path().join("src/forms/mod.rs"), "pub mod contact_form;").unwrap();
    fs::write(base_path().join("src/lib.rs"), "pub mod forms;\n").unwrap();

    let result = app.command("make:form invoice_form").await;

    result.assert_successful();
    assert!(!printed(&result).contains("pub mod forms;"));
    assert!(read("src/forms/invoice_form.rs").contains("pub struct InvoiceForm;"));
    assert!(read("src/forms/invoice_form.rs").contains("impl Form for InvoiceForm {"));
    assert!(read("src/forms/invoice_form.rs").contains(r#"const KEY: &str = "invoice_form";"#));
    assert_eq!(
        read("src/forms/mod.rs"),
        "pub mod contact_form;\npub mod invoice_form;\n"
    );
}

#[laravel::test(app = fresh)]
async fn make_form_keeps_a_form_that_exists(app: Application) {
    fs::create_dir_all(base_path().join("src/forms")).unwrap();
    fs::write(base_path().join("src/forms/create_user_form.rs"), "// mine\n").unwrap();

    let result = app.command("make:form CreateUserForm").await;

    result.assert_failed();
    assert!(printed(&result).contains("Form already exists."));
    assert_eq!(read("src/forms/create_user_form.rs"), "// mine\n");
}

#[laravel::test(app = fresh)]
async fn make_form_rejects_names_that_cant_name_a_type(app: Application) {
    app.command_args(["make:form", "2fast"]).await.assert_failed();
    app.command_args(["make:form", "user-form!"]).await.assert_failed();

    assert_eq!(files(&base_path()), Vec::<String>::new());
}

#[test]
fn the_form_stub_is_a_working_form() {
    let form = form_stub::DummyForm::make();

    assert_eq!(form_stub::DummyForm::KEY, "dummy_form");
    assert_eq!(form.data(), json!({"name": ""}));
    assert_eq!(form.rules(&form.data()).names("name"), Some(vec!["required", "string"]));
}

#[laravel::test]
fn the_config_stub_has_the_package_defaults() {
    assert_eq!(config_stub::inertia_forms(&Env::default()), Config::default());
}

#[laravel::test]
fn the_config_stub_reads_every_variable_like_the_section() {
    let env = Env::from_iter([
        ("INERTIA_FORMS_THROW_ON_UNAUTHORIZED", "true"),
        ("INERTIA_FORMS_SEARCH_URI", "forms/search"),
        ("INERTIA_FORMS_SEARCH_PER_MINUTE", "30"),
        ("INERTIA_FORMS_WIZARD_URI", "forms/step"),
        ("INERTIA_FORMS_WIZARD_PER_MINUTE", "20"),
    ]);

    assert_eq!(config_stub::inertia_forms(&env), Config::from_env(&env));
    env.validate().expect("every variable is valid");
}

/// An application that loads the config file, as `src/app.rs` does.
fn with_the_config_file() -> Application {
    common::configure()
        .with_env("INERTIA_FORMS_SEARCH_URI", "forms/search")
        .with_config(|config, env| {
            config.set(config_stub::inertia_forms(env));
        })
        .create()
}

#[laravel::test(app = with_the_config_file)]
async fn the_config_stub_loads_as_the_application_s_config_file(_app: Application) {
    let props = AuthorForm::make().to_props(&common::request()).await.unwrap();

    assert_eq!(
        props["fieldsets"][0]["fields"][0]["search"]["url"],
        "http://localhost/forms/search"
    );
}
