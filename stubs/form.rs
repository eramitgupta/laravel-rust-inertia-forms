use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Submit, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct DummyForm;

impl Form for DummyForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("name").required(), Submit::make("Save")]
    }

    fn settings(&self) -> Settings {
        // The route the form submits to, such as `Settings::new().route(users::store, ())`.
        Settings::new()
    }
}
