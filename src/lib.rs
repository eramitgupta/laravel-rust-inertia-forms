#![doc = include_str!("../README.md")]

mod config;
mod console;
mod data;
pub mod fields;
mod form;
mod http;
mod icons;
mod options;
pub mod prelude;
mod provider;
mod registry;
mod routes;
mod rules;
pub mod validation;
mod visibility;

pub use config::{Config, Translations};
pub use fields::{Base, Field, FieldExt, Item, Num};
pub use form::{Form, FormContext, FormInstance, Settings};
pub use icons::{Icon, InvalidIcon};
pub use options::{Choice, IntoOptions, SelectOption};
pub use provider::InertiaFormsServiceProvider;
pub use visibility::{Comparison, Condition, Op, When};
