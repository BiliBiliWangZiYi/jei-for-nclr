//! The recipe index: every recipe of the kinds a viewer shows, flattened into
//! entries a page can draw, and looked up by the item they make or take.
//!
//! The engine hands a mod typed `Recipe` values (`Host::recipes_of_type`); this
//! module turns them into one shape the page draws: a grid of ghost stacks, an
//! output, and the ids that make the recipe, for the "uses" side of the lookup.
//!
//! Vanilla types arrive fully typed. A mod's own type arrives with its typed
//! fields empty and only its file's JSON, so this module also reads a recipe
//! file itself — result, ingredients, shaped pattern and cooking time — for
//! every type the engine does not type. That is what makes a viewer built for
//! vanilla keep showing a mod's recipes without a line of code per mod.
use mod_api::{ClientHost, Ingredient, ItemKey, ItemStack, Recipe};
use std::collections::HashMap;

/// The recipe kinds every world has, in tab order.
pub const KINDS: &[&str] = &[
    "minecraft:crafting",
    "minecraft:smelting",
    "minecraft:blasting",
    "minecraft:smoking",
    "minecraft:campfire_cooking",
    "minecraft:stonecutting",
    "minecraft:smithing",
    "minecraft:smithing_transform",
    "minecraft:smithing_trim",
];

/// Mod recipe kinds to ask for even when nothing declared them: Farmer's
/// Delight's cooking pot and cutting board. An unregistered or unused kind
/// returns no recipes, so asking is free; a future Farmer's Delight that
/// registers them (or any fork that does) shows up without a new build.
pub const KNOWN_MOD_KINDS: &[&str] = &["farmersdelight:cooking", "farmersdelight:cutting"];

/// How an entry's slots are laid out on the page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cells {
    /// A crafting grid: nine cells, row-major.
    Grid,
    /// One input slot, as cooking and stonecutting have.
    One,
    /// Three inputs in a row, as smithing has.
    Three,
}

/// One recipe, ready to draw.
#[derive(Clone, Debug)]
pub struct Entry {
    /// The recipe's id, for the recipe book (the "+" button).
    pub id: String,
    pub cells: Cells,
    /// `Grid`: nine, `One`: one, `Three`: three.
    pub slots: Vec<Option<ItemStack>>,
    /// Every item id the recipe takes, for the uses lookup.
    pub inputs: Vec<String>,
    /// What it makes, and that item's id.
    pub output: Option<ItemStack>,
    pub output_id: String,
    /// Ticks a cooking recipe takes.
    pub time: Option<u32>,
}

/// Item ids of the current registry, resolved to keys once per load.
#[derive(Default, Clone)]
pub struct Lookup {
    map: HashMap<String, ItemKey>,
}

impl Lookup {
    #[allow(dead_code)]
pub fn build(host: &dyn ClientHost) -> Self {
        let mut map = HashMap::new();
        for key in host.item_keys() {
            map.insert(key.id(host), key);
        }
        Self { map }
    }

    pub fn insert(&mut self, id: String, key: ItemKey) {
        self.map.insert(id, key);
    }

    pub fn key(&self, id: &str) -> Option<ItemKey> {
        self.map.get(id).copied()
    }

    /// A display stack of `id`, or none for an item the game does not have.
    pub fn stack(&self, id: &str) -> Option<ItemStack> {
        self.key(id).map(ItemStack::of)
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

/// The first item an ingredient shows, as its id: its display order first, then
/// any member.
pub fn ingredient_id(ingredient: &Ingredient) -> Option<String> {
    ingredient
        .order
        .first()
        .cloned()
        .or_else(|| ingredient.items.iter().next().cloned())
}

fn push_ingredient_ids(ingredient: &Ingredient, into: &mut Vec<String>) {
    if ingredient.order.is_empty() {
        into.extend(ingredient.items.iter().cloned());
    } else {
        into.extend(ingredient.order.iter().cloned());
    }
    if let Some((_, children)) = &ingredient.children {
        for child in children {
            push_ingredient_ids(child, into);
        }
    }
}

/// Every recipe of `kind`, in file order.
#[allow(dead_code)]
pub fn build(host: &dyn ClientHost, lookup: &Lookup, kind: &str) -> Vec<Entry> {
    let recipes = host.recipes_of_type(kind);
    // Farmer's Delight's port keeps its pot and cutting-board recipes in code,
    // not in the recipe table, so JEI carries the same table and uses it only
    // when the engine has nothing: a port that registers them takes over.
    if recipes.is_empty()
        && let Some(entries) = crate::farmersdelight::entries(kind, lookup)
    {
        return entries;
    }
    let mut entries = Vec::with_capacity(recipes.len());
    for recipe in recipes.iter() {
        if let Some(entry) = one(host, lookup, recipe, kind) {
            entries.push(entry);
        }
    }
    entries
}

/// A recipe file's parts, read from its JSON, for a type the engine leaves
/// untyped.
struct Parts {
    ingredients: Vec<Ingredient>,
    results: Vec<ItemStack>,
    time: Option<u32>,
    /// The shaped grid, when the file has a pattern.
    pattern: Option<Vec<Option<ItemStack>>>,
}

pub fn one(
    host: &dyn ClientHost,
    lookup: &Lookup,
    recipe: &Recipe,
    kind: &str,
) -> Option<Entry> {
    let typed = !recipe.ingredients.is_empty() || !recipe.results.is_empty();
    let mut parts = Parts {
        ingredients: recipe.ingredients.clone(),
        results: recipe.results.clone(),
        time: recipe.cooking_time,
        pattern: None,
    };
    if !typed {
        parts = json_parts(host, lookup, recipe);
    }

    let output = parts.results.first().cloned();
    let output_id = output
        .as_ref()
        .map(|stack| stack.item().id(host))
        .unwrap_or_default();

    let mut inputs = Vec::new();
    for ingredient in &parts.ingredients {
        push_ingredient_ids(ingredient, &mut inputs);
    }
    // Tags can name hundreds of items; the uses lookup only needs a sample,
    // and every id kept here is memory the wasm group must have.
    inputs.truncate(128);

    let (cells, slots) = if let Some(grid) = parts.pattern {
        (Cells::Grid, grid)
    } else {
        match kind {
            "minecraft:crafting" => {
                let grid = crafting_grid(host, lookup, recipe);
                (Cells::Grid, grid)
            }
            k if k.contains("smithing") => {
                let mut slots = Vec::new();
                for ingredient in parts.ingredients.iter().take(3) {
                    slots.push(ingredient_id(ingredient).and_then(|id| lookup.stack(&id)));
                }
                while slots.len() < 3 {
                    slots.push(None);
                }
                (Cells::Three, slots)
            }
            k if is_single_input(k) => {
                let slot = parts
                    .ingredients
                    .first()
                    .and_then(ingredient_id)
                    .and_then(|id| lookup.stack(&id));
                (Cells::One, vec![slot])
            }
            _ => {
                if parts.ingredients.len() > 1 {
                    // A mod's own station, such as a cooking pot: its
                    // ingredients in the grid, in the order the file lists.
                    let mut slots: Vec<Option<ItemStack>> = (0..9)
                        .map(|index| {
                            parts
                                .ingredients
                                .get(index)
                                .and_then(ingredient_id)
                                .and_then(|id| lookup.stack(&id))
                        })
                        .collect();
                    if slots.iter().all(Option::is_none) {
                        slots = vec![None];
                    }
                    (Cells::Grid, slots)
                } else {
                    let slot = parts
                        .ingredients
                        .first()
                        .and_then(ingredient_id)
                        .and_then(|id| lookup.stack(&id));
                    (Cells::One, vec![slot])
                }
            }
        }
    };

    Some(Entry {
        id: recipe.id.clone(),
        cells,
        slots,
        inputs,
        output,
        output_id,
        time: parts.time,
    })
}

/// Whether a kind takes one input slot: the cooking types and stonecutting, and
/// a mod's own kinds whose name reads as a single-input station.
fn is_single_input(kind: &str) -> bool {
    kind.ends_with(":smelting")
        || kind.ends_with(":blasting")
        || kind.ends_with(":smoking")
        || kind.ends_with(":campfire_cooking")
        || kind.ends_with(":stonecutting")
        || kind.ends_with(":cutting")
}

/// The typed parts of a recipe the engine left untyped, from its file.
fn json_parts(host: &dyn ClientHost, lookup: &Lookup, recipe: &Recipe) -> Parts {
    let json = &recipe.json;

    let mut parts = Parts {
        ingredients: Vec::new(),
        results: Vec::new(),
        time: cooking_time(json),
        pattern: None,
    };

    // Results: `result` (one stack object or item id), `results` (an array),
    // then `output` for the ports that name it that way.
    if let Some(result) = json.get("result")
        && let Some(stack) = stack_of(host, result)
    {
        parts.results.push(stack);
    }
    if let Some(array) = json.get("results").and_then(|value| value.as_array()) {
        for value in array {
            if let Some(stack) = stack_of(host, value) {
                parts.results.push(stack);
            }
        }
    }
    if parts.results.is_empty()
        && let Some(result) = json.get("output")
        && let Some(stack) = stack_of(host, result)
    {
        parts.results.push(stack);
    }

    // A shaped file: its key and pattern place the ingredients.
    if let (Some(pattern), Some(key)) = (json.get("pattern"), json.get("key")) {
        let mut grid: Vec<Option<ItemStack>> = vec![None; 9];
        let mut seen: Vec<Ingredient> = Vec::new();
        for (row, line) in pattern
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| row.as_str())
            .enumerate()
            .take(3)
        {
            for (column, letter) in line.chars().enumerate().take(3) {
                if letter == ' ' {
                    continue;
                }
                let letter = letter.to_string();
                let Some(entry) = key.get(letter.as_str()) else {
                    continue;
                };
                grid[row * 3 + column] = key_stack(host, lookup, entry);
                if let Some(ingredient) = ingredient_of(host, entry) {
                    seen.push(ingredient);
                }
            }
        }
        parts.pattern = Some(grid);
        if parts.ingredients.is_empty() {
            parts.ingredients = seen;
        }
        return parts;
    }

    // Ingredient lists: NeoForge's `ingredients`, vanilla's `ingredient`, then
    // the smithing slots by name. A mod's own file may nest one list of lists.
    let mut ingredients = Vec::new();
    if let Some(array) = json.get("ingredients").and_then(|value| value.as_array()) {
        for value in array {
            push_json_ingredient(host, value, &mut ingredients);
        }
    }
    if ingredients.is_empty()
        && let Some(value) = json.get("ingredient")
    {
        push_json_ingredient(host, value, &mut ingredients);
    }
    for slot in ["template", "base", "addition"] {
        if let Some(value) = json.get(slot)
            && let Some(ingredient) = ingredient_of(host, value)
        {
            ingredients.push(ingredient);
        }
    }
    parts.ingredients = ingredients;
    parts
}

fn cooking_time(json: &serde_json::Value) -> Option<u32> {
    for key in ["cookingtime", "cooking_time", "time", "cookTime"] {
        if let Some(value) = json.get(key).and_then(|value| value.as_u64()) {
            return Some(value.min(u64::from(u32::MAX)) as u32);
        }
    }
    None
}

/// One ingredient value of a file, as the host parses it, accepted in the
/// shapes mods write: a string, an array of them, a `{"item"}`/`{"tag"}`
/// object, or a list of any of those.
fn push_json_ingredient(
    host: &dyn ClientHost,
    value: &serde_json::Value,
    into: &mut Vec<Ingredient>,
) {
    if let Some(array) = value.as_array() {
        for item in array {
            push_json_ingredient(host, item, into);
        }
        return;
    }
    if let Some(ingredient) = ingredient_of(host, value) {
        into.push(ingredient);
    }
}

/// An ingredient value through the host's parser. `{"item": ...}` and
/// `{"tag": ...}` objects are unwrapped to the string forms the parser reads.
fn ingredient_of(host: &dyn ClientHost, value: &serde_json::Value) -> Option<Ingredient> {
    let text = match value {
        serde_json::Value::String(id) => serde_json::Value::String(id.clone()),
        serde_json::Value::Object(map) => {
            if let Some(item) = map.get("item").and_then(|value| value.as_str()) {
                serde_json::Value::String(item.to_owned())
            } else if let Some(tag) = map.get("tag").and_then(|value| value.as_str()) {
                serde_json::Value::String(format!("#{tag}"))
            } else {
                value.clone()
            }
        }
        other => other.clone(),
    };
    let text = serde_json::to_string(&text).ok()?;
    host.recipe_ingredient(&text).ok().flatten()
}

/// A result value as a stack: `{"id", "count"}`, a bare item id, or a typed
/// stack through the host's parser.
fn stack_of(host: &dyn ClientHost, value: &serde_json::Value) -> Option<ItemStack> {
    let normalized = match value {
        serde_json::Value::String(id) => serde_json::json!({ "id": id }),
        serde_json::Value::Object(_) => value.clone(),
        _ => return None,
    };
    if let Ok(text) = serde_json::to_string(&normalized)
        && let Ok(Some(stack)) = host.recipe_result(&text)
    {
        return Some(stack);
    }
    // A file that gives the id directly without an object.
    value.as_str().and_then(|id| {
        let json = serde_json::json!({ "id": id });
        serde_json::to_string(&json)
            .ok()
            .and_then(|text| host.recipe_result(&text).ok().flatten())
    })
}

/// A crafting recipe's nine cells: its pattern and key when it has one, its
/// ingredient list in order when it is shapeless.
fn crafting_grid(
    host: &dyn ClientHost,
    lookup: &Lookup,
    recipe: &Recipe,
) -> Vec<Option<ItemStack>> {
    let mut cells: Vec<Option<ItemStack>> = vec![None; 9];
    let json = &recipe.json;

    let pattern: Vec<&str> = json
        .get("pattern")
        .and_then(|value| value.as_array())
        .map(|rows| rows.iter().filter_map(|row| row.as_str()).collect())
        .unwrap_or_default();
    let key = json.get("key");

    if !pattern.is_empty() && key.is_some() {
        for (row, line) in pattern.iter().enumerate().take(3) {
            for (column, letter) in line.chars().enumerate().take(3) {
                if letter == ' ' {
                    continue;
                }
                let letter = letter.to_string();
                let Some(entry) = key.and_then(|key| key.get(letter.as_str())) else {
                    continue;
                };
                cells[row * 3 + column] = key_stack(host, lookup, entry);
            }
        }
        return cells;
    }

    // Shapeless: its ingredients in order, in the first free cells.
    for (index, ingredient) in recipe.ingredients.iter().enumerate().take(9) {
        cells[index] = ingredient_id(ingredient).and_then(|id| lookup.stack(&id));
    }
    cells
}

/// A recipe key entry as the stack it shows: a plain item id without asking the
/// host, a tag through the host's parser, and an array by its first item.
fn key_stack(
    host: &dyn ClientHost,
    lookup: &Lookup,
    entry: &serde_json::Value,
) -> Option<ItemStack> {
    let qualify = |id: &str| -> String {
        if id.contains(':') {
            id.to_owned()
        } else {
            format!("minecraft:{id}")
        }
    };
    match entry {
        serde_json::Value::String(id) if !id.starts_with('#') => lookup.stack(&qualify(id)),
        serde_json::Value::Array(items) => items
            .iter()
            .filter_map(|item| item.as_str())
            .find(|id| !id.starts_with('#'))
            .and_then(|id| lookup.stack(&qualify(id)))
            .or_else(|| tag_stack(host, lookup, entry)),
        serde_json::Value::Object(map) => map
            .get("item")
            .and_then(|value| value.as_str())
            .and_then(|id| lookup.stack(&qualify(id)))
            .or_else(|| tag_stack(host, lookup, entry)),
        _ => tag_stack(host, lookup, entry),
    }
}

/// A tag entry, or an array of tags, through the host's ingredient parser.
fn tag_stack(
    host: &dyn ClientHost,
    lookup: &Lookup,
    entry: &serde_json::Value,
) -> Option<ItemStack> {
    ingredient_of(host, entry)
        .and_then(|ingredient| ingredient_id(&ingredient))
        .and_then(|id| lookup.stack(&id))
}
