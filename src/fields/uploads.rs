//! Fields that send files.

use serde_json::{Map, Value, json};

use laravel::validation::Rule;

use super::{Base, Field, count};
use crate::config::fill;
use crate::data;
use crate::rules::{self, HasContent};
use crate::validation::{FieldRules, Scope};

/// A file input, for one file or [several](Self::multiple). A form with a file input is sent as
/// `multipart/form-data`.
///
/// ```
/// use erag_inertia_forms::fields::FileUpload;
///
/// FileUpload::make("avatar").image().max_size(1024);
/// FileUpload::make("documents").multiple().accept(["pdf", "docx"]).max_files(3);
/// ```
#[derive(Clone, Debug)]
pub struct FileUpload {
    base: Base,
    multiple: bool,
    image: bool,
    accept: Vec<String>,
    max_size: Option<u32>,
    max_files: Option<u32>,
}

impl FileUpload {
    /// A file input named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            multiple: false,
            image: false,
            accept: Vec::new(),
            max_size: None,
            max_files: None,
        }
    }

    /// Accepts several files. The value is a list.
    #[must_use]
    pub const fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// Accepts only images, and shows previews.
    #[must_use]
    pub const fn image(mut self) -> Self {
        self.image = true;
        self
    }

    /// The file extensions allowed, like `["pdf", "docx"]`. A leading dot is ignored.
    #[must_use]
    pub fn accept<I: IntoIterator<Item: AsRef<str>>>(mut self, extensions: I) -> Self {
        self.accept = extensions
            .into_iter()
            .map(|extension| extension.as_ref().trim_start_matches('.').to_owned())
            .collect();
        self
    }

    /// The largest file allowed, in kilobytes.
    #[must_use]
    pub const fn max_size(mut self, kilobytes: u32) -> Self {
        self.max_size = Some(kilobytes);
        self
    }

    /// The most files allowed, for a [`multiple`](Self::multiple) input.
    #[must_use]
    pub const fn max_files(mut self, count: u32) -> Self {
        self.max_files = Some(count);
        self
    }
}

/// The rules of one uploaded file: any file or an image, of the accepted extensions, up to a
/// size in kilobytes.
fn file_rules(image: bool, accept: &[String], max_size: Option<u32>) -> Vec<(&'static str, Rule)> {
    let mut rules = vec![if image {
        ("image", Rule::image())
    } else {
        ("file", Rule::file())
    }];
    if !accept.is_empty() {
        rules.push(("extensions", Rule::extensions(accept.iter().cloned())));
    }
    if let Some(max) = max_size {
        rules.push(("max_kilobytes", Rule::max_kilobytes(count(max))));
    }
    rules
}

impl Field for FileUpload {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "FileUpload"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let files = file_rules(self.image, &self.accept, self.max_size);
        if !self.multiple {
            return scope.rules(&self.base, files);
        }
        let name = scope.name();
        let mut type_rules = vec![rules::array()];
        if let Some(max) = self.max_files {
            type_rules.push(("max_items", Rule::max_items(count(max))));
        }
        let mut rules = scope.rules(&self.base, type_rules).listed(name);
        for (rule_name, rule) in files {
            rules = rules.each(name, rule_name, rule);
        }
        rules
    }

    fn has_files(&self) -> bool {
        true
    }

    fn empty_value(&self) -> Value {
        if self.multiple {
            Value::Array(Vec::new())
        } else {
            Value::Null
        }
    }

    fn format_value(&self, _value: Value) -> Value {
        self.empty_value()
    }

    fn props(&self) -> Map<String, Value> {
        let accept = if self.accept.is_empty() {
            self.image.then(|| "image/*".to_owned())
        } else {
            Some(
                self.accept
                    .iter()
                    .map(|extension| format!(".{extension}"))
                    .collect::<Vec<_>>()
                    .join(","),
            )
        };
        Map::from_iter([
            ("multiple".to_owned(), self.multiple.into()),
            ("image".to_owned(), self.image.into()),
            ("accept".to_owned(), accept.into()),
            ("maxSize".to_owned(), self.max_size.into()),
            ("maxFiles".to_owned(), self.max_files.into()),
        ])
    }
}

/// A chat-style message box: it grows as the user types, Enter sends the form, Shift+Enter adds
/// a line, and files can be [attached](Self::attachments).
///
/// The value is `{"message": …, "attachments": [files…]}`.
///
/// ```
/// use erag_inertia_forms::fields::Composer;
/// use erag_inertia_forms::prelude::*;
///
/// Composer::make("reply").required().accept(["pdf", "png"]).max_files(2).quick_replies(["Thanks!"]);
/// ```
#[derive(Clone, Debug)]
pub struct Composer {
    base: Base,
    attachments: bool,
    accept: Vec<String>,
    max_files: Option<u32>,
    max_size: Option<u32>,
    max_length: Option<u32>,
    submit_on_enter: bool,
    send_label: Option<String>,
    rows: u32,
    quick_replies: Vec<String>,
}

impl Composer {
    /// A message box named `name`, one line high, sending with Enter.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            attachments: false,
            accept: Vec::new(),
            max_files: Some(5),
            max_size: None,
            max_length: None,
            submit_on_enter: true,
            send_label: None,
            rows: 1,
            quick_replies: Vec::new(),
        }
    }

    /// Lets the user attach files with the paperclip button.
    #[must_use]
    pub const fn attachments(mut self) -> Self {
        self.attachments = true;
        self
    }

    /// The file extensions allowed for attachments, like `["pdf", "png"]`. Turns attachments on.
    /// Case and leading dots are ignored, and an entry may list several, like `"pdf, .png"`.
    #[must_use]
    pub fn accept<I: IntoIterator<Item: AsRef<str>>>(mut self, extensions: I) -> Self {
        self.accept = extensions
            .into_iter()
            .flat_map(|extensions| {
                extensions
                    .as_ref()
                    .split(',')
                    .map(|extension| extension.trim().to_lowercase().trim_start_matches('.').to_owned())
                    .collect::<Vec<_>>()
            })
            .collect();
        self.attachments()
    }

    /// The most attachments allowed, or `None` for no limit. 5 unless set.
    #[must_use]
    pub fn max_files(mut self, count: impl Into<Option<u32>>) -> Self {
        self.max_files = count.into();
        self
    }

    /// The largest attachment allowed, in kilobytes.
    #[must_use]
    pub const fn max_size(mut self, kilobytes: u32) -> Self {
        self.max_size = Some(kilobytes);
        self
    }

    /// The most characters the message may have.
    #[must_use]
    pub const fn max_length(mut self, characters: u32) -> Self {
        self.max_length = Some(characters);
        self
    }

    /// Whether Enter sends the form, with Shift+Enter for a new line. On by default.
    #[must_use]
    pub const fn submit_on_enter(mut self, submit: bool) -> Self {
        self.submit_on_enter = submit;
        self
    }

    /// The text of the send button. The browser package shows "Send" unless set.
    #[must_use]
    pub fn send_label(mut self, label: impl Into<String>) -> Self {
        self.send_label = Some(label.into());
        self
    }

    /// The starting height in lines. The box grows as the user types.
    #[must_use]
    pub fn rows(mut self, rows: u32) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Ready-made replies shown as chips. Clicking one fills in the message.
    #[must_use]
    pub fn quick_replies<I: IntoIterator<Item: ToString>>(mut self, replies: I) -> Self {
        self.quick_replies = replies.into_iter().map(|reply| reply.to_string()).collect();
        self
    }
}

impl Field for Composer {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Composer"
    }

    fn validation(&self, scope: &Scope<'_>) -> FieldRules {
        let texts = scope.translations();
        let (name, label) = (scope.name(), scope.label());
        let mut type_rules = vec![rules::array_with_keys(&["message", "attachments"])];
        if self.base.is_required() {
            type_rules.push((
                "has_content",
                Rule::custom(HasContent::new(texts.composer_required.clone())),
            ));
        }
        let (message, attachments) = (format!("{name}.message"), format!("{name}.attachments"));
        let mut rules = scope
            .rules(&self.base, type_rules)
            .nullable(&message)
            .rule(&message, "string", Rule::string())
            .label(&message, label)
            .label(
                &attachments,
                fill(&texts.composer_attachments_attribute, &[("label", label)]),
            )
            .label(
                format!("{attachments}.*"),
                fill(&texts.composer_attachment_attribute, &[("label", label)]),
            );
        if let Some(max) = self.max_length {
            rules = rules.rule(&message, "max_length", Rule::max_length(count(max)));
        }
        if !self.attachments {
            return rules.rule(&attachments, "prohibited", Rule::prohibited());
        }
        rules = rules.nullable(&attachments).array(&attachments);
        if let Some(max) = self.max_files {
            rules = rules.rule(&attachments, "max_items", Rule::max_items(count(max)));
        }
        for (rule_name, rule) in file_rules(false, &self.accept, self.max_size) {
            rules = rules.each(&attachments, rule_name, rule);
        }
        rules
    }

    fn dehydrate(&self, value: Value) -> Value {
        let message = value.get("message").map_or_default(data::text);
        let attachments = value.get("attachments").cloned().unwrap_or_default();
        json!({
            "message": message.trim(),
            "attachments": data::list(attachments),
        })
    }

    fn has_files(&self) -> bool {
        self.attachments
    }

    fn empty_value(&self) -> Value {
        json!({"message": "", "attachments": []})
    }

    fn format_value(&self, value: Value) -> Value {
        let message = match &value {
            Value::Object(map) => map.get("message").map_or_default(data::text),
            Value::Array(_) => String::new(),
            other => data::text(other),
        };
        json!({"message": message, "attachments": []})
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("attachments".to_owned(), self.attachments.into()),
            ("accept".to_owned(), self.accept.clone().into()),
            ("maxFiles".to_owned(), self.max_files.into()),
            ("maxSize".to_owned(), self.max_size.into()),
            ("maxLength".to_owned(), self.max_length.into()),
            ("submitOnEnter".to_owned(), self.submit_on_enter.into()),
            ("sendLabel".to_owned(), self.send_label.clone().into()),
            ("rows".to_owned(), self.rows.into()),
            ("quickReplies".to_owned(), self.quick_replies.clone().into()),
        ])
    }
}
