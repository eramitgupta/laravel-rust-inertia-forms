//! The submit button.

use serde_json::{Map, Value, json};

use super::{Base, Field};
use crate::icons::Icon;

/// The look of a [`Submit`] button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    /// The main action, filled with the accent color.
    #[default]
    Primary,
    /// A secondary action.
    Secondary,
    /// A destructive action, in red.
    Danger,
    /// An outlined button.
    Outline,
    /// A button without a background.
    Ghost,
    /// A button that looks like a link.
    Link,
}

impl Variant {
    /// The variant as the browser packages read it, such as `primary`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Danger => "danger",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Link => "link",
        }
    }
}

/// The size of a [`Submit`] button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    /// Small.
    Sm,
    /// Medium.
    #[default]
    Md,
    /// Large.
    Lg,
}

impl Size {
    /// The size as the browser packages read it, such as `md`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Which side of a [`Submit`] button's text its icon is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconPosition {
    /// Before the text.
    #[default]
    Left,
    /// After the text.
    Right,
}

impl IconPosition {
    /// The position as the browser packages read it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// The submit button. `Submit::make("Save")` sets its text.
///
/// A form can have several, each sending its own [`intent`](Self::intent), such as "Save draft"
/// and "Publish".
///
/// ```
/// use erag_inertia_forms::fields::Submit;
///
/// Submit::make("Publish").processing_label("Publishing…").icon("rocket").intent("publish");
/// Submit::make("Save draft").secondary().intent("draft");
/// ```
#[derive(Clone, Debug)]
pub struct Submit {
    base: Base,
    processing_label: Option<String>,
    variant: Variant,
    size: Size,
    full_width: bool,
    icon: Option<String>,
    icon_position: IconPosition,
    intent: Option<(String, String)>,
    disable_until_dirty: bool,
}

impl Submit {
    /// A button with the text `label`.
    pub fn make(label: impl Into<String>) -> Self {
        Self {
            base: Base::new(label),
            processing_label: None,
            variant: Variant::Primary,
            size: Size::Md,
            full_width: false,
            icon: None,
            icon_position: IconPosition::Left,
            intent: None,
            disable_until_dirty: false,
        }
    }

    /// The text while the form is being sent.
    #[must_use]
    pub fn processing_label(mut self, label: impl Into<String>) -> Self {
        self.processing_label = Some(label.into());
        self
    }

    /// The look of the button.
    #[must_use]
    pub const fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// The main action. The default.
    #[must_use]
    pub const fn primary(self) -> Self {
        self.variant(Variant::Primary)
    }

    /// A secondary action.
    #[must_use]
    pub const fn secondary(self) -> Self {
        self.variant(Variant::Secondary)
    }

    /// A destructive action.
    #[must_use]
    pub const fn danger(self) -> Self {
        self.variant(Variant::Danger)
    }

    /// An outlined button.
    #[must_use]
    pub const fn outline(self) -> Self {
        self.variant(Variant::Outline)
    }

    /// A button without a background.
    #[must_use]
    pub const fn ghost(self) -> Self {
        self.variant(Variant::Ghost)
    }

    /// A button that looks like a link.
    #[must_use]
    pub const fn link(self) -> Self {
        self.variant(Variant::Link)
    }

    /// The size of the button.
    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// A small button.
    #[must_use]
    pub const fn small(self) -> Self {
        self.size(Size::Sm)
    }

    /// A large button.
    #[must_use]
    pub const fn large(self) -> Self {
        self.size(Size::Lg)
    }

    /// Stretches the button across its container.
    #[must_use]
    pub const fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// An icon name, such as `send`, `arrowRight` or `rocket`.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Which side of the text the icon is on. Left unless set.
    #[must_use]
    pub const fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// Sends `intent` with this value when this button is clicked, so a form can have several
    /// actions. Only the intents of the form's buttons are valid.
    #[must_use]
    pub fn intent(self, value: impl Into<String>) -> Self {
        self.intent_with_key("intent", value)
    }

    /// Sends `key` with this value when this button is clicked.
    #[must_use]
    pub fn intent_with_key(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.intent = Some((key.into(), value.into()));
        self
    }

    /// Keeps the button disabled until the user changes a value, such as a "Save changes" button
    /// on an edit form.
    #[must_use]
    pub const fn disable_until_dirty(mut self) -> Self {
        self.disable_until_dirty = true;
        self
    }
}

impl Field for Submit {
    fn base(&self) -> &Base {
        &self.base
    }

    fn base_mut(&mut self) -> &mut Base {
        &mut self.base
    }

    fn component(&self) -> &'static str {
        "Submit"
    }

    fn has_value(&self) -> bool {
        false
    }

    fn default_label(&self) -> String {
        self.base.name().to_owned()
    }

    fn is_submit(&self) -> bool {
        true
    }

    fn intent(&self) -> Option<(String, String)> {
        self.intent.clone()
    }

    fn props(&self) -> Map<String, Value> {
        let intent = self
            .intent
            .as_ref()
            .map_or(Value::Null, |(key, value)| json!({"key": key, "value": value}));
        Map::from_iter([
            ("processingLabel".to_owned(), self.processing_label.clone().into()),
            ("variant".to_owned(), self.variant.as_str().into()),
            ("size".to_owned(), self.size.as_str().into()),
            ("fullWidth".to_owned(), self.full_width.into()),
            ("icon".to_owned(), self.icon.clone().into()),
            ("iconPosition".to_owned(), self.icon_position.as_str().into()),
            ("iconSvg".to_owned(), Icon::svg(self.icon.as_deref()).into()),
            ("intent".to_owned(), intent),
            ("disableUntilDirty".to_owned(), self.disable_until_dirty.into()),
        ])
    }
}
