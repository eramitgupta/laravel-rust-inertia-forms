//! A form's validation: the rules each field adds, the submitted paths they apply to, and the
//! values a valid submission returns.

use std::sync::{Arc, Mutex};

use laravel::http::Request;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::{Map, Value};

use crate::config::Translations;
use crate::data;
use crate::fields::Base;
use crate::rules::IsArray;

/// Where a field is validated: the path of its value in the submitted values and the label its
/// messages show. Fields inside a [`Blocks`](crate::fields::Blocks) or
/// [`Repeater`](crate::fields::Repeater) are validated once per item, at paths such as
/// `body.2.data.heading`.
#[derive(Debug)]
pub struct Scope<'a> {
    name: String,
    label: String,
    data: &'a Value,
    translations: &'a Translations,
}

impl<'a> Scope<'a> {
    pub(crate) fn new(
        name: impl Into<String>,
        label: impl Into<String>,
        data: &'a Value,
        translations: &'a Translations,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            data,
            translations,
        }
    }

    /// The path of the field's value, such as `email` or `body.2.data.heading`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The label the field's messages show.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The values being validated: the submitted values on top of the form's starting values.
    #[must_use]
    pub const fn data(&self) -> &'a Value {
        self.data
    }

    /// The package's message texts, as the application configures them.
    #[must_use]
    pub const fn translations(&self) -> &'a Translations {
        self.translations
    }

    /// The scope of a field nested in this one, at `name` with the label `label`.
    pub(crate) fn nested(&self, name: String, label: String) -> Self {
        Self {
            name,
            label,
            data: self.data,
            translations: self.translations,
        }
    }

    /// The rules most fields make for their value: `required` when the field is required (or
    /// null allowed when it isn't), then `type_rules`, then the rules given with
    /// [`FieldExt::rule`](crate::FieldExt::rule). The label applies to the value and, for a
    /// list, to each of its entries.
    ///
    /// Name each type rule as a form's [`messages`](crate::Form::messages) names it, such as
    /// `"max_length"`.
    pub fn rules(&self, base: &Base, type_rules: impl IntoIterator<Item = (&'static str, Rule)>) -> FieldRules {
        let mut rules = FieldRules::new().presence(&self.name, base.is_required());
        for (name, rule) in type_rules {
            rules = rules.rule(&self.name, name, rule);
        }
        rules
            .rules(&self.name, base.rules().iter().cloned())
            .label(&self.name, &self.label)
            .label(format!("{}.*", self.name), &self.label)
    }
}

/// The rules, labels and settings a field adds to its form's validation, each for a path of the
/// submitted values. In a path, `*` stands for every entry of a list, so `tags.*` checks each
/// tag.
///
/// ```
/// use erag_inertia_forms::validation::FieldRules;
/// use laravel::validation::Rule;
///
/// let rules = FieldRules::new()
///     .presence("tags", true)
///     .array("tags")
///     .rule("tags", "max_items", Rule::max_items(5))
///     .rule("tags.*", "max_length", Rule::max_length(20))
///     .label("tags", "Tags")
///     .label("tags.*", "Tags");
/// ```
#[derive(Debug, Default)]
pub struct FieldRules {
    entries: Vec<Entry>,
    labels: Vec<(String, String)>,
}

#[derive(Debug)]
struct Entry {
    path: String,
    rules: Vec<(Option<&'static str>, Rule)>,
    nullable: bool,
    /// The value is a list or map whose entries have rules of their own, so the validated values
    /// take it from those entries.
    list: bool,
    /// The rules check every entry of the list at the path without its trailing `.*`, files
    /// included.
    each: bool,
}

impl Entry {
    fn new(path: String) -> Self {
        Self {
            path,
            rules: Vec::new(),
            nullable: false,
            list: false,
            each: false,
        }
    }
}

impl FieldRules {
    /// No rules.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn entry(&mut self, path: String) -> &mut Entry {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.path == path)
            .unwrap_or_else(|| {
                self.entries.push(Entry::new(path));
                self.entries.len() - 1
            });
        &mut self.entries[index]
    }

    /// Adds a rule for the value at `path`. `name` is how a form's
    /// [`messages`](crate::Form::messages) name the rule, such as `"required"`.
    #[must_use]
    pub fn rule(mut self, path: impl Into<String>, name: &'static str, rule: Rule) -> Self {
        self.entry(path.into()).rules.push((Some(name), rule));
        self
    }

    /// Adds rules without a name for the value at `path`, such as the rules given with
    /// [`FieldExt::rule`](crate::FieldExt::rule).
    #[must_use]
    pub fn rules(mut self, path: impl Into<String>, rules: impl IntoIterator<Item = Rule>) -> Self {
        self.entry(path.into())
            .rules
            .extend(rules.into_iter().map(|rule| (None, rule)));
        self
    }

    /// Requires the value at `path` when `required` is true, and allows it to be null otherwise.
    #[must_use]
    pub fn presence(self, path: impl Into<String>, required: bool) -> Self {
        if required {
            self.rule(path, "required", Rule::required())
        } else {
            self.nullable(path)
        }
    }

    /// Allows the value at `path` to be null, so its other rules don't run on null.
    #[must_use]
    pub fn nullable(mut self, path: impl Into<String>) -> Self {
        self.entry(path.into()).nullable = true;
        self
    }

    /// Requires the value at `path` to be a list or a map, named `"array"`. Its entries are
    /// checked by the rules of `path.*` and deeper paths, and the validated values keep only the
    /// entries those rules check.
    #[must_use]
    pub fn array(self, path: impl Into<String>) -> Self {
        let path = path.into();
        let (name, rule) = crate::rules::array();
        self.rule(path.clone(), name, rule).listed(path)
    }

    /// Marks the value at `path` as a list whose entries have rules of their own, for a list
    /// whose `"array"` rule is already added.
    pub(crate) fn listed(mut self, path: impl Into<String>) -> Self {
        self.entry(path.into()).list = true;
        self
    }

    /// Requires the value at `path` to be a map with only these keys, named `"array"`. The
    /// validated values keep the whole map.
    #[must_use]
    pub fn keys(self, path: impl Into<String>, keys: &[&str]) -> Self {
        self.rule(path, "array", Rule::custom(IsArray::with_keys(keys)))
    }

    /// Adds a rule for every entry of the list at `path`, as the framework checks a list. Use it
    /// for lists of uploaded files, which aren't part of the submitted values the paths are
    /// matched against.
    #[must_use]
    pub fn each(mut self, path: impl Into<String>, name: &'static str, rule: Rule) -> Self {
        let entry = self.entry(format!("{}.*", path.into()));
        entry.each = true;
        entry.rules.push((Some(name), rule));
        self
    }

    /// Sets the label that messages show for the value at `path`.
    #[must_use]
    pub fn label(mut self, path: impl Into<String>, label: impl Into<String>) -> Self {
        let path = path.into();
        self.labels.retain(|(existing, _)| *existing != path);
        self.labels.push((path, label.into()));
        self
    }

    /// Adds the rules and labels of `other`. Its paths replace the same paths here.
    #[must_use]
    pub fn merge(mut self, other: Self) -> Self {
        for entry in other.entries {
            match self.entries.iter_mut().find(|existing| existing.path == entry.path) {
                Some(existing) => *existing = entry,
                None => self.entries.push(entry),
            }
        }
        for (path, label) in other.labels {
            self = self.label(path, label);
        }
        self
    }

    /// The paths that have rules, in order, with `*` for every entry of a list.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|entry| entry.path.as_str())
    }

    /// The names of the rules at `path`, in order, as a form's
    /// [`messages`](crate::Form::messages) name them: `"nullable"` first when the value may be
    /// null, and `"custom"` for a rule added without a name. `None` when `path` has no rules.
    ///
    /// ```
    /// use erag_inertia_forms::validation::FieldRules;
    /// use laravel::validation::Rule;
    ///
    /// let rules = FieldRules::new()
    ///     .presence("bio", false)
    ///     .rule("bio", "max_length", Rule::max_length(500));
    ///
    /// assert_eq!(rules.names("bio"), Some(vec!["nullable", "max_length"]));
    /// ```
    #[must_use]
    pub fn names(&self, path: &str) -> Option<Vec<&'static str>> {
        let entry = self.entries.iter().find(|entry| entry.path == path)?;
        let nullable = entry.nullable.then_some("nullable");
        let rules = entry.rules.iter().map(|(name, _)| name.unwrap_or("custom"));
        Some(nullable.into_iter().chain(rules).collect())
    }

    /// The framework rules for the submitted `input`, with each `*` matched against the
    /// entries it has, the form's own `messages` and `attributes` applied, and the paths the
    /// validated values are taken from.
    pub(crate) fn compile(
        &self,
        input: &Value,
        messages: &[(String, String)],
        attributes: &[(String, String)],
    ) -> (Rules, Checked) {
        let labels: Vec<(&str, &str)> = self
            .labels
            .iter()
            .chain(attributes)
            .map(|(path, label)| (path.as_str(), label.as_str()))
            .collect();
        let label_of = |path: &str, pattern: &str| {
            let find = |wanted: &str| {
                let mut found = labels.iter().rev();
                found
                    .clone()
                    .find(|(key, _)| *key == wanted)
                    .or_else(|| found.find(|(key, _)| matches(key, wanted)))
            };
            [path, pattern]
                .into_iter()
                .find_map(find)
                .map(|(_, label)| with_position(label, path))
        };

        let mut rules = Rules::new();
        let mut keys = Vec::new();
        for entry in &self.entries {
            if entry.each {
                let list = entry.path.strip_suffix(".*").unwrap_or(&entry.path);
                for parent in expand(list, input) {
                    let item = format!("{parent}.*");
                    let items = with_messages(&entry.rules, &item, messages);
                    rules = rules.each_value(parent.clone(), items);
                    if let Some(label) = label_of(&item, &entry.path) {
                        rules = rules.item_label(parent.clone(), label);
                    }
                    keys.extend(expand(&item, input).into_iter().map(|path| Key {
                        path,
                        list: false,
                        each: true,
                    }));
                }
                continue;
            }
            for path in expand(&entry.path, input) {
                rules = rules.field(path.clone(), with_messages(&entry.rules, &path, messages));
                if entry.nullable {
                    rules = rules.nullable(path.clone());
                }
                if let Some(label) = label_of(&path, &entry.path) {
                    rules = rules.label(path.clone(), label);
                }
                keys.push(Key {
                    path,
                    list: entry.list,
                    each: false,
                });
            }
        }
        (rules, Checked { keys })
    }
}

/// A path the rules check, and how the validated values treat it.
#[derive(Debug)]
struct Key {
    path: String,
    list: bool,
    each: bool,
}

/// The paths a form's rules check for one submission.
#[derive(Debug)]
pub(crate) struct Checked {
    keys: Vec<Key>,
}

impl Checked {
    /// The submitted values the rules checked: each checked path's value, except lists whose
    /// entries have rules of their own, which keep only those entries. Unchecked keys are left
    /// out.
    pub(crate) fn values(&self, input: &Value) -> Map<String, Value> {
        let mut validated = Map::new();
        for key in self.keys.iter().filter(|key| !key.each) {
            let Some(value) = data::get(input, &key.path) else {
                continue;
            };
            let prefix = format!("{}.", key.path);
            if key.list && !value.is_null() && self.keys.iter().any(|other| other.path.starts_with(&prefix)) {
                continue;
            }
            data::set(&mut validated, &key.path, value.clone());
        }
        match data::lists(Value::Object(validated)) {
            Value::Object(validated) => validated,
            _ => Map::new(),
        }
    }
}

/// A label with `:index` and `:position` filled from the first list index in `path`, so the
/// label of `metadata.2.key` can read "Metadata key (row 3)".
fn with_position(label: &str, path: &str) -> String {
    match path.split('.').find_map(|segment| segment.parse::<usize>().ok()) {
        Some(index) => label
            .replace(":position", &(index + 1).to_string())
            .replace(":index", &index.to_string()),
        None => label.to_owned(),
    }
}

/// The rules with the form's messages attached: a message keyed `path.rule`, `rule` or `path`,
/// where `*` in a key matches any one part of the path.
fn with_messages(rules: &[(Option<&'static str>, Rule)], path: &str, messages: &[(String, String)]) -> Vec<Rule> {
    rules
        .iter()
        .map(|(name, rule)| {
            let wanted = name.map_or_else(
                || vec![path.to_owned()],
                |name| vec![format!("{path}.{name}"), name.to_owned(), path.to_owned()],
            );
            let message = wanted
                .iter()
                .find_map(|wanted| messages.iter().find(|(key, _)| matches(key, wanted)));
            match message {
                Some((_, message)) => rule.clone().message(message.clone()),
                None => rule.clone(),
            }
        })
        .collect()
}

/// Whether a key, where `*` stands for any one part, matches a path.
fn matches(key: &str, path: &str) -> bool {
    if !key.contains('*') {
        return key == path;
    }
    let keys: Vec<&str> = key.split('.').collect();
    let parts: Vec<&str> = path.split('.').collect();
    keys.len() == parts.len() && keys.iter().zip(&parts).all(|(key, part)| *key == "*" || key == part)
}

/// The submitted paths a path with `*` stands for: one for each entry of each list it passes
/// through. A list that's missing, or isn't a list or map, has no entries. The parts after the
/// last `*` are kept whether the input has them or not, so their `required` rules still run.
pub(crate) fn expand(pattern: &str, input: &Value) -> Vec<String> {
    let mut paths: Vec<(String, Option<&Value>)> = vec![(String::new(), Some(input))];
    for segment in pattern.split('.') {
        let mut next = Vec::new();
        for (path, value) in paths {
            let join = |key: &str| {
                if path.is_empty() {
                    key.to_owned()
                } else {
                    format!("{path}.{key}")
                }
            };
            if segment == "*" {
                match value {
                    Some(Value::Array(items)) => {
                        next.extend(
                            items
                                .iter()
                                .enumerate()
                                .map(|(index, item)| (join(&index.to_string()), Some(item))),
                        );
                    }
                    Some(Value::Object(map)) => next.extend(map.iter().map(|(key, item)| (join(key), Some(item)))),
                    _ => {}
                }
            } else {
                let child = value.and_then(|value| match value {
                    Value::Object(map) => map.get(segment),
                    Value::Array(items) => segment.parse::<usize>().ok().and_then(|index| items.get(index)),
                    _ => None,
                });
                next.push((join(segment), child));
            }
        }
        paths = next;
    }
    paths.into_iter().map(|(path, _)| path).collect()
}

/// Rules waiting in a request's extensions for [`Submission`] to pick them up.
#[derive(Clone)]
pub(crate) struct PendingRules(Arc<Mutex<Option<Rules>>>);

impl PendingRules {
    pub(crate) fn new(rules: Rules) -> Self {
        Self(Arc::new(Mutex::new(Some(rules))))
    }

    fn take(&self) -> Option<Rules> {
        self.0.lock().ok()?.take()
    }
}

/// A form's submission, validated by the rules its form builds for it. The rules reach it
/// through the request's [`PendingRules`], so uploaded files are checked too.
#[laravel::input]
pub(crate) struct Submission {}

impl ValidatesRequest for Submission {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(request
            .extension::<PendingRules>()
            .and_then(PendingRules::take)
            .unwrap_or(rules))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{expand, matches};

    #[test]
    fn expands_wildcards_against_the_input() {
        let input = json!({"tags": ["a", "b"], "body": [{"type": "x"}, "nope"], "meta": {"a": 1}});
        assert_eq!(expand("tags.*", &input), ["tags.0", "tags.1"]);
        assert_eq!(expand("body.*.type", &input), ["body.0.type", "body.1.type"]);
        assert_eq!(expand("meta.*", &input), ["meta.a"]);
        assert_eq!(expand("missing.*", &input), Vec::<String>::new());
        assert_eq!(expand("name", &input), ["name"]);
        assert_eq!(expand("address.city", &input), ["address.city"]);
    }

    #[test]
    fn matches_keys_with_wildcards() {
        assert!(matches("tags.*", "tags.1"));
        assert!(matches("email", "email"));
        assert!(!matches("tags.*", "tags"));
        assert!(!matches("tags.*", "tags.1.name"));
    }
}
