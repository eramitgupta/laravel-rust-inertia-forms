//! Pickers: dates, times, colors and numbers on a slider.

use serde_json::{Map, Value, json};

use laravel::validation::Rule;

use super::{Base, Field, Num};
use crate::data;
use crate::rules::{self, Bound, DateLimit, IsDate, Numeric, TimeFormat, TimeLimit};
use crate::validation::{FieldRules, Scope};

/// A calendar for a date, a date and time, or a range of dates.
///
/// The value is a `YYYY-MM-DD` string, `YYYY-MM-DDTHH:MM` with [`with_time`](Self::with_time),
/// or `{"start": …, "end": …}` for a [`range`](Self::range). A bound date-time, such as
/// `2026-05-01T10:30:00Z`, is shown in the picker's format.
///
/// ```
/// use erag_inertia_forms::fields::DatePicker;
///
/// DatePicker::make("starts_at").with_time().min_date("2026-01-01T09:00");
/// DatePicker::make("stay").range().first_day_of_week(1);
/// ```
#[derive(Clone, Debug)]
pub struct DatePicker {
    base: Base,
    with_time: bool,
    range: bool,
    months: u8,
    first_day_of_week: u8,
    min_date: Option<String>,
    max_date: Option<String>,
}

impl DatePicker {
    /// A date picker named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            with_time: false,
            range: false,
            months: 1,
            first_day_of_week: 0,
            min_date: None,
            max_date: None,
        }
    }

    /// Picks a time as well as a date. Not for ranges.
    #[must_use]
    pub const fn with_time(mut self) -> Self {
        self.with_time = true;
        self
    }

    /// Picks a start and an end date, and shows two months.
    #[must_use]
    pub const fn range(mut self) -> Self {
        self.range = true;
        if self.months == 1 {
            self.months = 2;
        }
        self
    }

    /// How many months the calendar shows side by side: 1 or 2.
    #[must_use]
    pub fn months(mut self, months: u8) -> Self {
        self.months = months.clamp(1, 2);
        self
    }

    /// The first day of the week in the calendar, from 0 for Sunday to 6 for Saturday.
    #[must_use]
    pub fn first_day_of_week(mut self, day: u8) -> Self {
        self.first_day_of_week = day.min(6);
        self
    }

    /// The earliest date allowed, in the picker's format.
    #[must_use]
    pub fn min_date(mut self, date: impl Into<String>) -> Self {
        self.min_date = Some(date.into()).filter(|date| !date.is_empty());
        self
    }

    /// The latest date allowed, in the picker's format.
    #[must_use]
    pub fn max_date(mut self, date: impl Into<String>) -> Self {
        self.max_date = Some(date.into()).filter(|date| !date.is_empty());
        self
    }

    /// Whether the picker picks a range.
    #[must_use]
    pub const fn is_range(&self) -> bool {
        self.range
    }

    /// A bound value as the picker's text, or `None` when it's empty.
    fn input_value(&self, value: Option<&Value>) -> Option<String> {
        match value? {
            Value::Null => None,
            Value::String(text) if text.is_empty() => None,
            Value::String(text) => Some(match date_time_parts(text) {
                Some((date, time)) if self.with_time && !self.range => format!("{date}T{time}"),
                Some((date, _)) => date.to_owned(),
                None => text.clone(),
            }),
            other => Some(data::text(other)),
        }
    }
}

/// The date and the hours and minutes of a date-time such as `2026-05-01T10:30:00Z` or
/// `2026-05-01 10:30`.
fn date_time_parts(text: &str) -> Option<(&str, &str)> {
    let bytes = text.as_bytes();
    let digits =
        |range: std::ops::Range<usize>| bytes.get(range).is_some_and(|part| part.iter().all(u8::is_ascii_digit));
    let shaped = digits(0..4)
        && bytes.get(4) == Some(&b'-')
        && digits(5..7)
        && bytes.get(7) == Some(&b'-')
        && digits(8..10)
        && matches!(bytes.get(10), Some(b'T' | b' '))
        && digits(11..13)
        && bytes.get(13) == Some(&b':')
        && digits(14..16);
    shaped.then(|| (&text[..10], &text[11..16]))
}

impl DatePicker {
    /// The `date` rule and the limits of the earliest and latest date.
    fn limit_rules(&self) -> Vec<(&'static str, Rule)> {
        let mut rules = vec![("date", Rule::custom(IsDate))];
        if let Some(min) = &self.min_date {
            rules.push((
                "after_or_equal",
                Rule::custom(DateLimit::new(Bound::Date(min.clone()), true)),
            ));
        }
        if let Some(max) = &self.max_date {
            rules.push((
                "before_or_equal",
                Rule::custom(DateLimit::new(Bound::Date(max.clone()), false)),
            ));
        }
        rules
    }
}

impl Field for DatePicker {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "DatePicker"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        if !self.range {
            return scope.rules(&self.base, self.limit_rules());
        }
        let name = scope.name();
        let (start, end) = (format!("{name}.start"), format!("{name}.end"));
        let required = self.base.is_required();
        let mut rules = scope
            .rules(&self.base, [rules::array()])
            .listed(name)
            .presence(&start, required);
        for (rule_name, rule) in self.limit_rules() {
            rules = rules.rule(&start, rule_name, rule);
        }
        rules = if required {
            rules.rule(&end, "required", Rule::required())
        } else {
            rules.rule(&end, "required_with", Rule::required_with([start.clone()]))
        };
        rules = rules.nullable(&end);
        for (rule_name, rule) in self.limit_rules() {
            rules = rules.rule(&end, rule_name, rule);
        }
        rules.rule(
            &end,
            "after_or_equal",
            Rule::custom(DateLimit::new(Bound::Field(start), true)),
        )
    }

    fn empty_value(&self) -> Value {
        if self.range {
            json!({"start": "", "end": ""})
        } else {
            Value::String(String::new())
        }
    }

    fn format_value(&self, value: Value) -> Value {
        if !self.range {
            return self
                .input_value(Some(&value))
                .map_or_else(|| self.empty_value(), Value::String);
        }
        let pick = |key: &str, index: usize| match &value {
            Value::Object(map) => map
                .get(key)
                .filter(|value| !value.is_null())
                .or_else(|| map.get(&index.to_string())),
            Value::Array(list) => list.get(index),
            _ => None,
        };
        if !value.is_object() && !value.is_array() {
            return self.empty_value();
        }
        json!({
            "start": self.input_value(pick("start", 0)).unwrap_or_default(),
            "end": self.input_value(pick("end", 1)).unwrap_or_default(),
        })
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("withTime".to_owned(), (self.with_time && !self.range).into()),
            ("range".to_owned(), self.range.into()),
            ("months".to_owned(), self.months.into()),
            ("firstDayOfWeek".to_owned(), self.first_day_of_week.into()),
            ("minDate".to_owned(), self.min_date.clone().into()),
            ("maxDate".to_owned(), self.max_date.clone().into()),
        ])
    }
}

/// A time of day, as `HH:MM`, or `HH:MM:SS` [with seconds](Self::with_seconds).
///
/// ```
/// use erag_inertia_forms::fields::TimePicker;
///
/// TimePicker::make("opens_at").min_time("09:00").max_time("17:30").minute_step(15);
/// ```
#[derive(Clone, Debug)]
pub struct TimePicker {
    base: Base,
    with_seconds: bool,
    min_time: Option<String>,
    max_time: Option<String>,
    minute_step: u8,
}

impl TimePicker {
    /// A time picker named `name`, offering every fifth minute.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            with_seconds: false,
            min_time: None,
            max_time: None,
            minute_step: 5,
        }
    }

    /// Picks seconds as well.
    #[must_use]
    pub const fn with_seconds(mut self) -> Self {
        self.with_seconds = true;
        self
    }

    /// Minutes between the choices, from 1 to 30, like 15 for :00, :15, :30 and :45.
    #[must_use]
    pub fn minute_step(mut self, minutes: u8) -> Self {
        self.minute_step = minutes.clamp(1, 30);
        self
    }

    /// The earliest time allowed.
    #[must_use]
    pub fn min_time(mut self, time: impl Into<String>) -> Self {
        self.min_time = Some(time.into());
        self
    }

    /// The latest time allowed.
    #[must_use]
    pub fn max_time(mut self, time: impl Into<String>) -> Self {
        self.max_time = Some(time.into());
        self
    }
}

impl Field for TimePicker {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "TimePicker"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let mut rules = vec![("date_format", Rule::custom(TimeFormat::new(self.with_seconds)))];
        if let Some(min) = &self.min_time {
            rules.push(("after_or_equal", Rule::custom(TimeLimit::new(min, true))));
        }
        if let Some(max) = &self.max_time {
            rules.push(("before_or_equal", Rule::custom(TimeLimit::new(max, false))));
        }
        scope.rules(&self.base, rules)
    }

    fn format_value(&self, value: Value) -> Value {
        match value {
            Value::Null => self.empty_value(),
            Value::String(text) => match date_time_parts(&text) {
                Some((_, minutes)) if self.with_seconds => {
                    let seconds = text
                        .get(16..19)
                        .filter(|seconds| seconds.starts_with(':'))
                        .unwrap_or(":00");
                    Value::String(format!("{minutes}{seconds}"))
                }
                Some((_, minutes)) => Value::String(minutes.to_owned()),
                None => Value::String(text),
            },
            other => other,
        }
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("withSeconds".to_owned(), self.with_seconds.into()),
            ("minTime".to_owned(), self.min_time.clone().into()),
            ("maxTime".to_owned(), self.max_time.clone().into()),
            ("minuteStep".to_owned(), self.minute_step.into()),
        ])
    }
}

/// A color, as a `#rrggbb` hex string.
///
/// ```
/// use erag_inertia_forms::fields::ColorPicker;
///
/// ColorPicker::make("brand").swatches(["#e11d48", "#2563eb"]);
/// ```
#[derive(Clone, Debug)]
pub struct ColorPicker {
    base: Base,
    swatches: Vec<String>,
}

impl ColorPicker {
    /// A color picker named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            swatches: Vec::new(),
        }
    }

    /// Preset colors shown as quick picks.
    #[must_use]
    pub fn swatches<I: IntoIterator<Item: Into<String>>>(mut self, colors: I) -> Self {
        self.swatches = colors.into_iter().map(Into::into).collect();
        self
    }
}

impl Field for ColorPicker {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "ColorPicker"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        scope.rules(&self.base, [("regex", rules::pattern("^#[0-9a-fA-F]{6}$"))])
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([("swatches".to_owned(), self.swatches.clone().into())])
    }
}

/// A range slider for a number between a minimum and a maximum.
///
/// ```
/// use erag_inertia_forms::fields::Slider;
///
/// Slider::make("volume").min(0).max(100).step(5).suffix("%");
/// ```
#[derive(Clone, Debug)]
pub struct Slider {
    base: Base,
    min: Num,
    max: Num,
    step: Num,
    show_value: bool,
    suffix: Option<String>,
}

impl Slider {
    /// A slider named `name`, from 0 to 100 in steps of 1.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            min: Num::Int(0),
            max: Num::Int(100),
            step: Num::Int(1),
            show_value: true,
            suffix: None,
        }
    }

    /// The smallest value, which is also the starting value.
    #[must_use]
    pub fn min(mut self, min: impl Into<Num>) -> Self {
        self.min = min.into();
        self
    }

    /// The largest value.
    #[must_use]
    pub fn max(mut self, max: impl Into<Num>) -> Self {
        self.max = max.into();
        self
    }

    /// The step between values.
    #[must_use]
    pub fn step(mut self, step: impl Into<Num>) -> Self {
        self.step = step.into();
        self
    }

    /// Whether the current value is shown next to the slider. On by default.
    #[must_use]
    pub const fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// A unit shown after the value, like `%` or `px`.
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }
}

impl Field for Slider {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Slider"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        scope.rules(
            &self.base,
            [
                ("numeric", Rule::custom(Numeric)),
                ("min_value", Rule::min_value(self.min.rule_number())),
                ("max_value", Rule::max_value(self.max.rule_number())),
            ],
        )
    }

    fn empty_value(&self) -> Value {
        self.min.json()
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("min".to_owned(), self.min.json()),
            ("max".to_owned(), self.max.json()),
            ("step".to_owned(), self.step.json()),
            ("showValue".to_owned(), self.show_value.into()),
            ("suffix".to_owned(), self.suffix.clone().into()),
        ])
    }
}
