//! Fieldsets: groups of fields under an optional legend, laid out in a grid.

use serde_json::{Map, Value};

use super::Field;
use crate::icons::Icon;
use crate::visibility::{Condition, When};

/// A group of fields under an optional legend, laid out in a grid. In a wizard, each fieldset is
/// a step.
///
/// ```
/// use erag_inertia_forms::fields;
/// use erag_inertia_forms::fields::{Fieldset, TextInput};
/// use erag_inertia_forms::prelude::*;
///
/// Fieldset::make("Shipping").icon("truck").columns(2).fields(fields![
///     TextInput::make("city").required(),
///     TextInput::make("zip"),
/// ]);
/// ```
#[derive(Debug)]
pub struct Fieldset {
    legend: Option<String>,
    description: Option<String>,
    columns: u32,
    id: Option<String>,
    class: Option<String>,
    icon: Option<String>,
    fields: Vec<Box<dyn Field>>,
    visibility: Vec<Condition>,
    unauthorized: bool,
}

impl Default for Fieldset {
    fn default() -> Self {
        Self::new()
    }
}

impl Fieldset {
    /// A fieldset without a legend.
    #[must_use]
    pub fn new() -> Self {
        Self {
            legend: None,
            description: None,
            columns: 1,
            id: None,
            class: None,
            icon: None,
            fields: Vec::new(),
            visibility: Vec::new(),
            unauthorized: false,
        }
    }

    /// A fieldset with the legend `legend`.
    pub fn make(legend: impl Into<String>) -> Self {
        Self::new().legend(legend)
    }

    /// The title shown above the fields, and the name of the wizard step.
    #[must_use]
    pub fn legend(mut self, legend: impl Into<String>) -> Self {
        self.legend = Some(legend.into());
        self
    }

    /// Text shown under the legend.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An icon name for the fieldset's wizard step, such as `user`.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The number of grid columns on wider screens. The fields stack on phones.
    #[must_use]
    pub fn columns(mut self, columns: u32) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// The `id` of the fieldset element.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Extra CSS classes for the fieldset element.
    #[must_use]
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }

    /// The fields. Build the list with [`fields!`](crate::fields!).
    #[must_use]
    pub fn fields(mut self, fields: Vec<Box<dyn Field>>) -> Self {
        self.fields = fields;
        self
    }

    /// Shows the fieldset only when another field matches: see [`When`] for what `when`
    /// accepts.
    #[must_use]
    pub fn visible_when(mut self, field: impl Into<String>, when: impl When) -> Self {
        self.visibility.push(Condition::new(field, when, false));
        self
    }

    /// Hides the fieldset when another field matches: see [`When`] for what `when` accepts.
    #[must_use]
    pub fn hidden_when(mut self, field: impl Into<String>, when: impl When) -> Self {
        self.visibility.push(Condition::new(field, when, true));
        self
    }

    /// Keeps the fieldset only when `allowed` is true.
    #[must_use]
    pub fn authorize(mut self, allowed: bool) -> Self {
        self.unauthorized = self.unauthorized || !allowed;
        self
    }

    /// Whether every authorization check passed.
    #[must_use]
    pub const fn is_authorized(&self) -> bool {
        !self.unauthorized
    }

    /// Whether every visibility rule passes with the given form values.
    #[must_use]
    pub fn is_visible_for(&self, data: &Value) -> bool {
        self.visibility.iter().all(|condition| condition.passes(data))
    }

    /// The authorized fields.
    pub fn field_list(&self) -> impl Iterator<Item = &dyn Field> {
        self.fields
            .iter()
            .map(AsRef::as_ref)
            .filter(|field| field.base().is_authorized())
    }

    pub(crate) fn field_list_mut(&mut self) -> impl Iterator<Item = &mut Box<dyn Field>> {
        self.fields.iter_mut().filter(|field| field.base().is_authorized())
    }

    /// The authorized fields, taken out of the fieldset.
    pub(crate) fn into_fields(self) -> impl Iterator<Item = Box<dyn Field>> {
        self.fields.into_iter().filter(|field| field.base().is_authorized())
    }

    /// The props the browser receives for the fieldset and its fields.
    #[must_use]
    pub fn schema(&self) -> Map<String, Value> {
        let visibility = if self.visibility.is_empty() {
            Value::Null
        } else {
            serde_json::to_value(&self.visibility).unwrap_or_default()
        };
        Map::from_iter([
            ("id".to_owned(), self.id.clone().into()),
            ("legend".to_owned(), self.legend.clone().into()),
            ("description".to_owned(), self.description.clone().into()),
            ("icon".to_owned(), self.icon.clone().into()),
            ("iconSvg".to_owned(), Icon::svg(self.icon.as_deref()).into()),
            ("columns".to_owned(), self.columns.into()),
            ("class".to_owned(), self.class.clone().into()),
            ("visibility".to_owned(), visibility),
            (
                "fields".to_owned(),
                Value::Array(self.field_list().map(|field| Value::Object(field.schema())).collect()),
            ),
        ])
    }
}
