//! The forms the tests render, validate and search.

use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Checkbox, Fieldset, FileUpload, Select, Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;
use laravel::http::Request;
use laravel::validation::Rule;
use serde::Serialize;
use serde_json::Value;

use super::contacts;

/// A plan a contact can choose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Free,
    Team,
}

impl Choice for Plan {
    fn cases() -> Vec<Self> {
        vec![Self::Free, Self::Team]
    }

    fn label(&self) -> String {
        match self {
            Self::Free => "Free plan".into(),
            Self::Team => "Team plan".into(),
        }
    }
}

/// A contact form with a fieldset, a conditional field and a field nobody may see.
#[derive(Debug, Default)]
pub struct ContactForm;

impl Form for ContactForm {
    const KEY: &str = "contact";

    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("name").required().max_length(50),
            TextInput::make("email").email().required(),
            Fieldset::make("Preferences").columns(2).fields(fields![
                Select::make("contact_method")
                    .options([("email", "Email"), ("phone", "Phone")])
                    .default("email"),
                TextInput::make("phone")
                    .required()
                    .visible_when("contact_method", "phone"),
                Select::make("plan").options(Plan::options()),
                Checkbox::make("terms").label("I agree").rule(Rule::accepted()),
            ]),
            TextInput::make("salary").number().authorized_when(false),
            Submit::make("Send"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().route(contacts::store, ())
    }
}

/// An author in [`AUTHORS`].
#[derive(Debug)]
pub struct Author {
    pub id: u32,
    pub name: &'static str,
    pub email: &'static str,
}

/// The authors the remote selects search.
pub const AUTHORS: [Author; 3] = [
    Author {
        id: 1,
        name: "Avery Stone",
        email: "avery@example.test",
    },
    Author {
        id: 2,
        name: "Rowan Example",
        email: "rowan@example.test",
    },
    Author {
        id: 3,
        name: "Morgan Vale",
        email: "morgan@example.test",
    },
];

fn author_option(author: &Author) -> SelectOption {
    SelectOption::new(author.id, author.name).description(author.email)
}

/// A form with remote selects that search [`AUTHORS`].
#[derive(Debug, Default)]
pub struct AuthorForm;

impl Form for AuthorForm {
    const KEY: &str = "author";

    fn fields(&self) -> Vec<Item> {
        fields![
            Select::make("author_id")
                .label("Author")
                .required()
                .search_using(|search: String| async move {
                    let search = search.to_lowercase();
                    AUTHORS
                        .iter()
                        .filter(|author| search.is_empty() || author.name.to_lowercase().contains(&search))
                        .map(author_option)
                        .collect::<Vec<_>>()
                })
                .selected_options_using(|ids: Vec<Value>| async move {
                    let ids: Vec<String> = ids.iter().map(id_text).collect();
                    AUTHORS
                        .iter()
                        .filter(|author| ids.contains(&author.id.to_string()))
                        .map(author_option)
                        .collect::<Vec<_>>()
                }),
            Select::make("reviewers")
                .multiple()
                .search_using(|_search: String| async { Vec::<SelectOption>::new() }),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/articles")
    }
}

/// [`AuthorForm`] for a request that may not use it.
#[derive(Debug, Default)]
pub struct ForbiddenAuthorForm;

impl Form for ForbiddenAuthorForm {
    const KEY: &str = "forbidden-author";

    fn fields(&self) -> Vec<Item> {
        AuthorForm.fields()
    }

    fn settings(&self) -> Settings {
        AuthorForm.settings()
    }

    async fn authorize(&self, _request: &Request) -> laravel::Result<bool> {
        Ok(false)
    }
}

fn id_text(id: &Value) -> String {
    match id {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// A three-step wizard with a file upload and a step that shows only for companies.
#[derive(Debug, Default)]
pub struct OnboardingForm;

impl Form for OnboardingForm {
    const KEY: &str = "onboarding";

    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Account")
                .description("Create your login")
                .icon("user")
                .fields(fields![
                    TextInput::make("name").required(),
                    TextInput::make("email").email().required(),
                ]),
            Fieldset::make("Profile").icon("briefcase").fields(fields![
                TextInput::make("company").required(),
                FileUpload::make("logo").image().required(),
            ]),
            Fieldset::make("About you")
                .visible_when("company", Op::NotEmpty)
                .fields(fields![Textarea::make("bio").max_length(20)]),
            Submit::make("Finish"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/onboarding").wizard(true)
    }
}
