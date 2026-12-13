//! The `erag:install-inertia-forms` command.

use laravel::console::{Console, command};

/// Where the config file goes, from the application's base path.
const CONFIG: &str = "src/config/inertia_forms.rs";

/// Publish the Inertia Forms config and show the frontend setup.
#[command("erag:install-inertia-forms")]
pub async fn install_inertia_forms(
    /// Overwrite the config if it was already published.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    console.info("Installing Inertia Forms.");

    publish(console, CONFIG, include_str!("../../stubs/inertia_forms.rs"), force)?;
    next_steps(console);

    Ok(())
}

/// Writes one file unless it exists, and reports whether it was written or kept.
fn publish(console: &mut Console, path: &str, contents: &str, force: bool) -> laravel::Result<()> {
    let existed = laravel::config().app.base_path.join(path).exists();
    if !existed || force {
        super::write(path, contents)?;
    }

    let status = if existed && !force {
        "<fg=yellow;options=bold>SKIPPED</> (already exists, use --force to replace it)"
    } else {
        "<fg=green;options=bold>PUBLISHED</>"
    };
    let dots = ".".repeat(60_usize.saturating_sub(path.len()));
    console.markup(format!("  {path} <fg=gray>{dots}</> {status}"));

    Ok(())
}

fn next_steps(console: &mut Console) {
    console.new_line();
    console.info("Next steps");

    console.line("  1. Load the config, in src/config/mod.rs and src/app.rs:");
    console.new_line();
    console.markup("     <fg=gray>pub mod inertia_forms;</>");
    console.markup("     <fg=gray>config.set(crate::config::inertia_forms::inertia_forms(env));</>");

    console.new_line();
    console.line("  2. Install the frontend package for your stack:");
    console.new_line();
    console.markup("     <fg=gray>npm install @erag/inertia-forms-vue</>     <fg=gray;options=bold># Vue</>");
    console.markup("     <fg=gray>npm install @erag/inertia-forms-react</>   <fg=gray;options=bold># React</>");
    console.markup("     <fg=gray>npm install @erag/inertia-forms-svelte</>  <fg=gray;options=bold># Svelte</>");

    console.new_line();
    console.markup("  3. Let Tailwind scan it, in <fg=cyan>resources/css/app.css</> (use the package you installed):");
    console.new_line();
    console.markup(r#"     <fg=gray>@source "../../node_modules/@erag/inertia-forms-vue/dist";</>"#);

    console.new_line();
    console.line("  4. Create your first form:");
    console.new_line();
    console.markup("     <fg=gray>laravel make:form CreateUserForm</>");

    console.new_line();
    console.markup("  Docs: <fg=cyan>https://erag.in/laravel-inertia-forms/</>");
    console.new_line();
}
