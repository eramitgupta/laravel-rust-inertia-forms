//! The field builders.
//!
//! Every field starts with `make`, takes the settings all fields share from
//! [`FieldExt`], and adds its own:
//!
//! ```
//! use erag_inertia_forms::fields::TextInput;
//! use erag_inertia_forms::prelude::*;
//!
//! let email = TextInput::make("email").email().required().max_length(80).placeholder("you@example.com");
//! ```

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use laravel::str::Str;
use laravel::validation::Rule;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::form::FormContext;
use crate::options::SelectOption;
use crate::validation::{FieldRules, Scope};
use crate::visibility::{Condition, When};

mod blocks;
mod buttons;
mod choice;
mod display;
mod fieldset;
mod lists;
mod pickers;
mod text;
mod uploads;

pub use blocks::{Block, Blocks, Repeater};
pub use buttons::{IconPosition, Size, Submit, Variant};
pub use choice::{Checkbox, CheckboxGroup, Combobox, LoadedOptions, Radio, Select, Toggle};
pub use display::{Callout, Heading, Html, Separator, Spacing, Text, Tone};
pub use fieldset::Fieldset;
pub use lists::{KeyValue, TagsInput};
pub use pickers::{ColorPicker, DatePicker, Slider, TimePicker};
pub use text::{Hidden, Link, OtpInput, Slug, Step, TextInput, Textarea};
pub use uploads::{Composer, FileUpload};

/// A boxed future, as the async hooks of [`Field`] return.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A form field: what the browser packages render, and the value it holds.
///
/// The fields of this crate implement it. Implement it for your own field to render your own
/// component, registered in the browser package under the name [`component`](Self::component)
/// returns:
///
/// ```
/// use erag_inertia_forms::fields::Base;
/// use erag_inertia_forms::prelude::*;
/// use serde_json::{Map, Value, json};
///
/// #[derive(Debug)]
/// struct Rating {
///     base: Base,
///     stars: u8,
/// }
///
/// impl Rating {
///     fn make(name: &str) -> Self {
///         Self { base: Base::new(name), stars: 5 }
///     }
/// }
///
/// impl Field for Rating {
///     fn base(&self) -> &Base {
///         &self.base
///     }
///
///     fn base_mut(&mut self) -> &mut Base {
///         &mut self.base
///     }
///
///     fn component(&self) -> &'static str {
///         "Rating"
///     }
///
///     fn props(&self) -> Map<String, Value> {
///         Map::from_iter([("stars".to_owned(), json!(self.stars))])
///     }
///
///     fn empty_value(&self) -> Value {
///         Value::Null
///     }
/// }
///
/// let schema = Rating::make("score").required().schema();
/// assert_eq!(schema["component"], "Rating");
/// assert_eq!(schema["stars"], 5);
/// ```
pub trait Field: fmt::Debug + Send + Sync + 'static {
    /// The settings every field has.
    fn base(&self) -> &Base;

    /// The settings every field has, to change them.
    fn base_mut(&mut self) -> &mut Base;

    /// The name of the browser component that renders the field, such as `TextInput`.
    fn component(&self) -> &str;

    /// The field's own props, added after the props every field has.
    fn props(&self) -> Map<String, Value> {
        Map::new()
    }

    /// The value the field starts with when it has no default and no bound value. An empty
    /// string unless the field says otherwise.
    fn empty_value(&self) -> Value {
        Value::String(String::new())
    }

    /// A bound or default value, as the browser control expects it. `null` becomes the
    /// [empty value](Self::empty_value).
    fn format_value(&self, value: Value) -> Value {
        if value.is_null() { self.empty_value() } else { value }
    }

    /// Whether the field holds a value. Headings, text and buttons don't.
    fn has_value(&self) -> bool {
        true
    }

    /// Whether the field sends files, so the form is sent as `multipart/form-data`.
    fn has_files(&self) -> bool {
        false
    }

    /// The label of a field that has none. The name made readable, so `first_name` becomes
    /// `First name`.
    fn default_label(&self) -> String {
        label_from_name(self.base().name())
    }

    /// Called with the field's current value right before the form is sent to the browser, for
    /// fields that load more data then, such as the selected options of a remote select.
    fn prepare<'a>(&'a mut self, value: &'a Value, form: &'a FormContext) -> BoxFuture<'a, laravel::Result<()>> {
        let _ = (value, form);
        Box::pin(async { Ok(()) })
    }

    /// Whether the field is a submit button.
    fn is_submit(&self) -> bool {
        false
    }

    /// The `(key, value)` a submit button sends with the form, if it has one.
    fn intent(&self) -> Option<(String, String)> {
        None
    }

    /// The field's validation at `scope`: the rules for its value, and the labels its messages
    /// show. By default the value is required or may be null, then the
    /// [rules given](FieldExt::rule) apply. Override it to add rules for your own field:
    ///
    /// ```
    /// use erag_inertia_forms::fields::Base;
    /// use erag_inertia_forms::prelude::*;
    /// use erag_inertia_forms::validation::{FieldRules, Scope};
    /// use laravel::validation::Rule;
    ///
    /// #[derive(Debug)]
    /// struct Rating {
    ///     base: Base,
    /// }
    ///
    /// impl Field for Rating {
    ///     fn base(&self) -> &Base {
    ///         &self.base
    ///     }
    ///
    ///     fn base_mut(&mut self) -> &mut Base {
    ///         &mut self.base
    ///     }
    ///
    ///     fn component(&self) -> &'static str {
    ///         "Rating"
    ///     }
    ///
    ///     fn validation(&self, scope: &Scope<'_>) -> FieldRules {
    ///         scope.rules(&self.base, [("min_value", Rule::min_value(1)), ("max_value", Rule::max_value(5))])
    ///     }
    /// }
    /// ```
    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        scope.rules(self.base(), [])
    }

    /// The validated value as the handler receives it, such as a key-value field's rows as a
    /// map. Unchanged unless the field says otherwise.
    fn dehydrate(&self, value: Value) -> Value {
        value
    }

    /// The options a remote select finds for `search`, for the remote search endpoint. `None`
    /// for fields that don't search the server.
    fn search(&self, search: String) -> Option<BoxFuture<'_, laravel::Result<Vec<SelectOption>>>> {
        let _ = search;
        None
    }

    /// The label: the one given, or the [default label](Self::default_label).
    fn label_text(&self) -> String {
        self.base().label.clone().unwrap_or_else(|| self.default_label())
    }

    /// The value the field starts with: its formatted default, or its empty value.
    fn initial_value(&self) -> Value {
        match &self.base().default {
            Some(default) => self.format_value(default.clone()),
            None => self.empty_value(),
        }
    }

    /// The props the browser component receives.
    fn schema(&self) -> Map<String, Value> {
        let base = self.base();
        let mut schema = Map::new();
        schema.insert("component".into(), self.component().into());
        schema.insert("name".into(), base.name.clone().into());
        schema.insert("label".into(), self.label_text().into());
        schema.insert("help".into(), base.help.clone().into());
        schema.insert("placeholder".into(), base.placeholder.clone().into());
        schema.insert("required".into(), base.required.into());
        schema.insert("disabled".into(), base.disabled.into());
        schema.insert("readonly".into(), base.readonly.into());
        schema.insert("autofocus".into(), base.autofocus.into());
        schema.insert("columnSpan".into(), base.column_span.into());
        schema.insert("class".into(), base.class.clone().into());
        schema.insert("visibility".into(), base.visibility_json());
        schema.insert("clearWhenHidden".into(), base.clear_when_hidden.into());
        schema.insert("clearable".into(), base.clearable.into());
        schema.insert("emptyValue".into(), self.empty_value());
        schema.extend(self.props());
        schema
    }
}

/// The settings every field has: its name, label, help text, default, visibility rules and
/// more. Set them with [`FieldExt`].
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate setting the browser packages read"
)]
#[derive(Clone, Debug)]
pub struct Base {
    name: String,
    pub(crate) label: Option<String>,
    help: Option<String>,
    placeholder: Option<String>,
    pub(crate) default: Option<Value>,
    pub(crate) required: bool,
    disabled: bool,
    readonly: bool,
    autofocus: bool,
    column_span: Option<u32>,
    class: Option<String>,
    clear_when_hidden: bool,
    clearable: bool,
    pub(crate) rules: Vec<Rule>,
    visibility: Vec<Condition>,
    authorized: bool,
}

impl Base {
    /// The settings of a field named `name`, all off.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            label: None,
            help: None,
            placeholder: None,
            default: None,
            required: false,
            disabled: false,
            readonly: false,
            autofocus: false,
            column_span: None,
            class: None,
            clear_when_hidden: false,
            clearable: false,
            rules: Vec::new(),
            visibility: Vec::new(),
            authorized: true,
        }
    }

    /// The field's name, which is its key in the form values. Dots nest it, as in
    /// `address.city`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether the field is required.
    #[must_use]
    pub const fn is_required(&self) -> bool {
        self.required
    }

    /// The default value, if one was given.
    #[must_use]
    pub const fn default_value(&self) -> Option<&Value> {
        self.default.as_ref()
    }

    /// The rules added with [`FieldExt::rule`] and [`FieldExt::rules`].
    #[must_use]
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// The visibility rules.
    #[must_use]
    pub fn visibility(&self) -> &[Condition] {
        &self.visibility
    }

    /// Whether every visibility rule passes with the given form values.
    #[must_use]
    pub fn is_visible_for(&self, data: &Value) -> bool {
        self.visibility.iter().all(|condition| condition.passes(data))
    }

    /// Whether every authorization check passed.
    #[must_use]
    pub const fn is_authorized(&self) -> bool {
        self.authorized
    }

    pub(crate) fn set_column_span(&mut self, columns: Option<u32>) {
        self.column_span = columns;
    }

    pub(crate) fn visibility_json(&self) -> Value {
        if self.visibility.is_empty() {
            Value::Null
        } else {
            serde_json::to_value(&self.visibility).unwrap_or_default()
        }
    }
}

/// The settings every field has, as chainable methods. In the [prelude](crate::prelude).
pub trait FieldExt: Field + Sized {
    /// The label. Without one, the name made readable is used, so `first_name` shows
    /// `First name`.
    #[must_use]
    fn label(mut self, label: impl Into<String>) -> Self {
        self.base_mut().label = Some(label.into());
        self
    }

    /// Help text shown under the field.
    #[must_use]
    fn help(mut self, help: impl Into<String>) -> Self {
        self.base_mut().help = Some(help.into());
        self
    }

    /// Placeholder text shown while the field is empty.
    #[must_use]
    fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.base_mut().placeholder = Some(placeholder.into());
        self
    }

    /// The value the field starts with when no value is bound. Anything that serializes to
    /// JSON, such as a string, a number, a list or an enum.
    #[must_use]
    fn default(mut self, value: impl Serialize) -> Self {
        self.base_mut().default = Some(serde_json::to_value(value).unwrap_or_default());
        self
    }

    /// Makes the field required.
    #[must_use]
    fn required(mut self) -> Self {
        self.base_mut().required = true;
        self
    }

    /// Shows the field without letting anyone change it. The browser doesn't send it.
    #[must_use]
    fn disabled(mut self) -> Self {
        self.base_mut().disabled = true;
        self
    }

    /// Shows the field read-only. The browser still sends it.
    #[must_use]
    fn readonly(mut self) -> Self {
        self.base_mut().readonly = true;
        self
    }

    /// Focuses the field when the form loads.
    #[must_use]
    fn autofocus(mut self) -> Self {
        self.base_mut().autofocus = true;
        self
    }

    /// How many of the fieldset's grid columns the field spans.
    #[must_use]
    fn column_span(mut self, columns: u32) -> Self {
        self.base_mut().column_span = Some(columns);
        self
    }

    /// Extra CSS classes for the field's wrapper.
    #[must_use]
    fn class(mut self, class: impl Into<String>) -> Self {
        self.base_mut().class = Some(class.into());
        self
    }

    /// Empties the value when the field is hidden by a visibility rule.
    #[must_use]
    fn clear_when_hidden(mut self) -> Self {
        self.base_mut().clear_when_hidden = true;
        self
    }

    /// Shows a clear (×) button that empties the value.
    #[must_use]
    fn clearable(mut self) -> Self {
        self.base_mut().clearable = true;
        self
    }

    /// Adds a validation rule on top of the rules the field makes itself.
    #[must_use]
    fn rule(mut self, rule: Rule) -> Self {
        self.base_mut().rules.push(rule);
        self
    }

    /// Adds validation rules on top of the rules the field makes itself.
    #[must_use]
    fn rules(mut self, rules: impl IntoIterator<Item = Rule>) -> Self {
        self.base_mut().rules.extend(rules);
        self
    }

    /// Shows the field only when another field matches: see [`When`] for what `when` accepts.
    /// Several rules must all pass.
    #[must_use]
    fn visible_when(mut self, field: impl Into<String>, when: impl When) -> Self {
        self.base_mut().visibility.push(Condition::new(field, when, false));
        self
    }

    /// Hides the field when another field matches: see [`When`] for what `when` accepts.
    #[must_use]
    fn hidden_when(mut self, field: impl Into<String>, when: impl When) -> Self {
        self.base_mut().visibility.push(Condition::new(field, when, true));
        self
    }

    /// Keeps the field only when `allowed` is true. A field that isn't authorized is left out of
    /// the form, its values and its validation.
    #[must_use]
    fn authorize(mut self, allowed: bool) -> Self {
        let base = self.base_mut();
        base.authorized = base.authorized && allowed;
        self
    }

    /// The same as [`authorize`](Self::authorize).
    #[must_use]
    fn authorized_when(self, allowed: bool) -> Self {
        self.authorize(allowed)
    }

    /// Keeps the field only when `denied` is false.
    #[must_use]
    fn authorized_unless(self, denied: bool) -> Self {
        self.authorize(!denied)
    }

    /// Applies `change` only when `condition` is true.
    ///
    /// ```
    /// use erag_inertia_forms::fields::TextInput;
    /// use erag_inertia_forms::prelude::*;
    ///
    /// let is_admin = false;
    /// let name = TextInput::make("name").when(!is_admin, FieldExt::required);
    /// assert!(name.base().is_required());
    /// ```
    #[must_use]
    fn when(self, condition: bool, change: impl FnOnce(Self) -> Self) -> Self {
        if condition { change(self) } else { self }
    }
}

impl<T: Field> FieldExt for T {}

/// The label of a field that has none: the last part of its name made readable, so
/// `billing.first_name` becomes `First name`.
pub(crate) fn label_from_name(name: &str) -> String {
    let segment = name.rsplit('.').next().unwrap_or(name);
    segment.headline().to_lowercase().upper_first()
}

/// A count setting, such as a maximum length, as the rules take it.
pub(crate) fn count(count: u32) -> usize {
    usize::try_from(count).unwrap_or(usize::MAX)
}

/// A number for a field setting, such as a minimum or a step: a whole number or a decimal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    /// A whole number.
    Int(i64),
    /// A decimal.
    Float(f64),
}

impl Num {
    pub(crate) fn rule_number(self) -> laravel::validation::Number {
        match self {
            Self::Int(number) => number.into(),
            Self::Float(number) => number.into(),
        }
    }

    pub(crate) fn json(self) -> Value {
        match self {
            Self::Int(number) => Value::from(number),
            Self::Float(number) => Value::from(number),
        }
    }
}

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(number) => write!(f, "{number}"),
            Self::Float(number) => write!(f, "{number}"),
        }
    }
}

macro_rules! num_from {
    ($variant:ident: $($type:ty),*) => {$(
        impl From<$type> for Num {
            fn from(number: $type) -> Self {
                Self::$variant(number.into())
            }
        }
    )*};
}

num_from!(Int: i8, i16, i32, i64, u8, u16, u32);
num_from!(Float: f32, f64);

/// A form's top-level entry: a field, or a [`Fieldset`] of fields.
///
/// Build the list with [`fields!`](crate::fields!), which converts each entry.
#[derive(Debug)]
pub enum Item {
    /// A field.
    Field(Box<dyn Field>),
    /// A group of fields.
    Fieldset(Fieldset),
}

impl<F: Field> From<F> for Item {
    fn from(field: F) -> Self {
        Self::Field(Box::new(field))
    }
}

impl From<Box<dyn Field>> for Item {
    fn from(field: Box<dyn Field>) -> Self {
        Self::Field(field)
    }
}

impl From<Fieldset> for Item {
    fn from(fieldset: Fieldset) -> Self {
        Self::Fieldset(fieldset)
    }
}

impl<F: Field> From<F> for Box<dyn Field> {
    fn from(field: F) -> Self {
        Box::new(field)
    }
}

/// A list of fields of different types, for a form's `fields`, a [`Fieldset`], a [`Block`] or a
/// [`Repeater`].
///
/// ```
/// use erag_inertia_forms::fields;
/// use erag_inertia_forms::fields::{Fieldset, Select, TextInput};
/// use erag_inertia_forms::prelude::*;
///
/// let items: Vec<Item> = fields![
///     TextInput::make("name").required(),
///     Fieldset::make("Preferences").fields(fields![
///         Select::make("plan").options(["free", "team"]),
///     ]),
/// ];
/// ```
#[macro_export]
macro_rules! fields {
    ($($field:expr),* $(,)?) => {
        ::std::vec![$(::core::convert::Into::into($field)),*]
    };
}

#[cfg(test)]
mod tests {
    use super::label_from_name as from_name;

    #[test]
    fn names_become_sentence_case_labels() {
        assert_eq!(from_name("billing.first_name"), "First name");
        assert_eq!(from_name("contact_method"), "Contact method");
        assert_eq!(from_name("email"), "Email");
        assert_eq!(from_name("startsAt"), "Starts at");
    }
}
