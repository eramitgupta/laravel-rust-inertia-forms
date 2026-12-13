//! Fields that hold a list of items with their own fields: content blocks and repeaters.

use serde_json::{Map, Value, json};

use laravel::validation::Rule;

use super::{Base, Field, count, label_from_name};
use crate::config::fill;
use crate::data;
use crate::rules;
use crate::validation::{FieldRules, Scope};

/// One kind of block a [`Blocks`] field can hold, such as "Section" or "Quote", with its own
/// fields.
///
/// ```
/// use erag_inertia_forms::fields;
/// use erag_inertia_forms::fields::{Block, TextInput, Textarea};
/// use erag_inertia_forms::prelude::*;
///
/// Block::make("quote").description("Pull quote").fields(fields![
///     Textarea::make("text").required(),
///     TextInput::make("author"),
/// ]);
/// ```
#[derive(Debug)]
pub struct Block {
    name: String,
    label: Option<String>,
    description: Option<String>,
    icon: Option<String>,
    columns: u8,
    title_from: Option<String>,
    fields: Vec<Box<dyn Field>>,
}

impl Block {
    /// A block type named `name`, which is the `type` of its items.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            label: None,
            description: None,
            icon: None,
            columns: 1,
            title_from: None,
            fields: Vec::new(),
        }
    }

    /// The name shown in the add menu and the block header. The name made readable unless set.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Smaller text shown under the label in the add menu and the block header.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// One or two characters shown in the add menu. The first letter of the label unless set.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The number of grid columns for the block's fields, from 1 to 6.
    #[must_use]
    pub fn columns(mut self, columns: u8) -> Self {
        self.columns = columns.clamp(1, 6);
        self
    }

    /// The field whose value titles the block once it's filled in, such as `heading`.
    #[must_use]
    pub fn title_from(mut self, field: impl Into<String>) -> Self {
        self.title_from = Some(field.into());
        self
    }

    /// The block's fields. Build the list with [`fields!`](crate::fields!).
    #[must_use]
    pub fn fields(mut self, fields: Vec<Box<dyn Field>>) -> Self {
        self.fields = fields;
        self
    }

    /// The block's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The label: the one given, or the name made readable.
    #[must_use]
    pub fn label_text(&self) -> String {
        self.label.clone().unwrap_or_else(|| label_from_name(&self.name))
    }

    /// The block's fields.
    #[must_use]
    pub fn field_list(&self) -> &[Box<dyn Field>] {
        &self.fields
    }

    /// The fields that hold a value, skipping headings, text and buttons.
    pub fn value_fields(&self) -> impl Iterator<Item = &dyn Field> {
        self.fields.iter().map(AsRef::as_ref).filter(|field| field.has_value())
    }

    /// The values a new block starts with.
    #[must_use]
    pub fn defaults(&self) -> Map<String, Value> {
        let mut defaults = Map::new();
        for field in self.value_fields() {
            data::set(&mut defaults, field.base().name(), field.initial_value());
        }
        defaults
    }

    /// The props the browser component receives for this block type.
    #[must_use]
    pub fn schema(&self) -> Map<String, Value> {
        let label = self.label_text();
        let icon = self.icon.clone().unwrap_or_else(|| {
            label
                .chars()
                .next()
                .map_or_default(|first| first.to_uppercase().collect())
        });
        Map::from_iter([
            ("name".to_owned(), self.name.clone().into()),
            ("label".to_owned(), label.into()),
            ("description".to_owned(), self.description.clone().into()),
            ("icon".to_owned(), icon.into()),
            ("columns".to_owned(), self.columns.into()),
            ("titleFrom".to_owned(), self.title_from.clone().into()),
            (
                "fields".to_owned(),
                Value::Array(self.fields.iter().map(|field| Value::Object(field.schema())).collect()),
            ),
            ("defaults".to_owned(), data::map_or_empty_list(self.defaults())),
        ])
    }
}

/// The settings [`Blocks`] and [`Repeater`] share, and how their items are read and written.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate setting the browser packages read"
)]
#[derive(Debug)]
struct Collection {
    repeater: bool,
    blocks: Vec<Block>,
    add_action_label: Option<String>,
    reorderable: bool,
    addable: bool,
    deletable: bool,
    collapsible: bool,
    collapsed: bool,
    min_items: Option<u32>,
    max_items: Option<u32>,
}

impl Collection {
    fn new(repeater: bool, blocks: Vec<Block>) -> Self {
        Self {
            repeater,
            blocks,
            add_action_label: None,
            reorderable: true,
            addable: true,
            deletable: true,
            collapsible: true,
            collapsed: false,
            min_items: None,
            max_items: None,
        }
    }

    /// The block type of an item: the block its `type` names, or a repeater's only block.
    fn block_of(&self, item: &Value) -> Option<&Block> {
        if self.repeater {
            return (item.is_object() || item.is_array()).then(|| &self.blocks[0]);
        }
        let kind = item.get("type")?.as_str()?;
        self.blocks.iter().find(|block| block.name == kind)
    }

    /// The field values of an item: a block's `data`, or a repeater row itself.
    fn data_of(&self, item: &Value) -> Value {
        let data = if self.repeater { Some(item) } else { item.get("data") };
        data.filter(|data| data.is_object() || data.is_array())
            .cloned()
            .unwrap_or_else(|| Value::Object(Map::new()))
    }

    /// An item from its block type and field values.
    fn wrap(&self, block: &Block, data: Map<String, Value>) -> Value {
        let data = data::map_or_empty_list(data);
        if self.repeater {
            data
        } else {
            json!({"type": block.name, "data": data})
        }
    }

    /// Bound items with each block's missing fields filled with their starting values. Items of
    /// an unknown type are dropped.
    fn format(&self, value: Value) -> Value {
        let value = match value {
            Value::String(text) => serde_json::from_str(&text).unwrap_or_default(),
            other => other,
        };
        let list = data::list(value);
        let items = list.iter().filter_map(|item| {
            let block = self.block_of(item)?;
            let data = self.data_of(item);
            let mut formatted = Map::new();
            for field in block.value_fields() {
                let name = field.base().name();
                let value = match data::get(&data, name) {
                    Some(value) if !value.is_null() => field.format_value(value.clone()),
                    _ => field.initial_value(),
                };
                data::set(&mut formatted, name, value);
            }
            Some(self.wrap(block, formatted))
        });
        Value::Array(items.collect())
    }

    /// The label of a block in messages. A repeater's item is "Item" unless it has a label.
    fn block_label(&self, block: &Block, scope: &Scope<'_>) -> String {
        match &block.label {
            None if self.repeater => scope.translations().repeater_item.clone(),
            _ => block.label_text(),
        }
    }

    /// The rules of the list, of each item's shape, and of each item's visible fields, which are
    /// validated at the item's path and named after their block and position in messages.
    fn validation(&self, base: &Base, scope: &Scope<'_>) -> FieldRules {
        let (name, label) = (scope.name(), scope.label());
        let mut type_rules = vec![rules::array()];
        if let Some(min) = self.min_items {
            type_rules.push(("min_items", Rule::min_items(count(min))));
        }
        if let Some(max) = self.max_items {
            type_rules.push(("max_items", Rule::max_items(count(max))));
        }
        let mut rules = scope.rules(base, type_rules).listed(name);
        let item = format!("{name}.*");
        if self.repeater {
            rules = rules.array(&item);
        } else {
            let (kind, data) = (format!("{name}.*.type"), format!("{name}.*.data"));
            let names = self.blocks.iter().map(|block| block.name.clone());
            rules = rules
                .keys(&item, &["type", "data"])
                .rule(&kind, "required", Rule::required())
                .rule(&kind, "string", Rule::string())
                .rule(&kind, "one_of", Rule::one_of(names))
                .nullable(&data)
                .array(&data)
                .label(
                    &kind,
                    fill(&scope.translations().blocks_type_attribute, &[("label", label)]),
                );
        }

        let prefix = if self.repeater { "" } else { "data." };
        let items: Vec<(String, &Value)> = match data::get(scope.data(), name) {
            Some(Value::Array(items)) => items
                .iter()
                .enumerate()
                .map(|(index, item)| (index.to_string(), item))
                .collect(),
            Some(Value::Object(items)) => items.iter().map(|(key, item)| (key.clone(), item)).collect(),
            _ => Vec::new(),
        };
        for (index, item) in items {
            let Some(block) = self.block_of(item) else {
                continue;
            };
            let data = self.data_of(item);
            let position = index
                .parse::<usize>()
                .map_or_else(|_| index.clone(), |index| (index + 1).to_string());
            let block_label = self.block_label(block, scope);
            for field in block.value_fields().filter(|field| field.base().is_visible_for(&data)) {
                let field_label = fill(
                    &scope.translations().blocks_item_field_attribute,
                    &[
                        ("field", &field.label_text()),
                        ("block", &block_label),
                        ("position", &position),
                    ],
                );
                let nested = scope.nested(format!("{name}.{index}.{prefix}{}", field.base().name()), field_label);
                rules = rules.merge(field.validation(&nested));
            }
        }
        rules
    }

    /// The validated items with only each block's visible fields, as those fields return them.
    /// Items of an unknown type are dropped.
    fn dehydrate(&self, value: Value) -> Value {
        let items = data::list(value).into_iter().filter_map(|item| {
            let block = self.block_of(&item)?;
            let data = self.data_of(&item);
            let mut clean = Map::new();
            for field in block.value_fields().filter(|field| field.base().is_visible_for(&data)) {
                let name = field.base().name();
                match data::get(&data, name) {
                    Some(value) if !value.is_null() => data::set(&mut clean, name, field.dehydrate(value.clone())),
                    _ if data.as_object().is_some_and(|data| data.contains_key(name)) => {
                        data::set(&mut clean, name, Value::Null);
                    }
                    _ => {}
                }
            }
            Some(self.wrap(block, clean))
        });
        Value::Array(items.collect())
    }

    fn has_files(&self) -> bool {
        self.blocks
            .iter()
            .any(|block| block.value_fields().any(super::Field::has_files))
    }

    fn props(&self) -> Map<String, Value> {
        Map::from_iter([
            (
                "blocks".to_owned(),
                Value::Array(self.blocks.iter().map(|block| Value::Object(block.schema())).collect()),
            ),
            ("addActionLabel".to_owned(), self.add_action_label.clone().into()),
            ("reorderable".to_owned(), self.reorderable.into()),
            ("addable".to_owned(), self.addable.into()),
            ("deletable".to_owned(), self.deletable.into()),
            ("collapsible".to_owned(), self.collapsible.into()),
            ("collapsed".to_owned(), self.collapsed.into()),
            ("minItems".to_owned(), self.min_items.into()),
            ("maxItems".to_owned(), self.max_items.into()),
        ])
    }
}

/// The settings [`Blocks`] and [`Repeater`] share.
macro_rules! item_settings {
    ($type:ident) => {
        impl $type {
            /// The text of the add button. The browser package shows its own text unless set.
            #[must_use]
            pub fn add_action_label(mut self, label: impl Into<String>) -> Self {
                self.items.add_action_label = Some(label.into());
                self
            }

            /// Whether items can be reordered. On by default.
            #[must_use]
            pub const fn reorderable(mut self, reorderable: bool) -> Self {
                self.items.reorderable = reorderable;
                self
            }

            /// Whether items can be added. On by default.
            #[must_use]
            pub const fn addable(mut self, addable: bool) -> Self {
                self.items.addable = addable;
                self
            }

            /// Whether items can be removed. On by default.
            #[must_use]
            pub const fn deletable(mut self, deletable: bool) -> Self {
                self.items.deletable = deletable;
                self
            }

            /// Whether items can be collapsed to their header. On by default.
            #[must_use]
            pub const fn collapsible(mut self, collapsible: bool) -> Self {
                self.items.collapsible = collapsible;
                self
            }

            /// Starts the bound items collapsed.
            #[must_use]
            pub const fn collapsed(mut self) -> Self {
                self.items.collapsed = true;
                self
            }

            /// The fewest items allowed.
            #[must_use]
            pub const fn min_items(mut self, count: u32) -> Self {
                self.items.min_items = Some(count);
                self
            }

            /// The most items allowed.
            #[must_use]
            pub const fn max_items(mut self, count: u32) -> Self {
                self.items.max_items = Some(count);
                self
            }
        }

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

            fn empty_value(&self) -> Value {
                Value::Array(Vec::new())
            }

            fn format_value(&self, value: Value) -> Value {
                self.items.format(value)
            }

            fn has_files(&self) -> bool {
                self.items.has_files()
            }

            fn validation(&self, scope: &Scope<'_>) -> FieldRules {
                self.items.validation(&self.base, scope)
            }

            fn dehydrate(&self, value: Value) -> Value {
                self.items.dehydrate(value)
            }

            fn props(&self) -> Map<String, Value> {
                self.items.props()
            }
        }
    };
}

/// A list of content blocks, like a page builder inside the form. Each item has a
/// [`Block`] type with its own fields, and items can be added, removed, reordered and collapsed.
///
/// The value is a list of `{"type": "section", "data": {…}}` items.
///
/// ```
/// use erag_inertia_forms::fields;
/// use erag_inertia_forms::fields::{Block, Blocks, TextInput, Textarea};
/// use erag_inertia_forms::prelude::*;
///
/// Blocks::make("body").min_items(1).blocks(vec![
///     Block::make("section").title_from("heading").fields(fields![TextInput::make("heading").required()]),
///     Block::make("quote").fields(fields![Textarea::make("text")]),
/// ]);
/// ```
#[derive(Debug)]
pub struct Blocks {
    base: Base,
    items: Collection,
}

impl Blocks {
    /// A list of blocks named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            items: Collection::new(false, Vec::new()),
        }
    }

    /// The block types.
    #[must_use]
    pub fn blocks(mut self, blocks: Vec<Block>) -> Self {
        self.items.blocks = blocks;
        self
    }

    /// The block types.
    #[must_use]
    pub fn block_list(&self) -> &[Block] {
        &self.items.blocks
    }

    /// The block type named `name`.
    #[must_use]
    pub fn block(&self, name: &str) -> Option<&Block> {
        self.items.blocks.iter().find(|block| block.name == name)
    }
}

item_settings!(Blocks);

/// Repeating groups of the same fields, such as links, contacts or line items. Items can be
/// added, removed, reordered and collapsed.
///
/// The value is a list of rows, such as `[{"label": …, "url": …}]`.
///
/// ```
/// use erag_inertia_forms::fields;
/// use erag_inertia_forms::fields::{Repeater, TextInput};
/// use erag_inertia_forms::prelude::*;
///
/// Repeater::make("links").item_label("Link").title_from("label").fields(fields![
///     TextInput::make("label").required(),
///     TextInput::make("url").url(),
/// ]);
/// ```
#[derive(Debug)]
pub struct Repeater {
    base: Base,
    items: Collection,
}

impl Repeater {
    /// A repeater named `name`.
    pub fn make(name: impl Into<String>) -> Self {
        Self {
            base: Base::new(name),
            items: Collection::new(true, vec![Block::make("item")]),
        }
    }

    /// The fields of each item. Build the list with [`fields!`](crate::fields!).
    #[must_use]
    pub fn fields(mut self, fields: Vec<Box<dyn Field>>) -> Self {
        self.items.blocks[0].fields = fields;
        self
    }

    /// The name used in item titles, such as "Link 2". "Item" unless set.
    #[must_use]
    pub fn item_label(mut self, label: impl Into<String>) -> Self {
        self.items.blocks[0].label = Some(label.into());
        self
    }

    /// The field whose value titles an item once it's filled in.
    #[must_use]
    pub fn title_from(mut self, field: impl Into<String>) -> Self {
        self.items.blocks[0].title_from = Some(field.into());
        self
    }

    /// The number of grid columns for each item's fields, from 1 to 6.
    #[must_use]
    pub fn columns(mut self, columns: u8) -> Self {
        self.items.blocks[0].columns = columns.clamp(1, 6);
        self
    }

    /// The block that describes each item.
    #[must_use]
    pub fn item(&self) -> &Block {
        &self.items.blocks[0]
    }
}

item_settings!(Repeater);
