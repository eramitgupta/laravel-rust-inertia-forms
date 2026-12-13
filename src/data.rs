//! Form data: the values at dotted names like `address.city`, and how values read as text,
//! numbers and booleans.

use serde_json::{Map, Number, Value};

/// The text of a value: strings as they are, numbers in their shortest form, `true` as `1`,
/// `false` and `null` as an empty string, and lists and maps as JSON.
pub(crate) fn text(value: &Value) -> String {
    match value {
        Value::Null | Value::Bool(false) => String::new(),
        Value::Bool(true) => "1".to_owned(),
        Value::Number(number) => number_text(number),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// A number in its shortest form, so `2.0` reads `2` and `0.5` reads `0.5`.
pub(crate) fn number_text(number: &Number) -> String {
    if let Some(integer) = number.as_i64() {
        integer.to_string()
    } else if let Some(integer) = number.as_u64() {
        integer.to_string()
    } else {
        number.as_f64().unwrap_or_default().to_string()
    }
}

/// Whether a value counts as "on": everything except `null`, `false`, `0`, `0.0`, `""`, `"0"` and
/// an empty list or map.
pub(crate) fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(number) => number.as_f64().is_some_and(|number| number != 0.0),
        Value::String(text) => !text.is_empty() && text != "0",
        Value::Array(list) => !list.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

/// The number a value holds: a JSON number, or a string such as `"18"`, `" 2.5"` or `"1e3"`.
pub(crate) fn numeric(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => {
            let text = text.trim_matches([' ', '\t', '\n', '\r', '\u{0b}', '\u{0c}']);
            let digits = text.trim_start_matches(['+', '-']);
            let plain = !digits.is_empty()
                && digits
                    .chars()
                    .all(|character| character.is_ascii_digit() || matches!(character, '.' | 'e' | 'E' | '+' | '-'))
                && digits.chars().any(|character| character.is_ascii_digit());
            if plain {
                text.parse::<f64>().ok().filter(|number| number.is_finite())
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Whether a value is empty: `null`, `""`, or an empty list or map.
pub(crate) fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.is_empty(),
        Value::Array(list) => list.is_empty(),
        Value::Object(map) => map.is_empty(),
        _ => false,
    }
}

/// A list of values: a list as it is, `null` as an empty list, a map's values in order, and any
/// other value as a list of that one value.
pub(crate) fn list(value: Value) -> Vec<Value> {
    match value {
        Value::Null => Vec::new(),
        Value::Array(list) => list,
        Value::Object(map) => map.into_iter().map(|(_, value)| value).collect(),
        other => vec![other],
    }
}

/// A map as JSON, or `[]` when it's empty, which is how the browser packages expect an empty
/// set of values.
pub(crate) fn map_or_empty_list(map: Map<String, Value>) -> Value {
    if map.is_empty() {
        Value::Array(Vec::new())
    } else {
        Value::Object(map)
    }
}

/// The value with every map whose keys are `0`, `1`, … in order turned into a list, as a form
/// sends `tags[0]` and `tags[1]`.
pub(crate) fn lists(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let is_list = !map.is_empty() && map.keys().enumerate().all(|(index, key)| *key == index.to_string());
            if is_list {
                Value::Array(map.into_iter().map(|(_, value)| lists(value)).collect())
            } else {
                Value::Object(map.into_iter().map(|(key, value)| (key, lists(value))).collect())
            }
        }
        Value::Array(items) => Value::Array(items.into_iter().map(lists).collect()),
        other => other,
    }
}

/// The value at a dotted name in a map, such as `address.city`.
pub(crate) fn get_in<'a>(map: &'a Map<String, Value>, name: &str) -> Option<&'a Value> {
    map.get(name).or_else(|| {
        let (first, rest) = name.split_once('.')?;
        get(map.get(first)?, rest)
    })
}

/// The value at a dotted name, such as `address.city` or `items.0.name`.
pub(crate) fn get<'a>(data: &'a Value, name: &str) -> Option<&'a Value> {
    if let Value::Object(map) = data
        && let Some(value) = map.get(name)
    {
        return Some(value);
    }
    let mut current = data;
    for segment in name.split('.') {
        current = match current {
            Value::Object(map) => map.get(segment)?,
            Value::Array(list) => list.get(segment.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current)
}

/// Sets the value at a dotted name, creating the maps on the way.
pub(crate) fn set(data: &mut Map<String, Value>, name: &str, value: Value) {
    match name.split_once('.') {
        None => {
            data.insert(name.to_owned(), value);
        }
        Some((first, rest)) => {
            let child = data
                .entry(first.to_owned())
                .or_insert_with(|| Value::Object(Map::new()));
            set_in(child, rest, value);
        }
    }
}

fn set_in(target: &mut Value, name: &str, value: Value) {
    if let Value::Array(list) = target
        && let Some(index) = name.split('.').next().and_then(|segment| segment.parse::<usize>().ok())
        && index <= list.len()
    {
        let rest = name.split_once('.').map(|(_, rest)| rest);
        if index == list.len() {
            list.push(Value::Object(Map::new()));
        }
        match rest {
            None => list[index] = value,
            Some(rest) => set_in(&mut list[index], rest, value),
        }
        return;
    }
    if !target.is_object() {
        *target = Value::Object(Map::new());
    }
    if let Value::Object(map) = target {
        set(map, name, value);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn text_reads_values_like_the_browser_sends_them() {
        assert_eq!(text(&json!(null)), "");
        assert_eq!(text(&json!(true)), "1");
        assert_eq!(text(&json!(2.0)), "2");
        assert_eq!(text(&json!(0.5)), "0.5");
        assert_eq!(text(&json!(["a"])), r#"["a"]"#);
    }

    #[test]
    fn numbers_are_read_from_numeric_strings() {
        assert_eq!(numeric(&json!("18")), Some(18.0));
        assert_eq!(numeric(&json!(" 2.5")), Some(2.5));
        assert_eq!(numeric(&json!("1e3")), Some(1000.0));
        assert_eq!(numeric(&json!("abc")), None);
        assert_eq!(numeric(&json!("inf")), None);
        assert_eq!(numeric(&json!(true)), None);
    }

    #[test]
    fn dotted_names_read_and_write_nested_values() {
        let mut data = Map::new();
        set(&mut data, "address.city", json!("Delhi"));
        set(&mut data, "name", json!("Amit"));
        let data = Value::Object(data);
        assert_eq!(data, json!({"address": {"city": "Delhi"}, "name": "Amit"}));
        assert_eq!(get(&data, "address.city"), Some(&json!("Delhi")));
        assert_eq!(get(&data, "address.zip"), None);

        let mut rows = json!({"items": [{"name": "a"}]});
        if let Value::Object(map) = &mut rows {
            set(map, "items.0.name", json!("b"));
        }
        assert_eq!(rows, json!({"items": [{"name": "b"}]}));
    }
}
