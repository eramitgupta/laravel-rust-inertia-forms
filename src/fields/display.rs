//! Fields that only show something: headings, text, HTML, separators and callouts. They span the
//! whole row and hold no value.

use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Map, Value};

use super::{Base, Field};
use crate::icons::Icon;

/// The last number given to a display field's name.
static SEQUENCE: AtomicUsize = AtomicUsize::new(0);

/// The settings of a display field: a generated name, such as `_display_3`, spanning the row.
fn display_base() -> Base {
    let number = SEQUENCE.fetch_add(1, Ordering::Relaxed) + 1;
    let mut base = Base::new(format!("_display_{number}"));
    base.set_column_span(Some(12));
    base
}

macro_rules! display_field {
    ($type:ident) => {
        impl Field for $type {
            fn base(&self) -> &Base {
                &self.base
            }

            fn base_mut(&mut self) -> &mut Base {
                &mut self.base
            }

            fn component(&self) -> &'static str {
                stringify!($type)
            }

            fn has_value(&self) -> bool {
                false
            }

            fn props(&self) -> Map<String, Value> {
                self.display_props()
            }
        }
    };
}

/// A heading inside the form.
///
/// ```
/// use erag_inertia_forms::fields::Heading;
///
/// Heading::make("Billing details").level(3);
/// ```
#[derive(Clone, Debug)]
pub struct Heading {
    base: Base,
    text: String,
    level: u8,
}

impl Heading {
    /// A level-3 heading.
    pub fn make(text: impl Into<String>) -> Self {
        Self {
            base: display_base(),
            text: text.into(),
            level: 3,
        }
    }

    /// The text.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// The level, from 1 (`h1`) to 4 (`h4`).
    #[must_use]
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 4);
        self
    }

    fn display_props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("text".to_owned(), self.text.clone().into()),
            ("level".to_owned(), self.level.into()),
        ])
    }
}

display_field!(Heading);

/// A paragraph of plain text. The browser escapes it, so any text is safe.
///
/// ```
/// use erag_inertia_forms::fields::Text;
///
/// Text::make("Use the legal name of the company.");
/// ```
#[derive(Clone, Debug)]
pub struct Text {
    base: Base,
    text: String,
}

impl Text {
    /// A paragraph of `text`.
    pub fn make(text: impl Into<String>) -> Self {
        Self {
            base: display_base(),
            text: text.into(),
        }
    }

    /// The text.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    fn display_props(&self) -> Map<String, Value> {
        Map::from_iter([("text".to_owned(), self.text.clone().into())])
    }
}

display_field!(Text);

/// HTML you write yourself, such as a sentence with a link. The browser renders it as it is, so
/// never pass user input or other untrusted content.
///
/// ```
/// use erag_inertia_forms::fields::Html;
///
/// Html::make(r#"Read the <a href="/terms">terms</a> first."#);
/// ```
#[derive(Clone, Debug)]
pub struct Html {
    base: Base,
    html: String,
}

impl Html {
    /// A block of `html`.
    pub fn make(html: impl Into<String>) -> Self {
        Self {
            base: display_base(),
            html: html.into(),
        }
    }

    /// The HTML.
    #[must_use]
    pub fn html(mut self, html: impl Into<String>) -> Self {
        self.html = html.into();
        self
    }

    fn display_props(&self) -> Map<String, Value> {
        Map::from_iter([("html".to_owned(), self.html.clone().into())])
    }
}

display_field!(Html);

/// The space above and below a [`Separator`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spacing {
    /// No space.
    None,
    /// A little space.
    Sm,
    /// Some space.
    #[default]
    Md,
    /// A lot of space.
    Lg,
}

impl Spacing {
    /// The spacing as the browser packages read it, such as `md`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// A horizontal line between parts of a form.
///
/// ```
/// use erag_inertia_forms::fields::{Separator, Spacing};
///
/// Separator::make().spacing(Spacing::Lg);
/// ```
#[derive(Clone, Debug)]
pub struct Separator {
    base: Base,
    spacing: Spacing,
}

impl Separator {
    /// A line with medium spacing.
    #[must_use]
    pub fn make() -> Self {
        Self {
            base: display_base(),
            spacing: Spacing::Md,
        }
    }

    /// The space above and below the line.
    #[must_use]
    pub const fn spacing(mut self, spacing: Spacing) -> Self {
        self.spacing = spacing;
        self
    }

    fn display_props(&self) -> Map<String, Value> {
        Map::from_iter([("spacing".to_owned(), self.spacing.as_str().into())])
    }
}

display_field!(Separator);

/// The color and default icon of a [`Callout`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// Information, in blue.
    #[default]
    Info,
    /// Success, in green.
    Success,
    /// A warning, in amber.
    Warning,
    /// Danger, in red.
    Danger,
}

impl Tone {
    /// The tone as the browser packages read it, such as `warning`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }
}

/// A notice inside the form, with a title, an optional body and a tone.
///
/// ```
/// use erag_inertia_forms::fields::Callout;
///
/// Callout::make("Review required").body("Confirm the billing contact.").warning();
/// ```
#[derive(Clone, Debug)]
pub struct Callout {
    base: Base,
    title: String,
    body: Option<String>,
    tone: Tone,
    icon: Option<String>,
}

impl Callout {
    /// An information callout titled `title`.
    pub fn make(title: impl Into<String>) -> Self {
        Self {
            base: display_base(),
            title: title.into(),
            body: None,
            tone: Tone::Info,
            icon: None,
        }
    }

    /// The title.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Text under the title.
    #[must_use]
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// The tone.
    #[must_use]
    pub const fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// An information callout.
    #[must_use]
    pub const fn info(self) -> Self {
        self.tone(Tone::Info)
    }

    /// A success callout.
    #[must_use]
    pub const fn success(self) -> Self {
        self.tone(Tone::Success)
    }

    /// A warning callout.
    #[must_use]
    pub const fn warning(self) -> Self {
        self.tone(Tone::Warning)
    }

    /// A danger callout.
    #[must_use]
    pub const fn danger(self) -> Self {
        self.tone(Tone::Danger)
    }

    /// An icon name, such as `bell`. The tone's icon unless set.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    fn display_props(&self) -> Map<String, Value> {
        Map::from_iter([
            ("title".to_owned(), self.title.clone().into()),
            ("body".to_owned(), self.body.clone().into()),
            ("tone".to_owned(), self.tone.as_str().into()),
            ("icon".to_owned(), self.icon.clone().into()),
            ("iconSvg".to_owned(), Icon::svg(self.icon.as_deref()).into()),
        ])
    }
}

display_field!(Callout);
