//! Fields where the user types text.

use serde_json::{Map, Value, json};

use laravel::validation::Rule;

use super::{Base, Field, Num, count};
use crate::config::fill;
use crate::data;
use crate::rules::{self, Length, LinkMessages, LinkUrl, Numeric};
use crate::validation::{FieldRules, Scope};

/// The step of a [`TextInput`]: a number, or text such as `"0.01"` or `"any"`.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// A number, such as `0.25`.
    Number(Num),
    /// Text, sent as it's written.
    Text(String),
}

impl Step {
    fn json(self) -> Value {
        match self {
            Self::Number(number) => number.json(),
            Self::Text(text) => Value::String(text),
        }
    }
}

macro_rules! step_from_number {
    ($($type:ty),*) => {$(
        impl From<$type> for Step {
            fn from(number: $type) -> Self {
                Self::Number(number.into())
            }
        }
    )*};
}

step_from_number!(i8, i16, i32, i64, u8, u16, u32, f32, f64, Num);

impl From<&str> for Step {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Step {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

/// A one-line input: text, email, password, number, URL, phone or search.
///
/// ```
/// use erag_inertia_forms::fields::TextInput;
/// use erag_inertia_forms::prelude::*;
///
/// TextInput::make("email").email().required();
/// TextInput::make("age").number().min(18).max(99);
/// TextInput::make("website").url().prefix("https://");
/// ```
#[derive(Clone, Debug)]
pub struct TextInput {
    base: Base,
    kind: String,
    min_length: Option<u32>,
    max_length: Option<u32>,
    min: Option<Num>,
    max: Option<Num>,
    step: Option<Value>,
    prefix: Option<String>,
    suffix: Option<String>,
    autocomplete: Option<String>,
}

impl TextInput {
    /// A text input named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            kind: "text".to_owned(),
            min_length: None,
            max_length: None,
            min: None,
            max: None,
            step: None,
            prefix: None,
            suffix: None,
            autocomplete: None,
        }
    }

    /// The input's `type` attribute, such as `text`, `email` or `number`.
    #[must_use]
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = kind.into();
        self
    }

    /// An email address, checked with the `email` rule.
    #[must_use]
    pub fn email(self) -> Self {
        self.kind("email")
    }

    /// A password, hidden as it is typed.
    #[must_use]
    pub fn password(self) -> Self {
        self.kind("password")
    }

    /// A number, checked with the `numeric` rule and the [`min`](Self::min) and
    /// [`max`](Self::max) limits.
    #[must_use]
    pub fn number(self) -> Self {
        self.kind("number")
    }

    /// A URL, checked with the `url` rule.
    #[must_use]
    pub fn url(self) -> Self {
        self.kind("url")
    }

    /// A phone number.
    #[must_use]
    pub fn tel(self) -> Self {
        self.kind("tel")
    }

    /// A search box.
    #[must_use]
    pub fn search(self) -> Self {
        self.kind("search")
    }

    /// The fewest characters allowed.
    #[must_use]
    pub const fn min_length(mut self, length: u32) -> Self {
        self.min_length = Some(length);
        self
    }

    /// The most characters allowed.
    #[must_use]
    pub const fn max_length(mut self, length: u32) -> Self {
        self.max_length = Some(length);
        self
    }

    /// The smallest number allowed, for a [`number`](Self::number) input.
    #[must_use]
    pub fn min(mut self, min: impl Into<Num>) -> Self {
        self.min = Some(min.into());
        self
    }

    /// The largest number allowed, for a [`number`](Self::number) input.
    #[must_use]
    pub fn max(mut self, max: impl Into<Num>) -> Self {
        self.max = Some(max.into());
        self
    }

    /// The step between allowed numbers: a number, such as `0.01` for prices, or text, such as
    /// `"0.01"` or `"any"` to allow any number. Text is sent as it's written.
    ///
    /// ```
    /// use erag_inertia_forms::fields::TextInput;
    ///
    /// TextInput::make("price").number().step(0.01);
    /// TextInput::make("weight").number().step("any");
    /// ```
    #[must_use]
    pub fn step(mut self, step: impl Into<Step>) -> Self {
        self.step = Some(step.into().json());
        self
    }

    /// Text shown inside the input before the value, like `$` or `https://`.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Text shown inside the input after the value, like `kg`.
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// The `autocomplete` attribute, such as `email` or `new-password`. Password inputs default
    /// to `current-password`.
    #[must_use]
    pub fn autocomplete(mut self, autocomplete: impl Into<String>) -> Self {
        self.autocomplete = Some(autocomplete.into());
        self
    }
}

impl Field for TextInput {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "TextInput"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let mut rules: Vec<(&'static str, Rule)> = Vec::new();
        if self.kind == "number" {
            rules.push(("numeric", Rule::custom(Numeric)));
            if let Some(min) = self.min {
                rules.push(("min_value", Rule::min_value(min.rule_number())));
            }
            if let Some(max) = self.max {
                rules.push(("max_value", Rule::max_value(max.rule_number())));
            }
        } else {
            rules.push(("string", Rule::string()));
            match self.kind.as_str() {
                "email" => rules.push(("email", Rule::email())),
                "url" => rules.push(("url", Rule::url(["http", "https"]))),
                _ => {}
            }
            rules.extend(length_rules(self.min_length, self.max_length));
        }
        scope.rules(&self.base, rules)
    }

    fn props(&self) -> Map<String, Value> {
        let autocomplete = self
            .autocomplete
            .clone()
            .or_else(|| (self.kind == "password").then(|| "current-password".to_owned()));
        Map::from_iter([
            ("type".to_owned(), self.kind.clone().into()),
            ("minLength".to_owned(), self.min_length.into()),
            ("maxLength".to_owned(), self.max_length.into()),
            ("min".to_owned(), self.min.map_or(Value::Null, Num::json)),
            ("max".to_owned(), self.max.map_or(Value::Null, Num::json)),
            ("step".to_owned(), self.step.clone().unwrap_or_default()),
            ("prefix".to_owned(), self.prefix.clone().into()),
            ("suffix".to_owned(), self.suffix.clone().into()),
            ("autocomplete".to_owned(), autocomplete.into()),
        ])
    }
}

/// A multi-line text box.
///
/// ```
/// use erag_inertia_forms::fields::Textarea;
///
/// Textarea::make("bio").rows(6).auto_resize().max_length(500).show_character_count();
/// ```
#[derive(Clone, Debug)]
pub struct Textarea {
    base: Base,
    rows: u32,
    auto_resize: bool,
    min_length: Option<u32>,
    max_length: Option<u32>,
    show_character_count: bool,
}

impl Textarea {
    /// A text box named `name`, three lines high.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            rows: 3,
            auto_resize: false,
            min_length: None,
            max_length: None,
            show_character_count: false,
        }
    }

    /// The height in lines.
    #[must_use]
    pub const fn rows(mut self, rows: u32) -> Self {
        self.rows = rows;
        self
    }

    /// Grows the box as the text gets longer.
    #[must_use]
    pub const fn auto_resize(mut self) -> Self {
        self.auto_resize = true;
        self
    }

    /// The fewest characters allowed.
    #[must_use]
    pub const fn min_length(mut self, length: u32) -> Self {
        self.min_length = Some(length);
        self
    }

    /// The most characters allowed.
    #[must_use]
    pub const fn max_length(mut self, length: u32) -> Self {
        self.max_length = Some(length);
        self
    }

    /// Shows how many characters are typed, and the limit when there is one.
    #[must_use]
    pub const fn show_character_count(mut self) -> Self {
        self.show_character_count = true;
        self
    }
}

impl Field for Textarea {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Textarea"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let mut rules = vec![("string", Rule::string())];
        rules.extend(length_rules(self.min_length, self.max_length));
        scope.rules(&self.base, rules)
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("rows".to_owned(), self.rows.into()),
            ("autoResize".to_owned(), self.auto_resize.into()),
            ("minLength".to_owned(), self.min_length.into()),
            ("maxLength".to_owned(), self.max_length.into()),
            ("showCharacterCount".to_owned(), self.show_character_count.into()),
        ])
    }
}

/// A value sent with the form without showing it, such as an ID.
///
/// ```
/// use erag_inertia_forms::fields::Hidden;
/// use erag_inertia_forms::prelude::*;
///
/// Hidden::make("user_id").default(5);
/// ```
#[derive(Clone, Debug)]
pub struct Hidden {
    base: Base,
}

impl Hidden {
    /// A hidden value named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self { base: Base::new(name) }
    }
}

impl Field for Hidden {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Hidden"
    }
}

/// A URL-safe slug, filled in live from another field, such as the title, until the user edits
/// it.
///
/// ```
/// use erag_inertia_forms::fields::Slug;
///
/// Slug::make("slug").from("title").prefix("example.com/blog/");
/// ```
#[derive(Clone, Debug)]
pub struct Slug {
    base: Base,
    from: Option<String>,
    separator: char,
    lowercase: bool,
    max_length: Option<u32>,
    prefix: Option<String>,
}

impl Slug {
    /// A slug named `name`, lower-case with dashes, up to 255 characters.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            from: None,
            separator: '-',
            lowercase: true,
            max_length: Some(255),
            prefix: None,
        }
    }

    /// The field the slug is made from, such as `title`.
    #[must_use]
    pub fn from(mut self, field: impl Into<String>) -> Self {
        self.from = Some(field.into());
        self
    }

    /// The character between words: `_`, or `-` for anything else.
    #[must_use]
    pub const fn separator(mut self, separator: char) -> Self {
        self.separator = if separator == '_' { '_' } else { '-' };
        self
    }

    /// Keeps upper-case letters instead of lower-casing the slug.
    #[must_use]
    pub const fn keep_case(mut self) -> Self {
        self.lowercase = false;
        self
    }

    /// The most characters allowed, or `None` for no limit.
    #[must_use]
    pub fn max_length(mut self, length: impl Into<Option<u32>>) -> Self {
        self.max_length = length.into();
        self
    }

    /// Text shown in front of the input, such as `example.com/blog/`.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }
}

impl Field for Slug {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Slug"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let texts = scope.translations();
        let letters = if self.lowercase { "a-z" } else { "A-Za-z" };
        let separator = laravel::validation::regex::escape(&self.separator.to_string());
        let message = match (self.lowercase, self.separator == '-') {
            (true, true) => &texts.slug_format_lowercase_dashes,
            (true, false) => &texts.slug_format_lowercase_underscores,
            (false, true) => &texts.slug_format_dashes,
            (false, false) => &texts.slug_format_underscores,
        };
        let mut rules = vec![("string", Rule::string())];
        rules.extend(length_rules(None, self.max_length));
        rules.push((
            "regex",
            rules::pattern(&format!("^[{letters}0-9]+(?:{separator}[{letters}0-9]+)*$")).message(message.clone()),
        ));
        scope.rules(&self.base, rules)
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("from".to_owned(), self.from.clone().into()),
            ("separator".to_owned(), self.separator.to_string().into()),
            ("lowercase".to_owned(), self.lowercase.into()),
            ("maxLength".to_owned(), self.max_length.into()),
            ("prefix".to_owned(), self.prefix.clone().into()),
        ])
    }
}

/// A one-time code, one box per character, with paste and browser autofill.
///
/// ```
/// use erag_inertia_forms::fields::OtpInput;
///
/// OtpInput::make("code").length(6).group_size(3).auto_submit();
/// ```
#[derive(Clone, Debug)]
pub struct OtpInput {
    base: Base,
    length: u8,
    alphanumeric: bool,
    masked: bool,
    group_size: Option<u8>,
    auto_submit: bool,
}

impl OtpInput {
    /// A six-digit code named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            length: 6,
            alphanumeric: false,
            masked: false,
            group_size: None,
            auto_submit: false,
        }
    }

    /// The number of characters, from 2 to 12.
    #[must_use]
    pub fn length(mut self, length: u8) -> Self {
        self.length = length.clamp(2, 12);
        self
    }

    /// Allows letters as well as digits. Letters are upper-cased.
    #[must_use]
    pub const fn alphanumeric(mut self) -> Self {
        self.alphanumeric = true;
        self
    }

    /// Hides the characters like a password.
    #[must_use]
    pub const fn password(mut self) -> Self {
        self.masked = true;
        self
    }

    /// Splits the boxes into groups, so `group_size(3)` shows `123 – 456`. `0` turns grouping off.
    #[must_use]
    pub const fn group_size(mut self, size: u8) -> Self {
        self.group_size = if size > 0 { Some(size) } else { None };
        self
    }

    /// Submits the form as soon as every box is filled in.
    #[must_use]
    pub const fn auto_submit(mut self) -> Self {
        self.auto_submit = true;
        self
    }
}

impl Field for OtpInput {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "OtpInput"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let texts = scope.translations();
        let (pattern, message) = if self.alphanumeric {
            ("^[A-Za-z0-9]+$", &texts.otp_alphanumeric)
        } else {
            ("^[0-9]+$", &texts.otp_numeric)
        };
        let size = fill(&texts.otp_size, &[("length", &self.length.to_string())]);
        scope.rules(
            &self.base,
            [
                ("string", Rule::string()),
                ("size", Rule::custom(Length(self.length.into())).message(size)),
                ("regex", rules::pattern(pattern).message(message.clone())),
            ],
        )
    }

    fn dehydrate(&self, value: Value) -> Value {
        if value.is_null() {
            value
        } else {
            Value::String(data::text(&value).to_uppercase())
        }
    }

    fn format_value(&self, value: Value) -> Value {
        Value::String(data::text(&value).to_uppercase())
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("length".to_owned(), self.length.into()),
            ("alphanumeric".to_owned(), self.alphanumeric.into()),
            ("masked".to_owned(), self.masked.into()),
            ("groupSize".to_owned(), self.group_size.into()),
            ("autoSubmit".to_owned(), self.auto_submit.into()),
        ])
    }
}

/// A URL. The value is a string, or `{"url": …, "label": …, "target": …}` with
/// [`with_label`](Self::with_label), [`with_target`](Self::with_target) or
/// [`structured`](Self::structured).
///
/// ```
/// use erag_inertia_forms::fields::Link;
///
/// Link::make("website");
/// Link::make("cta").with_label().with_target().allowed_schemes(["https", "mailto"]);
/// ```
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate setting the browser packages read"
)]
#[derive(Clone, Debug)]
pub struct Link {
    base: Base,
    structured: bool,
    with_label: bool,
    with_target: bool,
    require_scheme: bool,
    allowed_schemes: Vec<String>,
    label_placeholder: Option<String>,
}

impl Link {
    /// A URL field named `name`, allowing `http` and `https`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            structured: false,
            with_label: false,
            with_target: false,
            require_scheme: false,
            allowed_schemes: vec!["http".to_owned(), "https".to_owned()],
            label_placeholder: None,
        }
    }

    /// Stores a map with a `url` key instead of a string.
    #[must_use]
    pub const fn structured(mut self) -> Self {
        self.structured = true;
        self
    }

    /// Stores only the URL, as a string, without the link text or target.
    #[must_use]
    pub const fn plain(mut self) -> Self {
        self.structured = false;
        self.with_label = false;
        self.with_target = false;
        self
    }

    /// Adds a text box for the link text, and stores a map.
    #[must_use]
    pub const fn with_label(mut self) -> Self {
        self.with_label = true;
        self.structured = true;
        self
    }

    /// The placeholder of the link text box.
    #[must_use]
    pub fn label_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.label_placeholder = Some(placeholder.into());
        self
    }

    /// Adds a "Same tab / New tab" choice, and stores a map.
    #[must_use]
    pub const fn with_target(mut self) -> Self {
        self.with_target = true;
        self.structured = true;
        self
    }

    /// Rejects URLs typed without a scheme, such as `example.com/docs`.
    #[must_use]
    pub const fn require_scheme(mut self) -> Self {
        self.require_scheme = true;
        self
    }

    /// The schemes a URL may use, such as `["https", "mailto"]`. `http` and `https` unless set.
    #[must_use]
    pub fn allowed_schemes<I: IntoIterator<Item: AsRef<str>>>(mut self, schemes: I) -> Self {
        let mut allowed: Vec<String> = Vec::new();
        for scheme in schemes {
            let scheme = scheme
                .as_ref()
                .trim()
                .trim_end_matches([':', '/'])
                .trim()
                .to_lowercase();
            if !scheme.is_empty() && !allowed.contains(&scheme) {
                allowed.push(scheme);
            }
        }
        self.allowed_schemes = if allowed.is_empty() {
            vec!["http".to_owned(), "https".to_owned()]
        } else {
            allowed
        };
        self
    }

    /// Whether the value is a map instead of a string.
    #[must_use]
    pub const fn is_structured(&self) -> bool {
        self.structured
    }

    fn structure(&self, url: String, label: String, target: String) -> Value {
        let mut value = Map::from_iter([("url".to_owned(), Value::String(url))]);
        if self.with_label {
            value.insert("label".to_owned(), label.into());
        }
        if self.with_target {
            value.insert("target".to_owned(), target.into());
        }
        Value::Object(value)
    }
}

impl Link {
    fn url_rule(&self, texts: &crate::Translations) -> LinkUrl {
        let first = self.allowed_schemes.first().map_or("https", String::as_str);
        let schemes = self.allowed_schemes.join(&texts.link_scheme_separator);
        LinkUrl::new(
            self.allowed_schemes.clone(),
            self.require_scheme,
            LinkMessages {
                scheme_required: fill(&texts.link_scheme_required, &[("scheme", &format!("{first}://"))]),
                scheme_not_allowed: fill(&texts.link_scheme_not_allowed, &[("schemes", &schemes)]),
                invalid: texts.link_invalid.clone(),
            },
        )
    }
}

/// The targets a structured link may open in.
const TARGETS: [&str; 2] = ["_self", "_blank"];

/// The `min_length` and `max_length` rules of a text field's limits.
fn length_rules(min: Option<u32>, max: Option<u32>) -> Vec<(&'static str, Rule)> {
    let mut rules = Vec::new();
    if let Some(min) = min {
        rules.push(("min_length", Rule::min_length(count(min))));
    }
    if let Some(max) = max {
        rules.push(("max_length", Rule::max_length(count(max))));
    }
    rules
}

impl Field for Link {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Link"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let texts = scope.translations();
        let url_rules = || {
            [
                ("string", Rule::string()),
                ("max_length", Rule::max_length(2048)),
                ("link", Rule::custom(self.url_rule(texts))),
            ]
        };
        if !self.structured {
            return scope.rules(&self.base, url_rules());
        }

        let (name, label) = (scope.name(), scope.label());
        let mut keys = vec!["url"];
        if self.with_label {
            keys.push("label");
        }
        if self.with_target {
            keys.push("target");
        }
        let url = format!("{name}.url");
        let mut rules = scope
            .rules(&self.base, [rules::array_with_keys(&keys)])
            .presence(&url, self.base.is_required())
            .label(&url, label);
        for (rule_name, rule) in url_rules() {
            rules = rules.rule(&url, rule_name, rule);
        }
        if self.with_label {
            let text = format!("{name}.label");
            rules = rules
                .nullable(&text)
                .rule(&text, "string", Rule::string())
                .rule(&text, "max_length", Rule::max_length(255))
                .label(&text, fill(&texts.link_label_attribute, &[("label", label)]));
        }
        if self.with_target {
            let target = format!("{name}.target");
            rules = rules
                .nullable(&target)
                .rule(&target, "one_of", Rule::one_of(TARGETS))
                .label(&target, fill(&texts.link_target_attribute, &[("label", label)]));
        }
        rules
    }

    fn empty_value(&self) -> Value {
        if self.structured {
            self.structure(String::new(), String::new(), String::new())
        } else {
            json!("")
        }
    }

    fn format_value(&self, value: Value) -> Value {
        let part = |key: &str| match &value {
            Value::Object(map) => map.get(key).map_or_default(data::text),
            _ => String::new(),
        };
        let is_map = value.is_object() || value.is_array();
        match (is_map, self.structured) {
            (true, false) => Value::String(part("url")),
            (false, false) => Value::String(data::text(&value)),
            (true, true) => self.structure(part("url"), part("label"), part("target")),
            (false, true) => self.structure(data::text(&value), String::new(), String::new()),
        }
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("structured".to_owned(), self.structured.into()),
            ("withLabel".to_owned(), self.with_label.into()),
            ("withTarget".to_owned(), self.with_target.into()),
            ("requireScheme".to_owned(), self.require_scheme.into()),
            ("allowedSchemes".to_owned(), self.allowed_schemes.clone().into()),
            ("labelPlaceholder".to_owned(), self.label_placeholder.clone().into()),
        ])
    }
}
