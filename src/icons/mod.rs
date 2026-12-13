//! Icon names for fieldsets, submit buttons and callouts.

use std::fmt;
use std::sync::{PoisonError, RwLock};

use laravel::str::Str;
use serde_json::Value;

use self::set::SET;
use crate::config::Config;

mod set;

/// Icons added with [`Icon::register`], in the order they were first added.
static REGISTERED: RwLock<Vec<(String, String)>> = RwLock::new(Vec::new());

/// The icon names that `icon()` accepts, and the SVG markup sent for them.
///
/// The browser packages draw the [built-in](Self::BUILT_IN) icons themselves. Every other icon,
/// from the package's set of 170 icons or added by your application, is sent with the form as
/// SVG markup, so it adds nothing to the JavaScript bundle.
///
/// Names are case- and separator-insensitive: `map-pin`, `map_pin` and `MapPin` all mean `mapPin`.
#[derive(Debug)]
pub struct Icon;

impl Icon {
    /// The icons the browser packages draw themselves.
    pub const BUILT_IN: [&str; 40] = [
        "x",
        "chevronDown",
        "chevronUp",
        "chevronLeft",
        "chevronRight",
        "chevronsLeft",
        "chevronsRight",
        "check",
        "calendar",
        "clock",
        "grip",
        "upload",
        "plus",
        "trash",
        "eyedropper",
        "copy",
        "composerPaperclip",
        "composerFile",
        "composerSend",
        "circleInfo",
        "circleCheck",
        "triangleAlert",
        "circleX",
        "linkChain",
        "slugRegenerate",
        "send",
        "arrowRight",
        "arrowLeft",
        "save",
        "user",
        "briefcase",
        "shield",
        "mail",
        "lock",
        "mapPin",
        "creditCard",
        "sliders",
        "fileText",
        "home",
        "flag",
    ];

    /// Adds an icon, or replaces one, for every form.
    ///
    /// `svg` is the inside of a 24×24 stroke icon (`<path d="…"/>…`), a bare path `d` value, or a
    /// whole `<svg>` element, whose inner markup is used. To add icons in configuration instead,
    /// set [`Config::icons`].
    ///
    /// ```
    /// use erag_inertia_forms::Icon;
    ///
    /// Icon::register("bolt", r#"<path d="M13 2 4 14h7l-1 8 9-12h-7z"/>"#)?;
    /// # Ok::<(), erag_inertia_forms::InvalidIcon>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Fails when the markup holds a script, an event handler or an external reference.
    pub fn register(name: &str, svg: &str) -> Result<(), InvalidIcon> {
        let markup = markup(svg)?;
        let key = normalize(name);
        let mut registered = REGISTERED.write().unwrap_or_else(PoisonError::into_inner);
        match registered.iter_mut().find(|(name, _)| *name == key) {
            Some(entry) => entry.1 = markup,
            None => registered.push((key, markup)),
        }
        Ok(())
    }

    /// The SVG markup sent for an icon name, or `None` when the browser packages draw the icon
    /// themselves, the name is unknown, or it's an icon of [`Config::icons`] whose markup isn't
    /// plain SVG shapes. A form using such an icon fails to render instead.
    #[must_use]
    pub fn svg(name: Option<&str>) -> Option<String> {
        let name = name.filter(|name| !name.trim().is_empty())?;
        let key = normalize(name);
        let registered = REGISTERED.read().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, markup)) = registered.iter().find(|(name, _)| *name == key) {
            return Some(markup.clone());
        }
        drop(registered);
        if let Some(markup) = configured()
            .into_iter()
            .find_map(|(name, svg)| (normalize(&name) == key).then_some(svg))
        {
            return markup.ok();
        }
        if Self::BUILT_IN.contains(&key.as_str()) {
            return None;
        }
        SET.iter()
            .find(|(name, ..)| *name == key)
            .map(|(_, _, path)| path_markup(path))
    }

    /// Whether `icon(name)` shows an icon.
    #[must_use]
    pub fn exists(name: &str) -> bool {
        Self::BUILT_IN.contains(&normalize(name).as_str()) || Self::svg(Some(name)).is_some()
    }

    /// Every icon name that `icon()` accepts: the built-in icons, the set, then the configured and
    /// registered icons.
    #[must_use]
    pub fn names() -> Vec<String> {
        let mut names: Vec<String> = Self::BUILT_IN.iter().map(|name| (*name).to_owned()).collect();
        let set = SET.iter().map(|(name, ..)| (*name).to_owned());
        let configured = configured().into_iter().map(|(name, _)| normalize(&name));
        let registered: Vec<String> = REGISTERED
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        for name in set.chain(configured).chain(registered) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }

    /// The icon set as `(name, path)` pairs, where `path` is the `d` value of the icon's
    /// `<path>`.
    pub fn set() -> impl Iterator<Item = (&'static str, &'static str)> {
        SET.iter().map(|(name, _, path)| (*name, *path))
    }

    /// The names of the icon set by category, such as `People` or `Commerce`.
    #[must_use]
    pub fn grouped() -> Vec<(&'static str, Vec<&'static str>)> {
        let mut groups: Vec<(&'static str, Vec<&'static str>)> = Vec::new();
        for (name, category, _) in SET {
            match groups.last_mut() {
                Some((current, names)) if current == category => names.push(name),
                _ => groups.push((category, vec![name])),
            }
        }
        groups
    }

    /// Forgets the icons added with [`register`](Self::register).
    pub fn flush_registered() {
        REGISTERED.write().unwrap_or_else(PoisonError::into_inner).clear();
    }
}

/// An icon whose SVG markup holds a script, an event handler or an external reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidIcon;

impl fmt::Display for InvalidIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Icons may only contain plain SVG shapes, without scripts, event handlers or external references.")
    }
}

impl std::error::Error for InvalidIcon {}

/// Fails when a fieldset, submit button or callout in `schema` uses an icon of [`Config::icons`]
/// whose markup holds a script, an event handler or an external reference. A registered icon of
/// the same name is used instead, and [`Icon::register`] has already checked it.
pub(crate) fn check_used(schema: &Value) -> Result<(), InvalidIcon> {
    match schema {
        Value::Object(map) => {
            if map.contains_key("iconSvg")
                && let Some(Value::String(name)) = map.get("icon")
            {
                check_configured(name)?;
            }
            map.values().try_for_each(check_used)
        }
        Value::Array(items) => items.iter().try_for_each(check_used),
        _ => Ok(()),
    }
}

fn check_configured(name: &str) -> Result<(), InvalidIcon> {
    let key = normalize(name);
    let registered = REGISTERED.read().unwrap_or_else(PoisonError::into_inner);
    if registered.iter().any(|(name, _)| *name == key) {
        return Ok(());
    }
    drop(registered);
    configured()
        .into_iter()
        .find(|(name, _)| normalize(name) == key)
        .map_or(Ok(()), |(_, markup)| markup.map(drop))
}

/// The icons of [`Config::icons`] with their markup, when the application runs.
fn configured() -> Vec<(String, Result<String, InvalidIcon>)> {
    if laravel::context::Context::current().is_none() {
        return Vec::new();
    }
    laravel::config().get::<Config>().map_or_default(|config| {
        config
            .icons
            .iter()
            .map(|(name, svg)| (name.clone(), markup(svg)))
            .collect()
    })
}

/// `map-pin`, `map_pin` and `MapPin` all become `mapPin`.
fn normalize(name: &str) -> String {
    name.trim().camel()
}

fn path_markup(path: &str) -> String {
    format!(r#"<path d="{}"/>"#, escape(path))
}

/// The markup of an icon: a path for a bare `d` value, the inside of an `<svg>` element, or the
/// markup as it is.
fn markup(svg: &str) -> Result<String, InvalidIcon> {
    let svg = svg.trim();
    if !svg.contains('<') {
        return Ok(path_markup(svg));
    }
    let svg = inner_svg(svg).unwrap_or(svg);
    if unsafe_markup(svg) {
        Err(InvalidIcon)
    } else {
        Ok(svg.to_owned())
    }
}

/// The markup inside a whole `<svg …>…</svg>` element.
fn inner_svg(svg: &str) -> Option<&str> {
    let lower = svg.to_ascii_lowercase();
    let after_tag = lower.strip_prefix("<svg")?;
    if after_tag.starts_with(|character: char| character.is_alphanumeric() || character == '_') {
        return None;
    }
    let start = lower.find('>')? + 1;
    let end = lower.strip_suffix("</svg>")?.len();
    (start <= end).then(|| svg[start..end].trim())
}

/// Whether markup holds a `<script>`, `<foreignObject>`, `<iframe>`, `<image>` or `<use>` element,
/// an `on…=` event handler, or a `javascript:` URL.
fn unsafe_markup(svg: &str) -> bool {
    let lower = svg.to_ascii_lowercase();
    if lower.contains("javascript:") {
        return true;
    }
    let word = |character: char| character.is_alphanumeric() || character == '_';
    let elements = ["script", "foreignobject", "iframe", "image", "use"];
    let has_element = lower.match_indices('<').any(|(index, _)| {
        let tag = lower[index + 1..].trim_start();
        elements
            .iter()
            .any(|element| tag.strip_prefix(element).is_some_and(|rest| !rest.starts_with(word)))
    });
    let has_handler = lower.char_indices().any(|(index, character)| {
        character.is_whitespace()
            && lower[index + character.len_utf8()..]
                .strip_prefix("on")
                .is_some_and(|rest| {
                    let name_length = rest.find(|character: char| !word(character)).unwrap_or(rest.len());
                    name_length > 0 && rest[name_length..].trim_start().starts_with('=')
                })
    });
    has_element || has_handler
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#039;"),
            character => escaped.push(character),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_normalized_to_camel_case() {
        assert_eq!(normalize(" map-pin "), "mapPin");
        assert_eq!(normalize("map_pin"), "mapPin");
        assert_eq!(normalize("MapPin"), "mapPin");
        assert_eq!(normalize("shopping-cart"), "shoppingCart");
    }

    #[test]
    fn markup_accepts_paths_shapes_and_whole_svgs() {
        assert_eq!(markup("M1 1h2").unwrap(), r#"<path d="M1 1h2"/>"#);
        assert_eq!(markup(r#"<circle r="1"/>"#).unwrap(), r#"<circle r="1"/>"#);
        assert_eq!(
            markup(r#"<svg viewBox="0 0 24 24"> <path d="M1"/> </svg>"#).unwrap(),
            r#"<path d="M1"/>"#
        );
    }

    #[test]
    fn markup_rejects_scripts_handlers_and_references() {
        for svg in [
            "<script>alert(1)</script>",
            "< SCRIPT>",
            r#"<path onload="x()"/>"#,
            r#"<path d="M1" onclick = "x"/>"#,
            r#"<a href="javascript:x()"/>"#,
            r##"<use href="#a"/>"##,
            "<image href=\"x.png\"/>",
            "<foreignObject></foreignObject>",
        ] {
            assert_eq!(markup(svg), Err(InvalidIcon), "{svg}");
        }
        assert!(markup(r#"<path d="M1" data-online="1"/>"#).is_ok());
        assert!(markup("<user/>").is_ok());
    }
}
