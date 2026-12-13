//! The package's console commands.

mod install;
mod make_form;

use std::fs;
use std::path::Path;

use laravel::ErrorContext as _;

/// Writes `contents` to `path` under the application's base path, creating its folder.
fn write(path: &str, contents: &str) -> laravel::Result<()> {
    let file = laravel::config().app.base_path.join(path);
    let write = |file: &Path| {
        fs::create_dir_all(file.parent().expect("the path has a folder"))?;
        fs::write(file, contents)
    };
    write(&file).with_context(|| format!("failed to write `{path}`"))
}
