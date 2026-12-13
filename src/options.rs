//! The options of selects, radios and checkbox groups.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::data;
use crate::fields::label_from_name;

/// One choice of a [`Select`](crate::fields::Select), [`Radio`](crate::fields::Radio) or
/// [`CheckboxGroup`](crate::fields::CheckboxGroup).
///
/// Lists of values, `(value, label)` pairs and [`Choice`] enums all become options, so you
/// rarely build one by hand. Do it for a description or a disabled option:
///
/// ```
/// use erag_inertia_forms::SelectOption;
///
/// let option = SelectOption::new(1, "Admin").description("Everything").disabled(true);
/// ```
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SelectOption {
    /// The value the form sends when the option is chosen.
    pub value: Value,
    /// The text shown for the option.
    pub label: String,
    /// Smaller text shown under the label.
    pub description: Option<String>,
    /// Whether the option is shown but can't be chosen. A disabled option is not a valid value.
    pub disabled: bool,
}

impl SelectOption {
    /// An option with a value and a label.
    pub fn new(value: impl Into<Value>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// Smaller text shown under the label.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Shows the option without letting anyone choose it.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The option for one entry of a list or map: a map row reads its `value` (or `id`) and its
    /// `label` (or `name`), falling back to `key`, and any other value labels itself, or is
    /// labelled by `key`'s entry in a map.
    fn from_entry(key: Value, entry: Value, keyed: bool) -> Self {
        match entry {
            Value::Object(row) => {
                let value = row
                    .get("value")
                    .filter(|value| !value.is_null())
                    .or_else(|| row.get("id").filter(|value| !value.is_null()))
                    .cloned()
                    .unwrap_or_else(|| key.clone());
                let label = ["label", "name", "value"]
                    .iter()
                    .find_map(|name| row.get(*name).filter(|value| !value.is_null()))
                    .map_or_else(|| data::text(&key), data::text);
                Self {
                    value,
                    label,
                    description: row.get("description").filter(|value| !value.is_null()).map(data::text),
                    disabled: row.get("disabled").is_some_and(data::truthy),
                }
            }
            entry if keyed => Self::new(key, data::text(&entry)),
            entry => {
                let label = data::text(&entry);
                Self::new(entry, label)
            }
        }
    }
}

macro_rules! value_options {
    ($($type:ty),*) => {$(
        impl From<$type> for SelectOption {
            fn from(value: $type) -> Self {
                let value = Value::from(value);
                let label = data::text(&value);
                Self::new(value, label)
            }
        }
    )*};
}

value_options!(&str, String, i32, i64, u32, u64, usize);

impl<V: Into<Value>, L: Into<String>> From<(V, L)> for SelectOption {
    fn from((value, label): (V, L)) -> Self {
        Self::new(value, label)
    }
}

/// What [`options`](crate::fields::Select::options) accepts: a list or array of values,
/// `(value, label)` pairs or [`SelectOption`]s, or a JSON value with a list of values or rows,
/// or a map of values to labels.
///
/// ```
/// use erag_inertia_forms::fields::Select;
/// use serde_json::json;
///
/// Select::make("size").options(["S", "M", "L"]);
/// Select::make("plan").options([("free", "Free"), ("team", "Team")]);
/// Select::make("role").options(json!([{"id": 1, "name": "Admin"}, {"id": 2, "name": "Editor"}]));
/// ```
pub trait IntoOptions {
    /// The options, in order.
    fn into_options(self) -> Vec<SelectOption>;
}

impl<T: Into<SelectOption>> IntoOptions for Vec<T> {
    fn into_options(self) -> Vec<SelectOption> {
        self.into_iter().map(Into::into).collect()
    }
}

impl<T: Into<SelectOption>, const N: usize> IntoOptions for [T; N] {
    fn into_options(self) -> Vec<SelectOption> {
        self.into_iter().map(Into::into).collect()
    }
}

impl IntoOptions for Value {
    fn into_options(self) -> Vec<SelectOption> {
        match self {
            Value::Array(list) => list
                .into_iter()
                .enumerate()
                .map(|(index, entry)| SelectOption::from_entry(Value::from(index), entry, false))
                .collect(),
            Value::Object(map) => map_options(map),
            Value::Null => Vec::new(),
            other => vec![SelectOption::from_entry(Value::from(0), other, false)],
        }
    }
}

impl IntoOptions for Map<String, Value> {
    fn into_options(self) -> Vec<SelectOption> {
        map_options(self)
    }
}

fn map_options(map: Map<String, Value>) -> Vec<SelectOption> {
    map.into_iter()
        .map(|(key, entry)| SelectOption::from_entry(map_key(key), entry, true))
        .collect()
}

/// A map key as a value: digits become a number, like the keys of a list.
fn map_key(key: String) -> Value {
    match key.parse::<i64>() {
        Ok(number) if number.to_string() == key => Value::from(number),
        _ => Value::String(key),
    }
}

/// An enum whose cases are the options of a field.
///
/// The value of a case is what it serializes to, so derive `Serialize` and rename the cases.
/// The label defaults to the value made readable; return your own from [`label`](Self::label).
///
/// ```
/// use erag_inertia_forms::prelude::*;
/// use erag_inertia_forms::fields::Select;
/// use serde::Serialize;
///
/// #[derive(Clone, Copy, Serialize)]
/// #[serde(rename_all = "snake_case")]
/// enum Plan {
///     Free,
///     Team,
/// }
///
/// impl Choice for Plan {
///     fn cases() -> Vec<Self> {
///         vec![Self::Free, Self::Team]
///     }
///
///     fn label(&self) -> String {
///         match self {
///             Self::Free => "Free plan".into(),
///             Self::Team => "Team plan".into(),
///         }
///     }
/// }
///
/// Select::make("plan").options(Plan::options()).default(Plan::Team);
/// ```
pub trait Choice: Serialize + Sized {
    /// Every case, in the order the options show.
    fn cases() -> Vec<Self>;

    /// The text shown for the case.
    fn label(&self) -> String {
        label_from_name(&data::text(&serde_json::to_value(self).unwrap_or_default()))
    }

    /// Smaller text shown under the label.
    fn description(&self) -> Option<String> {
        None
    }

    /// The options of every case.
    #[must_use]
    fn options() -> Vec<SelectOption> {
        Self::cases()
            .iter()
            .map(|case| SelectOption {
                value: serde_json::to_value(case).unwrap_or_default(),
                label: case.label(),
                description: case.description(),
                disabled: false,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn rows_read_their_value_and_label_with_fallbacks() {
        let options = json!([
            {"value": 1, "label": "Admin", "description": "Everything", "disabled": true},
            {"id": 2, "name": "Editor"},
            {"key": "viewer"},
        ])
        .into_options();

        assert_eq!(
            serde_json::to_value(options).unwrap(),
            json!([
                {"value": 1, "label": "Admin", "description": "Everything", "disabled": true},
                {"value": 2, "label": "Editor", "description": null, "disabled": false},
                {"value": 2, "label": "2", "description": null, "disabled": false},
            ])
        );
    }

    #[test]
    fn maps_use_their_keys_as_values() {
        let options = json!({"free": "Free", "10": "Ten"}).into_options();
        assert_eq!(options[0], SelectOption::new("free", "Free"));
        assert_eq!(options[1], SelectOption::new(10, "Ten"));
    }

    #[test]
    fn lists_label_each_value_with_itself() {
        assert_eq!(
            ["S", "M"].into_options(),
            vec![SelectOption::new("S", "S"), SelectOption::new("M", "M")]
        );
        assert_eq!(vec![(1, "One")].into_options(), vec![SelectOption::new(1, "One")]);
    }
}
