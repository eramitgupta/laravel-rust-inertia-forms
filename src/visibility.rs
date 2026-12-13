//! Visibility rules: show or hide a field or fieldset depending on another field's value.

use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::Value;

use crate::data;

/// How a visibility rule compares a field's value with its target.
///
/// ```
/// use erag_inertia_forms::Op;
/// use erag_inertia_forms::fields::TextInput;
/// use erag_inertia_forms::prelude::*;
///
/// TextInput::make("guardian").visible_when("age", Op::Lt.value(18));
/// TextInput::make("bio_title").visible_when("bio", Op::NotEmpty);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    /// Equal, comparing the values as text.
    Eq,
    /// Not equal, comparing the values as text.
    NotEq,
    /// Greater than, for numbers.
    Gt,
    /// Greater than or equal, for numbers.
    Gte,
    /// Less than, for numbers.
    Lt,
    /// Less than or equal, for numbers.
    Lte,
    /// One of a list of values.
    In,
    /// None of a list of values.
    NotIn,
    /// A list that holds the value, or text that contains it.
    Contains,
    /// `null`, an empty string or an empty list.
    Empty,
    /// Anything but `null`, an empty string or an empty list.
    NotEmpty,
    /// A value that counts as on, such as `true`, `1` or `"yes"`.
    Truthy,
    /// A value that counts as off: `null`, `false`, `0`, `"0"`, `"false"`, `""` or an empty list.
    Falsy,
}

impl Op {
    /// A comparison of a field's value with `value`, such as `Op::Gte.value(18)`.
    pub fn value(self, value: impl serde::Serialize) -> Comparison {
        Comparison {
            operator: self,
            value: serde_json::to_value(value).unwrap_or_default(),
        }
    }

    /// The operator as the browser packages read it, such as `>=` or `not_empty`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "=",
            Self::NotEq => "!=",
            Self::Gt => ">",
            Self::Gte => ">=",
            Self::Lt => "<",
            Self::Lte => "<=",
            Self::In => "in",
            Self::NotIn => "not_in",
            Self::Contains => "contains",
            Self::Empty => "empty",
            Self::NotEmpty => "not_empty",
            Self::Truthy => "truthy",
            Self::Falsy => "falsy",
        }
    }
}

/// One visibility rule: a field, an operator and a target value.
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    field: String,
    operator: Op,
    value: Value,
    negate: bool,
}

impl Condition {
    /// A rule that compares `field` with `when`. `negate` hides instead of shows on a match.
    pub fn new(field: impl Into<String>, when: impl When, negate: bool) -> Self {
        let (operator, value) = when.into_parts();
        Self {
            field: field.into(),
            operator,
            value,
            negate,
        }
    }

    /// The field the rule reads.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    /// The operator.
    #[must_use]
    pub const fn operator(&self) -> Op {
        self.operator
    }

    /// The target value.
    #[must_use]
    pub const fn value(&self) -> &Value {
        &self.value
    }

    /// Whether a match hides instead of shows.
    #[must_use]
    pub const fn negate(&self) -> bool {
        self.negate
    }

    /// Whether the rule lets the field show with the given form values.
    #[must_use]
    pub fn passes(&self, data: &Value) -> bool {
        let actual = data::get(data, &self.field).unwrap_or(&Value::Null);
        self.evaluate(actual) != self.negate
    }

    fn evaluate(&self, actual: &Value) -> bool {
        let expected = &self.value;
        match self.operator {
            Op::Eq => equals(actual, expected),
            Op::NotEq => !equals(actual, expected),
            Op::Gt => compare(actual, expected, |a, b| a > b),
            Op::Gte => compare(actual, expected, |a, b| a >= b),
            Op::Lt => compare(actual, expected, |a, b| a < b),
            Op::Lte => compare(actual, expected, |a, b| a <= b),
            Op::In => in_list(actual, expected),
            Op::NotIn => !in_list(actual, expected),
            Op::Contains => contains(actual, expected),
            Op::Empty => data::is_empty(actual),
            Op::NotEmpty => !data::is_empty(actual),
            Op::Truthy => is_truthy(actual),
            Op::Falsy => !is_truthy(actual),
        }
    }
}

impl Serialize for Condition {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(4))?;
        map.serialize_entry("field", &self.field)?;
        map.serialize_entry("operator", self.operator.as_str())?;
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("negate", &self.negate)?;
        map.end()
    }
}

/// What `visible_when` and `hidden_when` compare a field with.
///
/// - A value, such as `"team"`, `true` or `18`, matches an equal value.
/// - A list, such as `["IN", "US"]`, matches any value in it.
/// - An [`Op`] without a value, such as `Op::NotEmpty` or `Op::Truthy`, checks the value alone.
/// - A [`Comparison`], such as `Op::Gte.value(18)`, compares with the operator.
///
/// Text is always a value: `visible_when("status", "empty")` matches the text `empty`. Use
/// `Op::Empty` to match an empty field.
pub trait When {
    /// The operator and the target value.
    fn into_parts(self) -> (Op, Value);
}

impl<T: serde::Serialize> When for T {
    fn into_parts(self) -> (Op, Value) {
        let value = serde_json::to_value(self).unwrap_or_default();
        let operator = if value.is_array() || value.is_object() {
            Op::In
        } else {
            Op::Eq
        };
        (operator, value)
    }
}

impl When for Op {
    fn into_parts(self) -> (Op, Value) {
        (self, Value::Null)
    }
}

/// An operator and the value it compares with, made with [`Op::value`].
#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    operator: Op,
    value: Value,
}

impl When for Comparison {
    fn into_parts(self) -> (Op, Value) {
        (self.operator, self.value)
    }
}

/// A value as text for comparing: `null` is empty, booleans are `true` and `false`, and lists
/// and maps are JSON.
fn normalize(value: &Value) -> String {
    match value {
        Value::Bool(true) => "true".to_owned(),
        Value::Bool(false) => "false".to_owned(),
        Value::Array(_) | Value::Object(_) => value.to_string(),
        other => data::text(other),
    }
}

fn equals(actual: &Value, expected: &Value) -> bool {
    normalize(actual) == normalize(expected)
}

fn compare(actual: &Value, expected: &Value, comparison: impl Fn(f64, f64) -> bool) -> bool {
    match (data::numeric(actual), data::numeric(expected)) {
        (Some(actual), Some(expected)) => comparison(actual, expected),
        _ => false,
    }
}

fn in_list(actual: &Value, list: &Value) -> bool {
    let actual = normalize(actual);
    match list {
        Value::Array(list) => list.iter().any(|candidate| normalize(candidate) == actual),
        Value::Object(map) => map.values().any(|candidate| normalize(candidate) == actual),
        Value::Null => false,
        candidate => normalize(candidate) == actual,
    }
}

fn contains(actual: &Value, needle: &Value) -> bool {
    let needle = normalize(needle);
    match actual {
        Value::Array(list) => list.iter().any(|item| normalize(item) == needle),
        Value::Object(map) => map.values().any(|item| normalize(item) == needle),
        Value::String(text) => !needle.is_empty() && text.contains(&needle),
        _ => false,
    }
}

fn is_truthy(value: &Value) -> bool {
    match value {
        Value::String(text) => !text.is_empty() && text != "0" && text != "false",
        other => data::truthy(other),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn condition(field: &str, when: impl When) -> Condition {
        Condition::new(field, when, false)
    }

    #[test]
    fn values_lists_and_operators_pick_the_operator() {
        assert_eq!(condition("a", "x").operator(), Op::Eq);
        assert_eq!(condition("a", ["x", "y"]).operator(), Op::In);
        assert_eq!(condition("a", Op::NotEmpty).operator(), Op::NotEmpty);
        assert_eq!(condition("a", Op::Gte.value(18)).operator(), Op::Gte);
        assert_eq!(condition("a", "not_empty").operator(), Op::Eq);
    }

    #[test]
    fn rules_compare_like_the_browser() {
        let data = json!({"age": "20", "plan": "team", "tags": ["vip"], "bio": "", "on": "false", "n": 1});
        assert!(condition("age", Op::Gte.value(18)).passes(&data));
        assert!(!condition("age", Op::Lt.value(18)).passes(&data));
        assert!(condition("plan", ["free", "team"]).passes(&data));
        assert!(condition("tags", Op::Contains.value("vip")).passes(&data));
        assert!(condition("bio", Op::Empty).passes(&data));
        assert!(condition("on", Op::Falsy).passes(&data));
        assert!(condition("n", true).passes(&json!({"n": true})));
        assert!(condition("n", "1").passes(&data));
        assert!(condition("missing", serde_json::Value::Null).passes(&data));
        assert!(!Condition::new("plan", "team", true).passes(&data));
    }
}
