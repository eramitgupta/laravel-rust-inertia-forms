//! The validation rules the fields add on top of the framework's own: the checks the built-in
//! rules don't make, such as a value that must be a list, a one-time code's exact length, or a
//! remote select's value that must be one of its records.

use std::sync::Arc;

use laravel::time::civil;
use laravel::validation::{Field, InputObject, InputValue, Message, Rule, RuleError, ValidationRule};
use serde_json::Value;

use crate::fields::BoxFuture;
use crate::options::SelectOption;

/// The message of a value that must be a list or a map.
const ARRAY: &str = "The :attribute field must be an array.";

/// A list or a map: as a form sends `tags[0]` or `address[city]`, or as JSON sends either. With
/// `keys`, a map may only have those keys and a list only those positions.
pub(crate) struct IsArray {
    keys: Option<Vec<String>>,
}

impl IsArray {
    pub(crate) const fn any() -> Self {
        Self { keys: None }
    }

    pub(crate) fn with_keys(keys: &[&str]) -> Self {
        Self {
            keys: Some(keys.iter().map(|key| (*key).to_owned()).collect()),
        }
    }

    fn allows(&self, key: &str) -> bool {
        self.keys
            .as_ref()
            .is_none_or(|keys| keys.iter().any(|allowed| allowed == key))
    }
}

impl ValidationRule for IsArray {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let valid = match field.value {
            None => true,
            Some(value) => {
                if let Some(items) = value.as_array() {
                    (0..items.len()).all(|index| self.allows(&index.to_string()))
                } else if let Some(map) = value.as_object() {
                    map.keys().all(|key| self.allows(key))
                } else {
                    false
                }
            }
        };
        if valid { Ok(()) } else { Err(field.reject(ARRAY)) }
    }
}

/// The `array` rule, by its name.
pub(crate) fn array() -> (&'static str, Rule) {
    ("array", Rule::custom(IsArray::any()))
}

/// The `array` rule allowing only `keys`, by its name.
pub(crate) fn array_with_keys(keys: &[&str]) -> (&'static str, Rule) {
    ("array", Rule::custom(IsArray::with_keys(keys)))
}

/// The `regex` rule for a pattern the package builds, which is always valid.
pub(crate) fn pattern(pattern: &str) -> Rule {
    Rule::regex(pattern).unwrap_or_else(|error| unreachable!("the package's pattern `{pattern}` is invalid: {error}"))
}

/// A number, or text that reads as one, such as `"18"` or `"2.5"`.
pub(crate) struct Numeric;

impl ValidationRule for Numeric {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let valid = match field.value {
            None => true,
            Some(value) if value.is_number() => true,
            Some(value) => value
                .as_str()
                .is_some_and(|text| crate::data::numeric(&Value::String(text.to_owned())).is_some()),
        };
        if valid {
            Ok(())
        } else {
            Err(field.reject("The :attribute field must be a number."))
        }
    }
}

/// `true`, `false`, `1`, `0`, `"1"` or `"0"`.
pub(crate) struct Boolean;

impl ValidationRule for Boolean {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let valid = match field.value {
            None => true,
            Some(value) if value.is_bool() => true,
            Some(value) => {
                if let Some(number) = value.as_number() {
                    matches!(number.as_i64(), Some(0 | 1))
                } else {
                    matches!(value.as_str(), Some("0" | "1"))
                }
            }
        };
        if valid {
            Ok(())
        } else {
            Err(field.reject("The :attribute field must be true or false."))
        }
    }
}

/// Text of exactly `length` characters.
pub(crate) struct Length(pub(crate) usize);

impl ValidationRule for Length {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.map(text) {
            Some(Some(value)) if value.chars().count() != self.0 => Err(field.reject(
                Message::new("The :attribute field must be :size characters.").with("size", self.0.to_string()),
            )),
            _ => Ok(()),
        }
    }
}

/// A value no other entry of the same list has. `pattern` names the entries, such as `tags.*` or
/// `metadata.*.key`.
pub(crate) struct Distinct {
    pattern: String,
    ignore_case: bool,
}

impl Distinct {
    pub(crate) const fn new(pattern: String, ignore_case: bool) -> Self {
        Self { pattern, ignore_case }
    }

    fn same(&self, first: &str, second: &str) -> bool {
        if self.ignore_case {
            first.to_lowercase() == second.to_lowercase()
        } else {
            first == second
        }
    }
}

impl ValidationRule for Distinct {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.and_then(text) else {
            return Ok(());
        };
        let repeated = matching(field.input, &self.pattern)
            .into_iter()
            .filter(|(path, _)| path != field.name)
            .filter_map(|(_, other)| text(other))
            .any(|other| self.same(&value, &other));
        if repeated {
            Err(field.reject("The :attribute field has a duplicate value."))
        } else {
            Ok(())
        }
    }
}

/// A value required when the entry's `sibling`, such as a key-value row's `value`, is filled in.
pub(crate) struct RequiredWithSibling {
    sibling: &'static str,
}

impl RequiredWithSibling {
    pub(crate) const fn new(sibling: &'static str) -> Self {
        Self { sibling }
    }
}

impl ValidationRule for RequiredWithSibling {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let sibling = match field.name.rsplit_once('.') {
            Some((parent, _)) => format!("{parent}.{}", self.sibling),
            None => self.sibling.to_owned(),
        };
        let sibling_filled = matching(field.input, &sibling)
            .first()
            .is_some_and(|(_, value)| filled(value));
        if sibling_filled && !field.value.is_some_and(filled) {
            Err(field.reject(
                Message::new("The :attribute field is required when :values is present.")
                    .with("values", field.other_label(&sibling)),
            ))
        } else {
            Ok(())
        }
    }

    fn implicit(&self) -> bool {
        true
    }
}

/// A time of day written as `HH:MM`, or `HH:MM:SS` with `seconds`.
pub(crate) struct TimeFormat {
    seconds: bool,
}

impl TimeFormat {
    pub(crate) const fn new(seconds: bool) -> Self {
        Self { seconds }
    }

    fn matches(&self, value: &str) -> bool {
        let parts: Vec<&str> = value.split(':').collect();
        let expected = if self.seconds { 3 } else { 2 };
        parts.len() == expected
            && parts
                .iter()
                .all(|part| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit()))
            && seconds_of_day(value).is_some()
    }
}

impl ValidationRule for TimeFormat {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let format = if self.seconds { "H:i:s" } else { "H:i" };
        match field.value.map(text) {
            Some(Some(value)) if self.matches(&value) => Ok(()),
            None => Ok(()),
            Some(_) => Err(field
                .reject(Message::new("The :attribute field must match the format :format.").with("format", format))),
        }
    }
}

/// A time of day on or after (`after`) or on or before a limit, such as `09:00`.
pub(crate) struct TimeLimit {
    limit: String,
    after: bool,
}

impl TimeLimit {
    pub(crate) fn new(limit: &str, after: bool) -> Self {
        Self {
            limit: limit.to_owned(),
            after,
        }
    }
}

impl ValidationRule for TimeLimit {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let value = field.value.and_then(text);
        let limit = seconds_of_day(&self.limit);
        within(
            field,
            value.as_deref().and_then(seconds_of_day),
            limit,
            self.after,
            self.limit.clone(),
        )
    }
}

/// A date, or a date and time such as `2026-01-01T09:30`.
pub(crate) struct IsDate;

impl ValidationRule for IsDate {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        if field.value.and_then(text).as_deref().and_then(moment).is_some() {
            Ok(())
        } else {
            Err(field.reject("The :attribute field must be a valid date."))
        }
    }
}

/// What a date is compared with.
pub(crate) enum Bound {
    /// A date, or a date and time.
    Date(String),
    /// The value of another field, such as `stay.start`.
    Field(String),
}

/// A date, or a date and time, on or after (`after`) or on or before a [`Bound`].
pub(crate) struct DateLimit {
    bound: Bound,
    after: bool,
}

impl DateLimit {
    pub(crate) const fn new(bound: Bound, after: bool) -> Self {
        Self { bound, after }
    }
}

impl ValidationRule for DateLimit {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let (limit, shown) = match &self.bound {
            Bound::Date(date) => (moment(date), date.clone()),
            Bound::Field(name) => (
                field.get(name).and_then(text).as_deref().and_then(moment),
                field.other_label(name),
            ),
        };
        let value = field.value.and_then(text);
        within(field, value.as_deref().and_then(moment), limit, self.after, shown)
    }
}

/// Passes when `value` is on or after (`after`) or on or before `limit`, and fails with the date
/// limit message, which shows `shown`, when it isn't or when either is missing.
fn within<T: Ord>(
    field: &Field<'_>,
    value: Option<T>,
    limit: Option<T>,
    after: bool,
    shown: String,
) -> Result<(), RuleError> {
    let passes = match (value, limit) {
        (Some(value), Some(limit)) => {
            if after {
                value >= limit
            } else {
                value <= limit
            }
        }
        _ => false,
    };
    if passes {
        return Ok(());
    }
    let template = if after {
        "The :attribute field must be a date after or equal to :date."
    } else {
        "The :attribute field must be a date before or equal to :date."
    };
    Err(field.reject(Message::new(template).with("date", shown)))
}

/// A date such as `2026-01-01`, or a date and time such as `2026-01-01T09:30`, as a moment that
/// compares with others. A date alone is its midnight.
fn moment(text: &str) -> Option<civil::DateTime> {
    text.trim().parse().ok()
}

/// The seconds since midnight of `HH:MM` or `HH:MM:SS`.
fn seconds_of_day(value: &str) -> Option<u32> {
    let mut parts = value.trim().split(':');
    let hours: u32 = parts.next()?.parse().ok()?;
    let minutes: u32 = parts.next()?.parse().ok()?;
    let seconds: u32 = parts.next().map_or(Some(0), |part| part.parse().ok())?;
    (parts.next().is_none() && hours < 24 && minutes < 60 && seconds < 60)
        .then_some(hours * 3600 + minutes * 60 + seconds)
}

type Selected = Arc<dyn Fn(Vec<Value>) -> BoxFuture<'static, laravel::Result<Vec<SelectOption>>> + Send + Sync>;

/// A remote select's value: one of the records its `selected_options_using` callback finds.
pub(crate) struct RemoteOption {
    selected: Selected,
    message: String,
}

impl RemoteOption {
    pub(crate) fn new(selected: Selected, message: String) -> Self {
        Self { selected, message }
    }
}

impl ValidationRule for RemoteOption {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.and_then(scalar) else {
            return Ok(());
        };
        let wanted = crate::data::text(&value);
        let options = (self.selected)(vec![value]).await?;
        if options.iter().any(|option| crate::data::text(&option.value) == wanted) {
            Ok(())
        } else {
            Err(field.reject(self.message.as_str()))
        }
    }
}

/// A key-value list with at least one row that has a key.
pub(crate) struct HasEntry {
    message: String,
}

impl HasEntry {
    pub(crate) const fn new(message: String) -> Self {
        Self { message }
    }
}

impl ValidationRule for HasEntry {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let has_key = field
            .value
            .map_or_default(entries)
            .iter()
            .any(|row| row.get("key").and_then(text).is_some_and(|key| !key.trim().is_empty()));
        if has_key {
            Ok(())
        } else {
            Err(field.reject(self.message.as_str()))
        }
    }
}

/// A composer's value with a message or at least one attachment.
pub(crate) struct HasContent {
    message: String,
}

impl HasContent {
    pub(crate) const fn new(message: String) -> Self {
        Self { message }
    }
}

impl ValidationRule for HasContent {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let value = field.value;
        let message = value
            .and_then(|value| value.get("message"))
            .and_then(text)
            .unwrap_or_default();
        let attachments = value.and_then(|value| value.get("attachments")).map_or_default(entries);
        let has_file = attachments.iter().any(|attachment| !is_blank(attachment));
        if message.trim().is_empty() && !has_file {
            Err(field.reject(self.message.as_str()))
        } else {
            Ok(())
        }
    }
}

/// The messages a [`LinkUrl`] rejects a link with.
pub(crate) struct LinkMessages {
    pub(crate) scheme_required: String,
    pub(crate) scheme_not_allowed: String,
    pub(crate) invalid: String,
}

/// A link: a web address, with or without its scheme, or a link of another allowed scheme such
/// as `mailto:`.
pub(crate) struct LinkUrl {
    schemes: Vec<String>,
    require_scheme: bool,
    messages: LinkMessages,
}

impl LinkUrl {
    pub(crate) const fn new(schemes: Vec<String>, require_scheme: bool, messages: LinkMessages) -> Self {
        Self {
            schemes,
            require_scheme,
            messages,
        }
    }

    fn check(&self, url: &str) -> Result<(), &str> {
        let has_scheme = scheme_of(url).is_some();
        if !has_scheme && self.require_scheme {
            return Err(&self.messages.scheme_required);
        }
        let candidate = if has_scheme {
            url.to_owned()
        } else {
            format!("https://{}", url.trim_start_matches('/'))
        };
        let scheme = scheme_of(&candidate).unwrap_or_default().to_lowercase();
        if has_scheme && !self.schemes.contains(&scheme) {
            return Err(&self.messages.scheme_not_allowed);
        }
        let web = matches!(scheme.as_str(), "http" | "https");
        if web && !is_web_address(&candidate) {
            return Err(&self.messages.invalid);
        }
        Ok(())
    }
}

impl ValidationRule for LinkUrl {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let url = field.value.and_then(text).unwrap_or_default();
        let url = url.trim();
        if url.is_empty() {
            return Ok(());
        }
        self.check(url).map_err(|message| field.reject(message))
    }
}

/// The scheme a URL starts with, such as `https` or `mailto`.
fn scheme_of(url: &str) -> Option<&str> {
    let (scheme, _) = url.split_once(':')?;
    let mut characters = scheme.chars();
    let starts_with_letter = characters.next().is_some_and(|first| first.is_ascii_alphabetic());
    let rest_valid =
        characters.all(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '.' | '-'));
    (starts_with_letter && rest_valid).then_some(scheme)
}

/// Whether `url` is a well-formed `http` or `https` address whose host has a dot, such as
/// `https://example.test/docs`.
fn is_web_address(url: &str) -> bool {
    if url
        .chars()
        .any(|character| character.is_whitespace() || character.is_control())
    {
        return false;
    }
    let Some((_, rest)) = url.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host_and_port = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let (host, port) = match host_and_port.rsplit_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (host_and_port, None),
    };
    let port_valid = port.is_none_or(|port| !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()));
    let labels_valid = host.split('.').all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .chars()
                .all(|character| character.is_alphanumeric() || character == '-')
    });
    port_valid && host.contains('.') && labels_valid
}

/// A scalar as text: a string as it is, a number as written, and `true` as `1`. Lists, maps,
/// files, `false` and null have none.
fn text(value: &InputValue) -> Option<String> {
    if let Some(text) = value.as_str() {
        Some(text.to_owned())
    } else if let Some(number) = value.as_number() {
        Some(number.as_str().to_owned())
    } else if value.as_bool() == Some(true) {
        Some("1".to_owned())
    } else {
        None
    }
}

fn is_blank(value: &InputValue) -> bool {
    if value.is_null() || value.as_bool() == Some(false) {
        true
    } else if let Some(text) = value.as_str() {
        text.is_empty()
    } else if let Some(items) = value.as_array() {
        items.is_empty()
    } else if let Some(map) = value.as_object() {
        map.is_empty()
    } else {
        false
    }
}

/// The entries of a list, or the values of a map, as a form sends `rows[0][key]`.
fn entries(value: &InputValue) -> Vec<&InputValue> {
    if let Some(items) = value.as_array() {
        items.iter().collect()
    } else if let Some(map) = value.as_object() {
        map.values().collect()
    } else {
        Vec::new()
    }
}

/// The values at a path of the input where `*` matches every entry of a list or map, with
/// their paths.
fn matching<'a>(input: &'a InputObject, pattern: &str) -> Vec<(String, &'a InputValue)> {
    let mut segments = pattern.split('.');
    let Some(first) = segments.next() else {
        return Vec::new();
    };
    let mut found: Vec<(String, &InputValue)> = if first == "*" {
        input.iter().map(|(key, value)| (key.clone(), value)).collect()
    } else {
        input
            .get(first)
            .map(|value| (first.to_owned(), value))
            .into_iter()
            .collect()
    };
    for segment in segments {
        found = found
            .into_iter()
            .flat_map(|(path, value)| {
                children(value, segment)
                    .into_iter()
                    .map(move |(key, child)| (format!("{path}.{key}"), child))
            })
            .collect();
    }
    found
}

/// The entries of a list or map that `segment` names: all of them for `*`, or the one at that
/// key or position.
fn children<'a>(value: &'a InputValue, segment: &str) -> Vec<(String, &'a InputValue)> {
    if let Some(items) = value.as_array() {
        if segment == "*" {
            items
                .iter()
                .enumerate()
                .map(|(index, item)| (index.to_string(), item))
                .collect()
        } else {
            segment
                .parse::<usize>()
                .ok()
                .and_then(|index| items.get(index))
                .map(|item| (segment.to_owned(), item))
                .into_iter()
                .collect()
        }
    } else if let Some(map) = value.as_object() {
        if segment == "*" {
            map.iter().map(|(key, item)| (key.clone(), item)).collect()
        } else {
            map.get(segment)
                .map(|item| (segment.to_owned(), item))
                .into_iter()
                .collect()
        }
    } else {
        Vec::new()
    }
}

/// Whether a value counts as filled in: not missing, null, blank text or an empty list.
fn filled(value: &InputValue) -> bool {
    if value.is_null() {
        false
    } else if let Some(text) = value.as_str() {
        !text.trim().is_empty()
    } else if let Some(items) = value.as_array() {
        !items.is_empty()
    } else if let Some(map) = value.as_object() {
        !map.is_empty()
    } else {
        true
    }
}

/// A string, number or boolean as JSON.
fn scalar(value: &InputValue) -> Option<Value> {
    if let Some(text) = value.as_str() {
        Some(Value::String(text.to_owned()))
    } else if let Some(number) = value.as_number() {
        serde_json::from_str(number.as_str()).ok()
    } else {
        value.as_bool().map(Value::Bool)
    }
}

#[cfg(test)]
mod tests {
    use super::{TimeFormat, is_web_address, moment, scheme_of, seconds_of_day};

    #[test]
    fn reads_times_of_day() {
        assert_eq!(seconds_of_day("09:30"), Some(34_200));
        assert_eq!(seconds_of_day("23:59:59"), Some(86_399));
        assert_eq!(seconds_of_day("25:00"), None);
        assert!(TimeFormat::new(false).matches("10:00"));
        assert!(!TimeFormat::new(true).matches("10:00"));
        assert!(!TimeFormat::new(false).matches("9:00"));
    }

    #[test]
    fn reads_dates_and_times() {
        let midnight = moment("2026-01-01").unwrap();
        let morning = moment("2026-01-01T09:30").unwrap();

        assert!(morning > midnight);
        assert_eq!(moment("2026-01-01 09:30"), Some(morning));
        assert!(moment("2026-01-01T09:30:15").is_some());
        assert!(moment("2026-02-30").is_none());
        assert!(moment("nope").is_none());
    }

    #[test]
    fn checks_web_addresses() {
        assert!(is_web_address("https://example.test/docs"));
        assert!(is_web_address("https://user@example.test:8080/a?b#c"));
        assert!(!is_web_address("https://not a url"));
        assert!(!is_web_address("https://localhost"));
        assert_eq!(scheme_of("mailto:a@b.c"), Some("mailto"));
        assert_eq!(scheme_of("example.test/docs"), None);
    }
}
