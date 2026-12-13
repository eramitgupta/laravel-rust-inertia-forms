//! The check of one wizard step before the user moves on.

use laravel::OrAbort as _;
use laravel::container::Inject;
use laravel::http::{Request, StatusCode};
use serde_json::{Map, Value};

use crate::registry::Forms;
use crate::rules::IsArray;

/// A step check: the form's token, the step from 0, and the values filled in so far.
#[laravel::input]
#[validate(anyone)]
pub(crate) struct StepCheck {
    #[validate(required)]
    form: String,
    #[validate(required, min_value(0))]
    step: i64,
    #[validate(IsArray::any())]
    data: Option<Value>,
}

/// The values of a step check, from a map or a list.
fn values(data: Option<Value>) -> Map<String, Value> {
    match data {
        Some(Value::Object(map)) => map,
        Some(Value::Array(items)) => items
            .into_iter()
            .enumerate()
            .map(|(index, value)| (index.to_string(), value))
            .collect(),
        _ => Map::new(),
    }
}

/// A `204` when the step's fields are valid, or a `422` with their errors. A token that isn't
/// valid, a form that isn't registered and a form that isn't a wizard get a `404`, and a form
/// that isn't authorized gets a `403`.
pub(crate) async fn store(forms: Inject<Forms>, request: Request) -> laravel::Result<StatusCode> {
    let input: StepCheck = request.validate().await?;
    let form = forms.find(&input.form).filter(|form| form.is_wizard()).or_abort(404)?;
    if !form.is_authorized(&request).await? {
        return Err(laravel::abort(403));
    }
    let step = usize::try_from(input.step).unwrap_or(usize::MAX);
    form.validate_step(step, values(input.data)).await?;
    Ok(StatusCode::NO_CONTENT)
}
