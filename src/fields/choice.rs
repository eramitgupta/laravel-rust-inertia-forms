//! Fields where the user chooses: dropdowns, radios, checkboxes and toggles.

use std::fmt;
use std::future::Future;
use std::sync::Arc;

use serde::Serialize;
use serde_json::{Map, Value, json};

use laravel::validation::Rule;

use super::{Base, BoxFuture, Field};
use crate::data;
use crate::form::FormContext;
use crate::options::{IntoOptions, SelectOption};
use crate::rules::{self, Boolean, RemoteOption};
use crate::validation::{FieldRules, Scope};

type Loader<T> = Arc<dyn Fn(T) -> BoxFuture<'static, laravel::Result<Vec<SelectOption>>> + Send + Sync>;

/// What a [`search_using`](Combobox::search_using) or
/// [`selected_options_using`](Combobox::selected_options_using) callback returns: options in any
/// form [`IntoOptions`] accepts, or a `Result` of them.
pub trait LoadedOptions {
    /// The options, or the error that stopped loading them.
    ///
    /// # Errors
    ///
    /// Returns the callback's error.
    fn into_loaded(self) -> laravel::Result<Vec<SelectOption>>;
}

impl<T: IntoOptions> LoadedOptions for T {
    fn into_loaded(self) -> laravel::Result<Vec<SelectOption>> {
        Ok(self.into_options())
    }
}

impl<T: IntoOptions, E: Into<laravel::Error>> LoadedOptions for Result<T, E> {
    fn into_loaded(self) -> laravel::Result<Vec<SelectOption>> {
        self.map(IntoOptions::into_options).map_err(Into::into)
    }
}

/// A dropdown of options: one value or [several](Self::multiple), with a search box that
/// filters the options ([`searchable`](Self::searchable)) or loads them from the server as the
/// user types ([`search_using`](Self::search_using)).
///
/// [`Select`] is the same field.
///
/// ```
/// use erag_inertia_forms::fields::Select;
/// use erag_inertia_forms::prelude::*;
///
/// Select::make("plan").options([("free", "Free"), ("team", "Team")]).default("free");
/// Select::make("tags").multiple().searchable().options(["news", "offers", "updates"]);
/// ```
#[derive(Clone)]
pub struct Combobox {
    base: Base,
    options: Vec<SelectOption>,
    multiple: bool,
    searchable: bool,
    search_using: Option<Loader<String>>,
    selected_using: Option<Loader<Vec<Value>>>,
    search: Option<Value>,
    selected: Option<Vec<SelectOption>>,
}

/// The same field as [`Combobox`], under the name most forms use.
pub type Select = Combobox;

impl Combobox {
    /// A dropdown named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            options: Vec::new(),
            multiple: false,
            searchable: false,
            search_using: None,
            selected_using: None,
            search: None,
            selected: None,
        }
    }

    /// The options: see [`IntoOptions`] for what this accepts.
    #[must_use]
    pub fn options(mut self, options: impl IntoOptions) -> Self {
        self.options = options.into_options();
        self
    }

    /// Lets the user choose several options. The value is a list.
    #[must_use]
    pub const fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// Adds a search box that filters the options as the user types.
    #[must_use]
    pub const fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    /// Loads the options from the server as the user types, such as from the database. The
    /// callback receives the search text and returns options in any form [`IntoOptions`]
    /// accepts, or a `Result` of them. It also makes the select searchable.
    ///
    /// The search endpoint builds the form again from its token, so give the form a
    /// [`KEY`](crate::Form::KEY) and register it with
    /// [`InertiaFormsServiceProvider::form`](crate::InertiaFormsServiceProvider::form).
    ///
    /// ```
    /// use erag_inertia_forms::SelectOption;
    /// use erag_inertia_forms::fields::Select;
    ///
    /// Select::make("country").search_using(|search: String| async move {
    ///     ["India", "Ireland", "Italy"]
    ///         .into_iter()
    ///         .filter(|name| name.to_lowercase().contains(&search.to_lowercase()))
    ///         .map(|name| SelectOption::new(name, name))
    ///         .collect::<Vec<_>>()
    /// });
    /// ```
    #[must_use]
    pub fn search_using<F, Fut>(mut self, search: F) -> Self
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output: LoadedOptions> + Send + 'static,
    {
        let search = Arc::new(search);
        self.search_using = Some(Arc::new(move |text: String| {
            let future = search(text);
            Box::pin(async move { future.await.into_loaded() })
        }));
        self.searchable = true;
        self
    }

    /// Returns the options of the given values, so a selected value shows its label and a
    /// submitted value is checked against real records. Use it with
    /// [`search_using`](Self::search_using).
    #[must_use]
    pub fn selected_options_using<F, Fut>(mut self, selected: F) -> Self
    where
        F: Fn(Vec<Value>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output: LoadedOptions> + Send + 'static,
    {
        let selected = Arc::new(selected);
        self.selected_using = Some(Arc::new(move |values: Vec<Value>| {
            let future = selected(values);
            Box::pin(async move { future.await.into_loaded() })
        }));
        self
    }

    /// Whether the options load from the server.
    #[must_use]
    pub const fn is_remote(&self) -> bool {
        self.search_using.is_some()
    }

    /// The options.
    #[must_use]
    pub fn option_list(&self) -> &[SelectOption] {
        &self.options
    }

    /// The options that match a search, from [`search_using`](Self::search_using).
    ///
    /// # Errors
    ///
    /// Returns the callback's error.
    pub async fn search_results(&self, search: String) -> laravel::Result<Vec<SelectOption>> {
        match &self.search_using {
            Some(search_using) => search_using(search).await,
            None => Ok(Vec::new()),
        }
    }

    /// The options of the given values: from
    /// [`selected_options_using`](Self::selected_options_using), or else the matching options.
    /// Empty values are skipped.
    ///
    /// # Errors
    ///
    /// Returns the callback's error.
    pub async fn selected_options(&self, values: Vec<Value>) -> laravel::Result<Vec<SelectOption>> {
        let values: Vec<Value> = values
            .into_iter()
            .filter(|value| !matches!(value, Value::Null) && *value != "")
            .collect();
        if values.is_empty() {
            return Ok(Vec::new());
        }
        if let Some(selected_using) = &self.selected_using {
            return selected_using(values).await;
        }
        let wanted: Vec<String> = values.iter().map(data::text).collect();
        Ok(self
            .options
            .iter()
            .filter(|option| wanted.contains(&data::text(&option.value)))
            .cloned()
            .collect())
    }
}

impl Combobox {
    /// The rule a chosen value must pass: one of the enabled options, or one of the records the
    /// selected options callback finds. A remote select without that callback has none.
    fn value_rule(&self, scope: &Scope<'_>) -> Option<(&'static str, Rule)> {
        if !self.is_remote() {
            return Some(("one_of", one_of_options(&self.options)));
        }
        let selected = self.selected_using.clone()?;
        let message = scope.translations().combobox_invalid.clone();
        Some(("one_of", Rule::custom(RemoteOption::new(selected, message))))
    }
}

/// The `one_of` rule of the enabled options.
fn one_of_options(options: &[SelectOption]) -> Rule {
    Rule::one_of(
        options
            .iter()
            .filter(|option| !option.disabled)
            .map(|option| data::text(&option.value)),
    )
}

impl fmt::Debug for Combobox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Combobox")
            .field("base", &self.base)
            .field("options", &self.options)
            .field("multiple", &self.multiple)
            .field("searchable", &self.searchable)
            .field("remote", &self.search_using.is_some())
            .finish_non_exhaustive()
    }
}

impl Field for Combobox {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Combobox"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let value_rule = self.value_rule(scope);
        if !self.multiple {
            return scope.rules(&self.base, value_rule);
        }
        let name = scope.name();
        let rules = scope.rules(&self.base, [rules::array()]).listed(name);
        match value_rule {
            Some((rule_name, rule)) => rules.rule(format!("{name}.*"), rule_name, rule),
            None => rules,
        }
    }

    fn search(&self, search: String) -> Option<BoxFuture<'_, laravel::Result<Vec<SelectOption>>>> {
        self.is_remote()
            .then(|| Box::pin(self.search_results(search)) as BoxFuture<'_, _>)
    }

    fn empty_value(&self) -> Value {
        if self.multiple {
            Value::Array(Vec::new())
        } else {
            Value::Null
        }
    }

    fn format_value(&self, value: Value) -> Value {
        if self.multiple {
            Value::Array(data::list(value))
        } else if value.is_null() {
            self.empty_value()
        } else {
            value
        }
    }

    fn prepare<'a>(&'a mut self, value: &'a Value, form: &'a FormContext) -> BoxFuture<'a, laravel::Result<()>> {
        Box::pin(async move {
            if self.is_remote() {
                self.search = Some(json!({
                    "url": form.search_url()?,
                    "token": form.token()?,
                    "field": self.base.name(),
                }));
                let values = if self.multiple {
                    data::list(value.clone())
                } else {
                    vec![value.clone()]
                };
                self.selected = Some(self.selected_options(values).await?);
            }
            Ok(())
        })
    }

    fn props(&self) -> Map<String, Value> {
        let options = if self.is_remote() {
            self.selected.as_deref().unwrap_or_default()
        } else {
            &self.options
        };
        Map::from_iter([
            ("options".to_owned(), serde_json::to_value(options).unwrap_or_default()),
            ("multiple".to_owned(), self.multiple.into()),
            ("searchable".to_owned(), self.searchable.into()),
            ("search".to_owned(), self.search.clone().unwrap_or_default()),
        ])
    }
}

/// A group of radio buttons, one per option.
///
/// ```
/// use erag_inertia_forms::fields::Radio;
/// use erag_inertia_forms::prelude::*;
///
/// Radio::make("status").options([("draft", "Draft"), ("live", "Live")]).inline().default("draft");
/// ```
#[derive(Clone, Debug)]
pub struct Radio {
    base: Base,
    options: Vec<SelectOption>,
    inline: bool,
    columns: Option<u32>,
    buttons: bool,
}

impl Radio {
    /// A radio group named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            options: Vec::new(),
            inline: false,
            columns: None,
            buttons: false,
        }
    }

    /// The options: see [`IntoOptions`] for what this accepts.
    #[must_use]
    pub fn options(mut self, options: impl IntoOptions) -> Self {
        self.options = options.into_options();
        self
    }

    /// Lays the options out in a row.
    #[must_use]
    pub const fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    /// Shows the options as a row of toggle buttons instead of radio buttons.
    #[must_use]
    pub const fn buttons(mut self) -> Self {
        self.buttons = true;
        self
    }

    /// Lays the options out in a grid of this many columns.
    #[must_use]
    pub const fn columns(mut self, columns: u32) -> Self {
        self.columns = Some(columns);
        self
    }

    /// The options.
    #[must_use]
    pub fn option_list(&self) -> &[SelectOption] {
        &self.options
    }
}

impl Field for Radio {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Radio"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        scope.rules(&self.base, [("one_of", one_of_options(&self.options))])
    }

    fn empty_value(&self) -> Value {
        Value::Null
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            (
                "options".to_owned(),
                serde_json::to_value(&self.options).unwrap_or_default(),
            ),
            ("inline".to_owned(), self.inline.into()),
            ("columns".to_owned(), self.columns.into()),
            ("buttons".to_owned(), self.buttons.into()),
        ])
    }
}

/// The values a checkbox or toggle stores when it's on and off: `true` and `false` unless set.
#[derive(Clone, Debug)]
struct Switch {
    on: Value,
    off: Value,
}

impl Default for Switch {
    fn default() -> Self {
        Self {
            on: Value::Bool(true),
            off: Value::Bool(false),
        }
    }
}

impl Switch {
    /// The rules of the value: when `required`, it must be the on value; otherwise one of the
    /// two values.
    fn rules(&self, required: bool) -> (&'static str, Rule) {
        let booleans = self.on == Value::Bool(true) && self.off == Value::Bool(false);
        match (required, booleans) {
            (true, true) => ("accepted", Rule::accepted()),
            (true, false) => ("one_of", Rule::one_of([data::text(&self.on)])),
            (false, true) => ("boolean", Rule::custom(Boolean)),
            (false, false) => (
                "one_of",
                Rule::one_of(
                    [&self.on, &self.off]
                        .into_iter()
                        .filter(|value| !value.is_null())
                        .map(data::text),
                ),
            ),
        }
    }

    /// A bound value as one of the two values: itself when it already is one, otherwise the on
    /// value when it counts as on.
    fn format(&self, value: Value) -> Value {
        if value == self.on || value == self.off {
            value
        } else if data::truthy(&value) {
            self.on.clone()
        } else {
            self.off.clone()
        }
    }

    fn props(&self) -> [(String, Value); 2] {
        [
            ("trueValue".to_owned(), self.on.clone()),
            ("falseValue".to_owned(), self.off.clone()),
        ]
    }
}

/// A single checkbox, such as "I agree to the terms". A required checkbox must be ticked.
///
/// ```
/// use erag_inertia_forms::fields::Checkbox;
/// use erag_inertia_forms::prelude::*;
///
/// Checkbox::make("terms").label("I agree to the terms").required();
/// Checkbox::make("newsletter").true_value("yes").false_value("no");
/// ```
#[derive(Clone, Debug)]
pub struct Checkbox {
    base: Base,
    switch: Switch,
}

impl Checkbox {
    /// A checkbox named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            switch: Switch::default(),
        }
    }

    /// The value stored when the checkbox is ticked. `true` unless set.
    #[must_use]
    pub fn true_value(mut self, value: impl Serialize) -> Self {
        self.switch.on = serde_json::to_value(value).unwrap_or_default();
        self
    }

    /// The value stored when the checkbox isn't ticked. `false` unless set.
    #[must_use]
    pub fn false_value(mut self, value: impl Serialize) -> Self {
        self.switch.off = serde_json::to_value(value).unwrap_or_default();
        self
    }
}

impl Field for Checkbox {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Checkbox"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        scope.rules(&self.base, [self.switch.rules(self.base.is_required())])
    }

    fn empty_value(&self) -> Value {
        self.switch.off.clone()
    }

    fn format_value(&self, value: Value) -> Value {
        self.switch.format(value)
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter(self.switch.props())
    }
}

/// An on/off switch. A required toggle must be on.
///
/// ```
/// use erag_inertia_forms::fields::Toggle;
///
/// Toggle::make("status").true_value("on").false_value("off").on_label("Active").off_label("Paused");
/// ```
#[derive(Clone, Debug)]
pub struct Toggle {
    base: Base,
    switch: Switch,
    on_label: Option<String>,
    off_label: Option<String>,
}

impl Toggle {
    /// A toggle named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            switch: Switch::default(),
            on_label: None,
            off_label: None,
        }
    }

    /// The value stored when the toggle is on. `true` unless set.
    #[must_use]
    pub fn true_value(mut self, value: impl Serialize) -> Self {
        self.switch.on = serde_json::to_value(value).unwrap_or_default();
        self
    }

    /// The value stored when the toggle is off. `false` unless set.
    #[must_use]
    pub fn false_value(mut self, value: impl Serialize) -> Self {
        self.switch.off = serde_json::to_value(value).unwrap_or_default();
        self
    }

    /// Text shown next to the switch while it's on.
    #[must_use]
    pub fn on_label(mut self, label: impl Into<String>) -> Self {
        self.on_label = Some(label.into());
        self
    }

    /// Text shown next to the switch while it's off.
    #[must_use]
    pub fn off_label(mut self, label: impl Into<String>) -> Self {
        self.off_label = Some(label.into());
        self
    }
}

impl Field for Toggle {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Toggle"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        scope.rules(&self.base, [self.switch.rules(self.base.is_required())])
    }

    fn empty_value(&self) -> Value {
        self.switch.off.clone()
    }

    fn format_value(&self, value: Value) -> Value {
        self.switch.format(value)
    }

    fn props(&self) -> Map<String, Value> {
        let mut props = Map::from_iter(self.switch.props());
        props.insert("onLabel".to_owned(), self.on_label.clone().into());
        props.insert("offLabel".to_owned(), self.off_label.clone().into());
        props
    }
}

/// A group of checkboxes, one per option. The value is the list of ticked option values.
///
/// ```
/// use erag_inertia_forms::fields::CheckboxGroup;
///
/// CheckboxGroup::make("tags").options([("news", "News"), ("offers", "Offers")]).columns(2);
/// ```
#[derive(Clone, Debug)]
pub struct CheckboxGroup {
    base: Base,
    options: Vec<SelectOption>,
    inline: bool,
    columns: Option<u32>,
    buttons: bool,
}

impl CheckboxGroup {
    /// A checkbox group named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            options: Vec::new(),
            inline: false,
            columns: None,
            buttons: false,
        }
    }

    /// The options: see [`IntoOptions`] for what this accepts.
    #[must_use]
    pub fn options(mut self, options: impl IntoOptions) -> Self {
        self.options = options.into_options();
        self
    }

    /// Lays the options out in a row.
    #[must_use]
    pub const fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    /// Shows the options as a row of toggle buttons instead of checkboxes.
    #[must_use]
    pub const fn buttons(mut self) -> Self {
        self.buttons = true;
        self
    }

    /// Lays the options out in a grid of this many columns.
    #[must_use]
    pub const fn columns(mut self, columns: u32) -> Self {
        self.columns = Some(columns);
        self
    }

    /// The options.
    #[must_use]
    pub fn option_list(&self) -> &[SelectOption] {
        &self.options
    }
}

impl Field for CheckboxGroup {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "CheckboxGroup"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let name = scope.name();
        scope.rules(&self.base, [rules::array()]).listed(name).rule(
            format!("{name}.*"),
            "one_of",
            one_of_options(&self.options),
        )
    }

    fn empty_value(&self) -> Value {
        Value::Array(Vec::new())
    }

    fn format_value(&self, value: Value) -> Value {
        Value::Array(data::list(value))
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            (
                "options".to_owned(),
                serde_json::to_value(&self.options).unwrap_or_default(),
            ),
            ("inline".to_owned(), self.inline.into()),
            ("columns".to_owned(), self.columns.into()),
            ("buttons".to_owned(), self.buttons.into()),
        ])
    }
}
