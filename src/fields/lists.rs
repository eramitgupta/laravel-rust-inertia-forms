//! Fields that hold a list the user edits: tags and key / value rows.

use serde_json::{Map, Value, json};

use laravel::validation::Rule;

use super::{Base, Field, count};
use crate::config::fill;
use crate::data;
use crate::rules::{self, Distinct, HasEntry, RequiredWithSibling};
use crate::validation::{FieldRules, Scope};

/// Free-text tags: the user types a value and presses Enter or a comma to add it, and can drag
/// tags to reorder them. The value is a list of strings.
///
/// ```
/// use erag_inertia_forms::fields::TagsInput;
///
/// TagsInput::make("skills").suggestions(["Rust", "Laravel", "Vue"]).max_tags(5);
/// ```
#[derive(Clone, Debug)]
pub struct TagsInput {
    base: Base,
    suggestions: Vec<String>,
    max_tags: Option<u32>,
    max_tag_length: Option<u32>,
    reorderable: bool,
}

impl TagsInput {
    /// A tags input named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            suggestions: Vec::new(),
            max_tags: None,
            max_tag_length: None,
            reorderable: true,
        }
    }

    /// Values offered while typing.
    #[must_use]
    pub fn suggestions<I: IntoIterator<Item: ToString>>(mut self, suggestions: I) -> Self {
        self.suggestions = suggestions
            .into_iter()
            .map(|suggestion| suggestion.to_string())
            .collect();
        self
    }

    /// The most tags allowed.
    #[must_use]
    pub const fn max_tags(mut self, count: u32) -> Self {
        self.max_tags = Some(count);
        self
    }

    /// The most characters a tag may have.
    #[must_use]
    pub const fn max_tag_length(mut self, characters: u32) -> Self {
        self.max_tag_length = Some(characters);
        self
    }

    /// Whether tags can be dragged to change their order. On by default.
    #[must_use]
    pub const fn reorderable(mut self, reorderable: bool) -> Self {
        self.reorderable = reorderable;
        self
    }
}

impl Field for TagsInput {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "TagsInput"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let name = scope.name();
        let tags = format!("{name}.*");
        let mut type_rules = vec![rules::array()];
        if let Some(max) = self.max_tags {
            type_rules.push(("max_items", Rule::max_items(count(max))));
        }
        let rules = scope
            .rules(&self.base, type_rules)
            .listed(name)
            .rule(&tags, "string", Rule::string())
            .rule(&tags, "distinct", Rule::custom(Distinct::new(tags.clone(), false)));
        match self.max_tag_length {
            Some(max) => rules.rule(&tags, "max_length", Rule::max_length(count(max))),
            None => rules,
        }
    }

    fn empty_value(&self) -> Value {
        Value::Array(Vec::new())
    }

    /// A list, or comma-separated text such as `"rust, laravel"`, as a list of strings.
    fn format_value(&self, value: Value) -> Value {
        let tags: Vec<Value> = match value {
            Value::String(text) => text
                .split(',')
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
                .map(|tag| tag.to_owned().into())
                .collect(),
            other => data::list(other).iter().map(|tag| data::text(tag).into()).collect(),
        };
        Value::Array(tags)
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("suggestions".to_owned(), self.suggestions.clone().into()),
            ("maxTags".to_owned(), self.max_tags.into()),
            ("maxTagLength".to_owned(), self.max_tag_length.into()),
            ("reorderable".to_owned(), self.reorderable.into()),
        ])
    }
}

/// Editable key / value rows, such as metadata or HTTP headers. Rows can be added, removed and
/// reordered.
///
/// The browser edits a list of `{"key": …, "value": …}` rows. A bound map, a list of rows or a
/// JSON string of either fills them in.
///
/// ```
/// use erag_inertia_forms::fields::KeyValue;
///
/// KeyValue::make("headers").key_label("Header").value_label("Content").max_items(10);
/// ```
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate setting the browser packages read"
)]
#[derive(Clone, Debug)]
pub struct KeyValue {
    base: Base,
    key_label: Option<String>,
    value_label: Option<String>,
    key_placeholder: Option<String>,
    value_placeholder: Option<String>,
    add_action_label: Option<String>,
    reorderable: bool,
    addable: bool,
    deletable: bool,
    editable_keys: bool,
    max_items: Option<u32>,
    max_key_length: Option<u32>,
    max_value_length: Option<u32>,
}

impl KeyValue {
    /// Key / value rows named `name`. Keys may have up to 255 characters.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            key_label: None,
            value_label: None,
            key_placeholder: None,
            value_placeholder: None,
            add_action_label: None,
            reorderable: true,
            addable: true,
            deletable: true,
            editable_keys: true,
            max_items: None,
            max_key_length: Some(255),
            max_value_length: None,
        }
    }

    /// The heading of the key column. The browser package shows "Key" unless set.
    #[must_use]
    pub fn key_label(mut self, label: impl Into<String>) -> Self {
        self.key_label = Some(label.into());
        self
    }

    /// The heading of the value column. The browser package shows "Value" unless set.
    #[must_use]
    pub fn value_label(mut self, label: impl Into<String>) -> Self {
        self.value_label = Some(label.into());
        self
    }

    /// The placeholder of the key inputs.
    #[must_use]
    pub fn key_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.key_placeholder = Some(placeholder.into());
        self
    }

    /// The placeholder of the value inputs.
    #[must_use]
    pub fn value_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.value_placeholder = Some(placeholder.into());
        self
    }

    /// The text of the button that adds a row. The browser package shows "Add row" unless set.
    #[must_use]
    pub fn add_action_label(mut self, label: impl Into<String>) -> Self {
        self.add_action_label = Some(label.into());
        self
    }

    /// Whether rows can be reordered. On by default.
    #[must_use]
    pub const fn reorderable(mut self, reorderable: bool) -> Self {
        self.reorderable = reorderable;
        self
    }

    /// Whether rows can be added. On by default.
    #[must_use]
    pub const fn addable(mut self, addable: bool) -> Self {
        self.addable = addable;
        self
    }

    /// Whether rows can be removed. On by default.
    #[must_use]
    pub const fn deletable(mut self, deletable: bool) -> Self {
        self.deletable = deletable;
        self
    }

    /// Whether the keys can be changed. Turn it off to edit only the values of preset keys.
    #[must_use]
    pub const fn editable_keys(mut self, editable: bool) -> Self {
        self.editable_keys = editable;
        self
    }

    /// The most rows allowed.
    #[must_use]
    pub const fn max_items(mut self, count: u32) -> Self {
        self.max_items = Some(count);
        self
    }

    /// The most characters a key may have, or `None` for no limit. 255 unless set.
    #[must_use]
    pub fn max_key_length(mut self, characters: impl Into<Option<u32>>) -> Self {
        self.max_key_length = characters.into();
        self
    }

    /// The most characters a value may have.
    #[must_use]
    pub const fn max_value_length(mut self, characters: u32) -> Self {
        self.max_value_length = Some(characters);
        self
    }
}

impl Field for KeyValue {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "KeyValue"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let texts = scope.translations();
        let (name, label) = (scope.name(), scope.label());
        let mut type_rules = vec![rules::array()];
        if let Some(max) = self.max_items {
            type_rules.push(("max_items", Rule::max_items(count(max))));
        }
        if self.base.is_required() {
            type_rules.push((
                "has_entry",
                Rule::custom(HasEntry::new(texts.key_value_required.clone())),
            ));
        }
        let (key, value) = (format!("{name}.*.key"), format!("{name}.*.value"));
        let cell = |column: &str| {
            fill(
                &texts.key_value_cell_attribute,
                &[("label", label), ("column", &column.to_lowercase())],
            )
        };
        let mut rules = scope
            .rules(&self.base, type_rules)
            .listed(name)
            .keys(format!("{name}.*"), &["key", "value"])
            .nullable(&key)
            .rule(&key, "string", Rule::string())
            .rule(
                &key,
                "required_with",
                Rule::custom(RequiredWithSibling::new("value")).message(texts.key_value_key_required_with.clone()),
            )
            .rule(
                &key,
                "distinct",
                Rule::custom(Distinct::new(key.clone(), true)).message(texts.key_value_key_distinct.clone()),
            )
            .label(&key, cell(self.key_label.as_deref().unwrap_or(&texts.key_value_key)))
            .nullable(&value)
            .rule(&value, "string", Rule::string())
            .label(
                &value,
                cell(self.value_label.as_deref().unwrap_or(&texts.key_value_value)),
            );
        if let Some(max) = self.max_key_length {
            rules = rules.rule(&key, "max_length", Rule::max_length(count(max)));
        }
        if let Some(max) = self.max_value_length {
            rules = rules.rule(&value, "max_length", Rule::max_length(count(max)));
        }
        rules
    }

    fn dehydrate(&self, value: Value) -> Value {
        let mut entries = Map::new();
        for row in data::list(value) {
            let Value::Object(mut row) = row else {
                continue;
            };
            let key = row.get("key").map_or_default(data::text);
            if !key.trim().is_empty() {
                entries.insert(key, row.remove("value").unwrap_or_default());
            }
        }
        data::map_or_empty_list(entries)
    }

    fn empty_value(&self) -> Value {
        Value::Array(Vec::new())
    }

    fn format_value(&self, value: Value) -> Value {
        let value = match value {
            Value::String(text) => serde_json::from_str(&text).unwrap_or_default(),
            other => other,
        };
        let entries: Vec<(String, Value)> = match value {
            Value::Array(list) => {
                if list
                    .iter()
                    .all(|row| row.as_object().is_some_and(|row| row.contains_key("key")))
                {
                    let rows = list.iter().map(|row| {
                        let cell = |name: &str| row.get(name).map_or_default(data::text);
                        json!({"key": cell("key"), "value": cell("value")})
                    });
                    return Value::Array(rows.collect());
                }
                list.into_iter()
                    .enumerate()
                    .map(|(index, item)| (index.to_string(), item))
                    .collect()
            }
            Value::Object(map) => map.into_iter().collect(),
            _ => Vec::new(),
        };
        let rows = entries.into_iter().map(|(key, item)| {
            let value = match item {
                Value::Array(_) | Value::Object(_) => item.to_string(),
                scalar => data::text(&scalar),
            };
            json!({"key": key, "value": value})
        });
        Value::Array(rows.collect())
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("keyLabel".to_owned(), self.key_label.clone().into()),
            ("valueLabel".to_owned(), self.value_label.clone().into()),
            ("keyPlaceholder".to_owned(), self.key_placeholder.clone().into()),
            ("valuePlaceholder".to_owned(), self.value_placeholder.clone().into()),
            ("addActionLabel".to_owned(), self.add_action_label.clone().into()),
            ("reorderable".to_owned(), self.reorderable.into()),
            ("addable".to_owned(), self.addable.into()),
            ("deletable".to_owned(), self.deletable.into()),
            ("editableKeys".to_owned(), self.editable_keys.into()),
            ("maxItems".to_owned(), self.max_items.into()),
        ])
    }
}
