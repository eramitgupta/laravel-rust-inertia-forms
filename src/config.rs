//! The package's settings, read from the `INERTIA_FORMS_*` environment variables.

use laravel::config::Section;
use laravel::str::Str;

/// The package's settings.
///
/// Change them in `src/app.rs` after registering the provider:
///
/// ```
/// use erag_inertia_forms::Config;
/// use laravel::foundation::ApplicationBuilder;
///
/// fn configure(app: ApplicationBuilder) -> ApplicationBuilder {
///     app.with_config(|config, _| {
///         let forms = config.section_mut::<Config>();
///         forms.search_per_minute = 120;
///         forms.icons.push(("bolt".into(), r#"<path d="M13 2 4 14h7l-1 8 9-12h-7z"/>"#.into()));
///     })
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Section)]
pub struct Config {
    /// Whether a form that isn't authorized fails with a `403` instead of rendering empty.
    #[env("INERTIA_FORMS_THROW_ON_UNAUTHORIZED", default = false)]
    pub throw_on_unauthorized: bool,
    /// The URI of the remote select search endpoint.
    #[env("INERTIA_FORMS_SEARCH_URI", default = "_inertia-forms/search")]
    pub search_uri: String,
    /// How many searches each client may make a minute.
    #[env("INERTIA_FORMS_SEARCH_PER_MINUTE", default = 60)]
    pub search_per_minute: u32,
    /// The URI of the wizard step check endpoint.
    #[env("INERTIA_FORMS_WIZARD_URI", default = "_inertia-forms/validate-step")]
    pub wizard_uri: String,
    /// How many step checks each client may make a minute.
    #[env("INERTIA_FORMS_WIZARD_PER_MINUTE", default = 60)]
    pub wizard_per_minute: u32,
    /// Your own icons, as `(name, svg)` pairs: the inside of a 24×24 stroke icon, a bare path `d`
    /// value, or a whole `<svg>` element. A name that already exists replaces that icon. A form
    /// using an icon whose markup holds a script, an event handler or an external reference fails
    /// to render with [`InvalidIcon`](crate::InvalidIcon).
    #[section(default = Vec::new())]
    pub icons: Vec<(String, String)>,
    /// The text the package adds to validation messages and field names. Change it to translate
    /// the messages or to word them your own way.
    #[section(default = Translations::default())]
    pub translations: Translations,
}

/// The text the package adds to validation messages and to the names those messages show.
///
/// `:attribute` is the field's label. The other placeholders each text names are filled in by the
/// package.
///
/// ```
/// use erag_inertia_forms::Config;
/// use laravel::foundation::ApplicationBuilder;
///
/// fn configure(app: ApplicationBuilder) -> ApplicationBuilder {
///     app.with_config(|config, _| {
///         let text = &mut config.section_mut::<Config>().translations;
///         text.composer_required = "Schreib eine Nachricht oder hänge eine Datei an.".into();
///     })
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Translations {
    /// The name of a block's type in messages, with `:label`, the blocks field's label.
    pub blocks_type_attribute: String,
    /// The name of a field inside a block or repeater item, with `:field`, the field's label,
    /// `:block`, the block's label, and `:position`, the item's position from 1.
    pub blocks_item_field_attribute: String,
    /// The name of a repeater's items when [`Repeater::item_label`](crate::fields::Repeater::item_label)
    /// isn't set.
    pub repeater_item: String,
    /// The message when a remote select's value isn't one of its records.
    pub combobox_invalid: String,
    /// The message when a required composer has neither a message nor an attachment.
    pub composer_required: String,
    /// The name of a composer's attachments, with `:label`, the composer's label.
    pub composer_attachments_attribute: String,
    /// The name of one composer attachment, with `:label`, the composer's label.
    pub composer_attachment_attribute: String,
    /// The name of a key-value field's key column when its key label isn't set.
    pub key_value_key: String,
    /// The name of a key-value field's value column when its value label isn't set.
    pub key_value_value: String,
    /// The name of one cell of a key-value field, with `:label`, the field's label, `:column`,
    /// the column's name in lower case, and `:position`, the row's position from 1.
    pub key_value_cell_attribute: String,
    /// The message when a required key-value field has no row with a key.
    pub key_value_required: String,
    /// The message when a key-value row has a value but no key.
    pub key_value_key_required_with: String,
    /// The message when two key-value rows have the same key.
    pub key_value_key_distinct: String,
    /// The message when a link must start with a scheme, with `:scheme`, such as `https://`.
    pub link_scheme_required: String,
    /// The message when a link's scheme isn't allowed, with `:schemes`, the allowed schemes.
    pub link_scheme_not_allowed: String,
    /// The text between the schemes of [`link_scheme_not_allowed`](Self::link_scheme_not_allowed).
    pub link_scheme_separator: String,
    /// The message when a link isn't a valid URL.
    pub link_invalid: String,
    /// The name of a structured link's text, with `:label`, the link's label.
    pub link_label_attribute: String,
    /// The name of a structured link's target, with `:label`, the link's label.
    pub link_target_attribute: String,
    /// The message when a one-time code has the wrong length, with `:length`.
    pub otp_size: String,
    /// The message when a letters-and-numbers one-time code has other characters.
    pub otp_alphanumeric: String,
    /// The message when a numeric one-time code has other characters.
    pub otp_numeric: String,
    /// The message when a lower-case slug with dashes has other characters.
    pub slug_format_lowercase_dashes: String,
    /// The message when a lower-case slug with underscores has other characters.
    pub slug_format_lowercase_underscores: String,
    /// The message when a slug with dashes has other characters.
    pub slug_format_dashes: String,
    /// The message when a slug with underscores has other characters.
    pub slug_format_underscores: String,
}

impl Default for Translations {
    fn default() -> Self {
        Self {
            blocks_type_attribute: ":label block type".into(),
            blocks_item_field_attribute: ":field (:block :position)".into(),
            repeater_item: "Item".into(),
            combobox_invalid: "The selected :attribute is invalid.".into(),
            composer_required: "Write a message or attach a file.".into(),
            composer_attachments_attribute: ":label attachments".into(),
            composer_attachment_attribute: ":label attachment".into(),
            key_value_key: "Key".into(),
            key_value_value: "Value".into(),
            key_value_cell_attribute: ":label :column (row :position)".into(),
            key_value_required: "The :attribute field needs at least one entry.".into(),
            key_value_key_required_with: "The :attribute field is required when a value is filled in.".into(),
            key_value_key_distinct: "The :attribute is used more than once.".into(),
            link_scheme_required: "The :attribute must start with :scheme.".into(),
            link_scheme_not_allowed: "The :attribute must use :schemes.".into(),
            link_scheme_separator: " or ".into(),
            link_invalid: "The :attribute must be a valid URL.".into(),
            link_label_attribute: ":label text".into(),
            link_target_attribute: ":label target".into(),
            otp_size: "The :attribute must be :length characters.".into(),
            otp_alphanumeric: "The :attribute may only contain letters and numbers.".into(),
            otp_numeric: "The :attribute may only contain numbers.".into(),
            slug_format_lowercase_dashes:
                "The :attribute may only contain lower-case letters, numbers and single dashes.".into(),
            slug_format_lowercase_underscores:
                "The :attribute may only contain lower-case letters, numbers and single underscores.".into(),
            slug_format_dashes: "The :attribute may only contain letters, numbers and single dashes.".into(),
            slug_format_underscores: "The :attribute may only contain letters, numbers and single underscores.".into(),
        }
    }
}

/// Fills the `:name` placeholders of `text`, also as `:Name` with a capital and `:NAME` in
/// capitals. Longer names are filled first, so `:label` never eats the start of `:labels`.
pub(crate) fn fill(text: &str, replacements: &[(&str, &str)]) -> String {
    let mut sorted = replacements.to_vec();
    sorted.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let mut text = text.to_owned();
    for (name, value) in sorted {
        text = text
            .replace(&format!(":{}", name.to_uppercase()), &value.to_uppercase())
            .replace(&format!(":{}", name.upper_first()), &value.upper_first())
            .replace(&format!(":{name}"), value);
    }
    text
}

impl Config {
    /// The application's settings, or the defaults outside an application.
    pub(crate) fn current() -> Self {
        if laravel::context::Context::current().is_none() {
            return Self::default();
        }
        laravel::config().get::<Self>().cloned().unwrap_or_default()
    }
}
