//! The options of a remote select that match what the user typed.

use laravel::OrAbort as _;
use laravel::container::Inject;
use laravel::http::{Json, Request};
use serde_json::{Value, json};

use crate::registry::Forms;

/// A search: the form's token, the remote select's name, and what the user typed.
#[laravel::input]
#[validate(anyone)]
pub(crate) struct SearchOptions {
    #[validate(required)]
    form: String,
    #[validate(required, max_length(255))]
    field: String,
    #[validate(max_length(255))]
    search: Option<String>,
}

/// The options the field's search callback finds, as `{"options": […]}`. A token that isn't
/// valid, a form that isn't registered and a field that doesn't search get a `404`, and a form
/// that isn't authorized gets a `403`.
pub(crate) async fn store(forms: Inject<Forms>, request: Request) -> laravel::Result<Json<Value>> {
    let input: SearchOptions = request.validate().await?;
    let form = forms.find(&input.form).or_abort(404)?;
    if !form.is_authorized(&request).await? {
        return Err(laravel::abort(403));
    }
    let field = form.field(&input.field).or_abort(404)?;
    let options = field.search(input.search.unwrap_or_default()).or_abort(404)?.await?;
    Ok(Json(json!({ "options": options })))
}
