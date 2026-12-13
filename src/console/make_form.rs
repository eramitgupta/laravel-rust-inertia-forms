//! The `make:form` command.

use std::fs;

use laravel::console::{Console, command};
use laravel::str::Str as _;

/// The form file the command fills in, with `DummyForm` for the form's name and `dummy_form` for
/// its key.
const STUB: &str = include_str!("../../stubs/form.rs");

/// Create a new Inertia form.
#[command("make:form")]
pub async fn make_form(
    /// The name of the form, such as `CreateUserForm`.
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let form = name.studly();
    if !is_identifier(&form) {
        console.error(format!(
            "The form name `{name}` can only have letters, digits and underscores, and can't start with a digit."
        ));
        return Ok(1);
    }

    let module = form.snake();
    let path = format!("src/forms/{module}.rs");
    let base_path = &laravel::config().app.base_path;
    if base_path.join(&path).exists() {
        console.error("Form already exists.");
        return Ok(1);
    }

    super::write(&path, &STUB.replace("DummyForm", &form).replace("dummy_form", &module))?;
    declare(&module)?;
    console.info(format!("Form [{path}] created successfully."));

    let mut steps = Vec::new();
    let lib = fs::read_to_string(base_path.join("src/lib.rs")).unwrap_or_default();
    if !lib
        .lines()
        .any(|line| line.trim_start_matches("pub ").trim() == "mod forms;")
    {
        steps.push("Add `pub mod forms;` to src/lib.rs to use the forms in src/forms/.".to_owned());
    }
    steps.push(format!(
        "If the form has a remote select or is a wizard, register it in src/app.rs: \
         `InertiaFormsServiceProvider::new().form::<{form}>()`."
    ));
    console.note("Next steps", steps.join("\n"));

    Ok(0)
}

/// Adds `pub mod {module};` to `src/forms/mod.rs`, creating the file when it's missing.
fn declare(module: &str) -> laravel::Result<()> {
    const PATH: &str = "src/forms/mod.rs";
    let existing = fs::read_to_string(laravel::config().app.base_path.join(PATH)).unwrap_or_default();
    let declaration = format!("pub mod {module};");
    if existing.lines().any(|line| line.trim() == declaration) {
        return Ok(());
    }

    let mut contents = existing;
    if !contents.is_empty() && !contents.ends_with('\n') {
        contents.push('\n');
    }
    contents.push_str(&declaration);
    contents.push('\n');
    super::write(PATH, &contents)
}

/// Whether `name` can name a Rust type.
fn is_identifier(name: &str) -> bool {
    name.chars().next().is_some_and(|first| first.is_ascii_alphabetic())
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
}
