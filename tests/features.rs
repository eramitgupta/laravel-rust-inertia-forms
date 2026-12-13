//! How forms and fields behave: rendering, binding, validation, the endpoints, icons and
//! messages, one module per area.

mod common;

mod features {
    mod blocks;
    mod form_keys;
    mod form_serialization;
    mod icons;
    mod key_value;
    mod new_fields;
    mod remote_select;
    mod translations;
    mod validation;
    mod visibility;
    mod wizard;
}
