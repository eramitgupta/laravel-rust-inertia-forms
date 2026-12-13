use erag_inertia_forms::{Config, Translations};
use laravel::config::Env;

pub fn inertia_forms(env: &Env) -> Config {
    Config {
        // Unauthorized Forms: a form that isn't authorized renders as an empty form. Turn this
        // on to fail with a 403 instead.
        throw_on_unauthorized: env.get("INERTIA_FORMS_THROW_ON_UNAUTHORIZED").unwrap_or(false),

        // Remote Select Search: selects that use `search_using` load their options from this
        // endpoint. The request carries the encrypted name of a registered form, so only your
        // forms can be searched, and each form's `authorize` decides who may search it.
        search_uri: env
            .get("INERTIA_FORMS_SEARCH_URI")
            .unwrap_or_else(|| "_inertia-forms/search".to_owned()),
        search_per_minute: env.get("INERTIA_FORMS_SEARCH_PER_MINUTE").unwrap_or(60),

        // Wizard Step Validation: wizard forms check each step on the server before moving on.
        // The request carries the encrypted name of a registered form, like the search endpoint.
        wizard_uri: env
            .get("INERTIA_FORMS_WIZARD_URI")
            .unwrap_or_else(|| "_inertia-forms/validate-step".to_owned()),
        wizard_per_minute: env.get("INERTIA_FORMS_WIZARD_PER_MINUTE").unwrap_or(60),

        // Icons: your own icons for `icon()`, as (name, SVG) pairs. Use the inside of a 24×24
        // stroke icon, a bare path "d" value, or a full <svg> element. A name that already
        // exists replaces the package's icon.
        //
        // icons: vec![("bolt".into(), r#"<path d="M13 2 4 14h7l-1 8 9-12h-7z"/>"#.into())],
        icons: Vec::new(),

        // Messages: the text the package adds to validation messages and to the names they show.
        // Change a field to word a message your own way or to translate it.
        translations: Translations::default(),
    }
}
