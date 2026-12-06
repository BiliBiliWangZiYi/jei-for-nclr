//! JEI for Horizon: every item in a panel beside the container screens, with
//! the game's search box, and a recipe page of the mod's own — recipes for an
//! item, the uses of an item, its crafting grid, cooking times, the "+" into
//! the open grid, bookmarks, a lookup history, hiding items, an edit mode and
//! creative give.
//!
//! The panel itself is the game's (`ClientHost::panel_items` with JEI 1.12's
//! `PanelStyle::Classic`): it pages the items, owns the search box and reports
//! clicks, searches and the R/U keys back through `panel_event`. What JEI draws
//! in the panel's place — a recipe page and the bookmark column — this mod
//! draws over the open screen from `screen_render_post`.
use index::{Cells, Entry, Lookup};
use mod_api::{
    ClientHost, ClientTickPreEvent, ConfigPath, DragKind, Flow, HostSide, Hooks, ItemKey,
    ItemStack, ItemTooltipEvent, KeyRegistration, MenuClick, MenuSlotKind, MouseButton, PanelEvent,
    PanelEventEvent, PanelStyle,
    RecipeBookCategoriesEvent, RecipesReceivedEvent, Registrar, RegistrationContext,
    ScreenCharTypedPreEvent, ScreenClosingEvent, ScreenInitPostEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent,
    ScreenRenderPostEvent, SettingSpec, Stack, Text, TouchInputEvent,
};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

mod farmersdelight;
mod index;
mod index_data;
mod ui;

/// The mod's id: its settings, its panel and its package name.
const ID: &str = "jei";
/// Where bookmarks, hidden items and edited recipes are kept.
const STATE_FILE: &str = "jei-state.txt";
/// Extra recipe kinds a player or a modpack adds, one `namespace:kind` a line.
const KINDS_FILE: &str = "jei-recipe-kinds.txt";
/// What the kinds file starts as, so its format is discoverable.
const KINDS_TEMPLATE: &str = "# Extra recipe kinds for JEI, one `namespace:kind` a line.\n\
# A kind the game has no recipes for is ignored. A mod that declares its own\n\
# recipe-book categories needs no line here.\n\
farmersdelight:cooking\n\
farmersdelight:cutting\n";

/// The settings a player changes in Options > Mods.
const CHEAT: &str = "cheat_mode";
const TOOLTIPS: &str = "tooltips";
const CENTRED_SEARCH: &str = "centred_search";
const TOOLTIP_LINES: &str = "tooltip_lines";

/// What the page shows: recipes that make the item, or the recipes that take it.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Recipes,
    Uses,
}

/// Work a screen's input asked for, run on the next client tick: the screen
/// input hooks may not read the recipe table or write files, so they queue it.
enum Pending {
    Show(ItemStack, Mode),
    ShowId(String, Mode),
    Travel(isize),
    Save,
    Hidden(String),
    /// JEI's cheat-mode "delete item": throw every stack of this id out of the
    /// menu the player has open.
    Delete(String),
    /// JEI's cheat-mode ghost fill: spread this id across the open menu's empty
    /// slots, cloning one the menu already holds.
    Ghost(String),
    /// JEI's transfer: fill the open crafting grid with one craft's worth of
    /// this recipe, taking the items out of the player's own inventory.
    Fill(String, bool),
}

/// One step of the lookup history.
#[derive(Clone)]
struct Step {
    item: String,
    mode: Mode,
}

/// A finger on the screen: where it landed, when, and whether it dragged.
#[derive(Clone, Copy)]
struct Finger {
    at: [f32; 2],
    millis: u64,
    dragged: bool,
}

/// What the mod remembers between frames.
#[derive(Default)]
struct State {
    /// Item ids resolved to keys, rebuilt when the registry changes.
    lookup: Lookup,
    /// The registry's keys, resolved a few a tick: `key.id` is a host call
    /// each, and thousands in one call are past a phone's call budget.
    lookup_keys: Vec<ItemKey>,
    lookup_next: usize,
    lookup_done: bool,
    /// Every recipe of every kind the viewer shows, built once per load.
    all: Vec<(String, Vec<Entry>)>,
    /// The kinds with a match for the target, and how many each has.
    tabs: Vec<(String, usize)>,
    /// The current tab's entries.
    current: Vec<Entry>,
    open: bool,
    target: Option<ItemStack>,
    target_id: String,
    mode: Mode,
    tab: usize,
    page: usize,
    /// Bookmarked item ids, in the order they were added.
    bookmarks: Vec<String>,
    /// The first bookmark row shown.
    bookmark_row: usize,
    /// The lookup history and where in it the page sits.
    history: Vec<Step>,
    cursor: usize,
    /// Items the player hid from the panel.
    hidden: HashSet<String>,
    /// Recipe cells the player hid in the edit mode: (recipe id, cell).
    hidden_cells: HashSet<(String, usize)>,
    /// Whether clicks hide slots instead of browsing.
    editing: bool,
    /// Whether the state file was read this session.
    loaded: bool,
    /// Recipe kinds beyond vanilla: Farmer's Delight's, this mod's kinds file
    /// and every kind a mod declared a recipe-book category for.
    extra_kinds: HashSet<String>,
    /// The mod's own item panel's page, when it shows one (creative, touch).
    palette_page: usize,
    /// The GUI size, the open screen's panel and its id, as the last frame saw
    /// them: what a finger maps onto and what it hit-tests against.
    gui: [f32; 2],
    screen_rect: [f32; 4],
    screen_id: &'static str,
    /// Whether a container screen is open: the page and the columns belong to
    /// one, and a touch in the world is never theirs.
    screen_open: bool,
    /// Whether the open screen is a block's (a crafting table's, a furnace's):
    /// the player's own inventory has no block and only a 2×2 grid.
    block_screen: bool,
    /// The open menu is the crafting table's: it has a 3×3 grid and the
    /// screen's block position does not tell (a table is no block entity).
    crafting_grid: bool,
    /// The open screen is the creative inventory, where the palette lives.
    creative_screen: bool,
    /// The page was opened from that palette: a creative page has no crafting
    /// grid or result slot to place into, so its "+" cannot place.
    creative: bool,
    /// The window id of the open server menu (0 for the player's own
    /// inventory), and the next id the server will assign.
    menu_window: i32,
    window_next: i32,
    /// The fingers down, by touch id.
    fingers: HashMap<u64, Finger>,
    /// Lookups and saves a screen's input asked for.
    pending: Vec<Pending>,
    /// The mod's own panel's search query, and whether its field has the keys.
    search: String,
    search_focus: bool,
    /// Mouse presses before this time are the touch system's own synthetic ones.
    eat_mouse_until: u64,
    /// The index being built a little each tick, and whether it is done.
    build: Option<Build>,
    built: bool,
    /// A finger is down on something the mod draws: its presses are the mod's.
    ui_finger: bool,
    /// The last mouse press the mod answered, and where: a touch that already
    /// reached the mod as a mouse press must not answer it a second time.
    last_mouse_click: (u64, [f32; 2]),
    /// A short line the page shows after a "+" (what the game answered) and
    /// when it goes.
    notice: Option<(String, u64)>,
}

/// How far the embedded index was read, in bytes. Reading a whole recipe
/// table at once is too long a call for a phone's wasm runtime.
struct Build {
    next: usize,
}

/// The panel's items resolved over ticks: every registry key, the hidden set it
/// filters by, the visible (key, id) pairs so far and the next key.
struct Publish {
    keys: Vec<ItemKey>,
    hidden: HashSet<String>,
    visible: Vec<(ItemKey, String)>,
    names: Vec<String>,
    next: usize,
}

impl State {
    /// Drops everything the world gave us, keeping what the player chose.
    fn clear(&mut self) {
        let old = std::mem::take(self);
        *self = State {
            lookup: Lookup::default(),
            loaded: old.loaded,
            bookmarks: old.bookmarks,
            hidden: old.hidden,
            hidden_cells: old.hidden_cells,
            extra_kinds: old.extra_kinds,
            palette_page: old.palette_page,
            fingers: HashMap::new(),
            ..State::default()
        };
    }

    /// Resets the recipe index to be built again, over the ticks that follow.
    fn reset_index(&mut self) {
        self.all.clear();
        self.build = None;
        self.built = false;
    }

    /// Queues the embedded index to be read over the ticks that follow.
    fn start_build(&mut self) {
        if self.built || self.build.is_some() {
            return;
        }
        self.build = Some(Build { next: 0 });
    }

    /// Reads a little of the embedded index, under `budget_ms`, and gives the
    /// tick back: a phone's wasm runtime stops a call that runs too long. The
    /// index is the pack's, generated into the mod (work/gen_index.py), so the
    /// engine's whole recipe kind, with every recipe's file JSON, never crosses
    /// the wire in one call.
    fn advance_build(&mut self, host: &dyn ClientHost, budget_ms: u64) {
        let Some(mut build) = self.build.take() else {
            return;
        };
        let start = host.millis();
        if !self.lookup_done {
            if self.lookup_keys.is_empty() {
                self.lookup_keys = host.item_keys();
            }
            if self.lookup_keys.is_empty() {
                // The registry is not complete yet: ask again next tick, before
                // reading the index with an empty table.
                self.build = Some(build);
                return;
            }
            while self.lookup_next < self.lookup_keys.len() {
                let key = self.lookup_keys[self.lookup_next];
                let id = key.id(host);
                self.lookup.insert(id, key);
                self.lookup_next += 1;
                if host.millis().saturating_sub(start) >= 2 {
                    break;
                }
            }
            if self.lookup_next < self.lookup_keys.len() {
                self.build = Some(build);
                return;
            }
            self.lookup_done = true;
        }
        let text = crate::index_data::INDEX;
        while build.next < text.len() && host.millis().saturating_sub(start) < budget_ms {
            let rest = &text[build.next..];
            let (line, step) = match rest.find('\n') {
                Some(index) => (&rest[..index], index + 1),
                None => (rest, rest.len()),
            };
            build.next += step;
            if let Some((kind, entry)) = entry_of_line(line, &self.lookup) {
                if let Some((_, list)) = self.all.iter_mut().find(|(name, _)| *name == kind) {
                    list.push(entry);
                } else {
                    self.all.push((kind, vec![entry]));
                }
            }
        }
        if build.next < text.len() {
            self.build = Some(build);
            return;
        }
        // Farmer's Delight's pot and cutting board live in its code, not in its
        // recipe files: the mod carries its table.
        for kind in ["farmersdelight:cooking", "farmersdelight:cutting"] {
            if !self.all.iter().any(|(name, _)| name == kind)
                && let Some(entries) = crate::farmersdelight::entries(kind, &self.lookup)
                && !entries.is_empty()
            {
                self.all.push((kind.to_owned(), entries));
            }
        }
        self.all.sort_by(|a, b| a.0.cmp(&b.0));
        self.built = true;
        self.build = None;
        if self.open {
            self.refresh();
        }
    }

    /// Shows `stack`'s recipes or uses, adding a step to the history.
    fn show(&mut self, host: &dyn ClientHost, stack: ItemStack, mode: Mode) {
        self.start_build();
        let id = stack.item().id(host);
        self.remember(&id, mode);
        self.set(id, Some(stack), mode);
    }

    /// Shows an item by id, for a bookmark or a history step.
    fn show_id(&mut self, _host: &dyn ClientHost, id: &str, mode: Mode) {
        self.start_build();
        self.remember(id, mode);
        let stack = self.lookup.stack(id);
        self.set(id.to_owned(), stack, mode);
    }

    fn set(&mut self, id: String, stack: Option<ItemStack>, mode: Mode) {
        self.target_id = id;
        self.target = stack;
        self.mode = mode;
        self.tab = 0;
        self.page = 0;
        self.open = true;
        self.refresh();
    }

    /// Pushes a step, dropping anything the player had gone back past.
    fn remember(&mut self, id: &str, mode: Mode) {
        self.history.truncate(self.cursor + 1);
        if let Some(last) = self.history.last()
            && last.item == id
            && last.mode == mode
        {
            self.cursor = self.history.len() - 1;
            return;
        }
        self.history.push(Step {
            item: id.to_owned(),
            mode,
        });
        if self.history.len() > 64 {
            self.history.remove(0);
        }
        self.cursor = self.history.len() - 1;
    }

    /// Moves `step` places through the history, if it has them.
    fn travel(&mut self, _host: &dyn ClientHost, step: isize) {
        let next = self.cursor as isize + step;
        if next < 0 || next as usize >= self.history.len() {
            return;
        }
        self.cursor = next as usize;
        let place = self.history[self.cursor].clone();
        self.start_build();
        let stack = self.lookup.stack(&place.item);
        self.set(place.item, stack, place.mode);
    }

    fn can_back(&self) -> bool {
        self.cursor > 0
    }

    fn can_forward(&self) -> bool {
        self.cursor + 1 < self.history.len()
    }

    /// The recipe with this id, for a transfer from a page.
    fn entry_by_id(&self, id: &str) -> Option<Entry> {
        self.all
            .iter()
            .flat_map(|(_, list)| list.iter())
            .find(|entry| entry.id == id)
            .cloned()
    }

    /// Rebuilds the tab list and the current page after a mode, tab or target
    /// change.
    fn refresh(&mut self) {
        let id = self.target_id.clone();
        let mode = self.mode;
        self.page = 0;
        self.tabs = self
            .all
            .iter()
            .filter_map(|(kind, list)| {
                let count = list.iter().filter(|entry| matches(entry, mode, &id)).count();
                (count > 0).then_some((kind.clone(), count))
            })
            .collect();
        self.pick();
    }

    /// Fills `current` from the selected tab.
    fn pick(&mut self) {
        let id = self.target_id.clone();
        let mode = self.mode;
        if self.tab >= self.tabs.len() {
            self.tab = 0;
        }
        let kind = self.tabs.get(self.tab).map(|(kind, _)| kind.clone());
        self.current = match kind {
            Some(kind) => self
                .all
                .iter()
                .find(|(name, _)| *name == kind)
                .map(|(_, list)| {
                    list.iter()
                        .filter(|entry| matches(entry, mode, &id))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default(),
            None => Vec::new(),
        };
        if self.page >= self.current.len() {
            self.page = 0;
        }
    }

    /// Adds the item to the bookmarks, or takes it out.
    fn toggle_bookmark(&mut self, id: &str) {
        if let Some(index) = self.bookmarks.iter().position(|item| item == id) {
            self.bookmarks.remove(index);
        } else {
            self.bookmarks.push(id.to_owned());
        }
        self.bookmark_row = self.bookmark_row.min(self.bookmark_rows());
    }

    /// The last bookmark row a scroll can reach.
    fn bookmark_rows(&self) -> usize {
        self.bookmarks
            .len()
            .div_ceil(ui::BOOKMARK_COLUMNS)
            .saturating_sub(ui::BOOKMARK_ROWS)
    }
}

fn matches(entry: &Entry, mode: Mode, id: &str) -> bool {
    match mode {
        Mode::Recipes => entry.output_id == id,
        Mode::Uses => entry.inputs.iter().any(|input| input == id),
    }
}

/// The item each tab's icon shows.
fn tab_icon(kind: &str) -> &'static str {
    match kind {
        "minecraft:smelting" => "minecraft:furnace",
        "minecraft:blasting" => "minecraft:blast_furnace",
        "minecraft:smoking" => "minecraft:smoker",
        "minecraft:campfire_cooking" => "minecraft:campfire",
        "minecraft:stonecutting" => "minecraft:stonecutter",
        "farmersdelight:cooking" => "farmersdelight:cooking_pot",
        "farmersdelight:cutting" => "farmersdelight:cutting_board",
        k if k.contains("smithing") => "minecraft:smithing_table",
        _ => "minecraft:crafting_table",
    }
}

/// The page's tab icon: the station the kind names, or the crafting table for a
/// kind whose own station is not in this world.
fn tab_stack(state: &State, kind: &str) -> Option<ItemStack> {
    state
        .lookup
        .stack(tab_icon(kind))
        .or_else(|| state.lookup.stack("minecraft:crafting_table"))
}

/// Whether the "+" can place this recipe in the open screen: the player's own
/// inventory has only a 2×2 grid, so a recipe that uses more than four cells
/// needs a crafting table. JEI greys the button out there, as this does.
fn plus_fits(state: &State, entry: &crate::index::Entry) -> bool {
    if state.creative {
        return false;
    }
    entry.cells != Cells::Grid
        || state.block_screen
        || state.crafting_grid
        || entry
            .slots
            .iter()
            .filter(|slot| slot.is_some())
            .count()
            <= 4
}

/// One line of the embedded index: kind, recipe id, cells, time, slots, inputs,
/// output id and count, tab separated. Slots and inputs are comma separated,
/// an empty slot between commas.
fn entry_of_line(line: &str, lookup: &Lookup) -> Option<(String, Entry)> {
    let mut fields = line.split('\t');
    let kind = fields.next()?.to_owned();
    let id = fields.next()?.to_owned();
    let cells = match fields.next()? {
        "one" => Cells::One,
        "three" => Cells::Three,
        _ => Cells::Grid,
    };
    let time = fields.next().and_then(|value| value.parse::<u32>().ok());
    let slots = fields
        .next()?
        .split(',')
        .map(|item| if item.is_empty() { None } else { lookup.stack(item) })
        .collect();
    let inputs = fields
        .next()?
        .split(',')
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect();
    let output_id = fields.next()?.to_owned();
    let count = fields
        .next()
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1);
    let output = lookup
        .stack(&output_id)
        .map(|stack| ItemStack::new(stack.item(), count).unwrap_or(stack));
    Some((
        kind,
        Entry {
            id,
            cells,
            slots,
            inputs,
            output,
            output_id,
            time,
        },
    ))
}

#[derive(Default)]
pub struct Jei {
    state: Mutex<State>,
    /// What the panel lists, so a click's index finds its stack.
    panel: Mutex<Vec<ItemStack>>,
    /// Those items' ids, in the same order, for the search field.
    ids: Mutex<Vec<String>>,
    /// Their display names, in the same order, so a search can match what the
    /// player reads as well as the registry id.
    names: Mutex<Vec<String>>,
    /// The item count the panel was last given, and its hidden set's revision.
    published: AtomicUsize,
    revision: AtomicUsize,
    shown_revision: AtomicUsize,
    /// Whether the panel's style was sent this session.
    styled: AtomicBool,
    /// Whether a touch screen has been seen this session: from then on the mod
    /// draws its own panel, which a finger can work, and releases the game's.
    touch: AtomicBool,
    /// Items to give on the next tick (creative, right click in the panel).
    give: Mutex<Option<(ItemKey, u32)>>,
    /// The panel's items being resolved over ticks.
    publish: Mutex<Option<Publish>>,
}

impl Jei {
    fn setting_bool(host: &dyn ClientHost, key: &str, default: bool) -> bool {
        host.setting_bool(key).unwrap_or(default)
    }

    /// The physical key a Controls binding is set to. The panel reports a
    /// key by that name, so a player's rebind is honoured without needing a
    /// gameplay mapping's click (those are only counted with no screen open).
    fn mapping_key(host: &dyn ClientHost, id: &str, default: &str) -> String {
        host.mod_key(ID, id)
            .map_or_else(|| default.to_owned(), |(key, _)| key)
    }

    /// Gives the panel every item of the registry once, and its JEI look, a few
    /// keys a tick: `key.id` is a host call each, and thousands in one call are
    /// past a phone's budget. Hidden items are left out.
    fn publish_step(&self, host: &mut dyn ClientHost) {
        let keys = host.item_keys();
        if keys.is_empty() {
            return;
        }
        let revision = self.revision.load(Ordering::Relaxed);
        if self.styled.load(Ordering::Relaxed)
            && self.shown_revision.load(Ordering::Relaxed) == revision
            && self.published.load(Ordering::Relaxed) == keys.len()
        {
            return;
        }
        let mut job = self.publish.lock().unwrap().take().unwrap_or_else(|| Publish {
            keys: keys.clone(),
            hidden: self.state.lock().unwrap().hidden.clone(),
            visible: Vec::new(),
            names: Vec::new(),
            next: 0,
        });
        let start = host.millis();
        while job.next < job.keys.len() {
            let key = job.keys[job.next];
            let id = key.id(host);
            if id != "minecraft:air" && !job.hidden.contains(&id) {
                job.visible.push((key, id));
                job.names.push(host.hover_name(&ItemStack::of(key)));
            }
            job.next += 1;
            if host.millis().saturating_sub(start) >= 3 {
                break;
            }
        }
        if job.next < job.keys.len() {
            *self.publish.lock().unwrap() = Some(job);
            return;
        }
        let visible = std::mem::take(&mut job.visible);
        *self.panel.lock().unwrap() = visible.iter().map(|(key, _)| ItemStack::of(*key)).collect();
        *self.ids.lock().unwrap() = visible.iter().map(|(_, id)| id.clone()).collect();
        *self.names.lock().unwrap() = std::mem::take(&mut job.names);
        // The game's panel owns the search box but not the filtering: it
        // reports the text and expects us to resend the matching items.
        let search = self.state.lock().unwrap().search.clone();
        let indices = self.palette_indices(&search);
        let panel = self.panel.lock().unwrap();
        let items: Vec<Stack> = indices
            .iter()
            .filter_map(|index| panel.get(*index))
            .map(|stack| Stack {
                item: stack.item(),
                count: 1,
                components: String::new(),
            })
            .collect();
        drop(panel);
        host.panel_items(ID, items);
        let centred = Self::setting_bool(host, CENTRED_SEARCH, true);
        host.panel_style(
            ID,
            PanelStyle::Classic {
                centred_search: centred,
                window_width: 0,
            },
        );
        self.published.store(job.keys.len(), Ordering::Relaxed);
        self.shown_revision.store(revision, Ordering::Relaxed);
        self.styled.store(true, Ordering::Relaxed);
    }

    /// The stack at a position of the list last sent to the game's panel.
    /// Those positions are the search-filtered ones, not the full palette's.
    fn stack_at(&self, search: &str, index: u32) -> Option<ItemStack> {
        let items = self.panel.lock().unwrap();
        self.palette_indices(search)
            .get(index as usize)
            .and_then(|i| items.get(*i).cloned())
    }

    /// The panel's items that match the search field, by index. Matches the
    /// registry id and the name the client shows, so a player can type either
    /// `diamond` or its localised name in any script.
    fn palette_indices(&self, search: &str) -> Vec<usize> {
        let ids = self.ids.lock().unwrap();
        let names = self.names.lock().unwrap();
        if search.is_empty() {
            return (0..ids.len()).collect();
        }
        let needle = search.to_lowercase();
        ids.iter()
            .enumerate()
            .filter(|(index, id)| {
                id.to_lowercase().contains(&needle)
                    || names
                        .get(*index)
                        .map_or(false, |name| name.to_lowercase().contains(&needle))
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// Reads bookmarks, hidden items, edited recipes and added recipe kinds once.
    fn load(&self, host: &dyn ClientHost) {
        let mut state = self.state.lock().unwrap();
        if state.loaded {
            return;
        }
        state.loaded = true;
        // The kinds file is optional and read apart from the state file: a
        // world with no bookmarks still reads a kind a modpack added. With no
        // file yet, one is written so the format is there to edit.
        if let Ok(path) = ConfigPath::try_from(KINDS_FILE.to_owned()) {
            match host.data_files().read(&path) {
                Ok(bytes) => {
                    if let Ok(text) = String::from_utf8(bytes) {
                        for line in text.lines() {
                            let line = line.trim();
                            if line.is_empty() || line.starts_with('#') {
                                continue;
                            }
                            state.extra_kinds.insert(line.to_owned());
                        }
                    }
                }
                Err(_) => {
                    let _ = host.data_files().write(&path, KINDS_TEMPLATE.as_bytes());
                }
            }
        }
        let Ok(path) = ConfigPath::try_from(STATE_FILE.to_owned()) else {
            return;
        };
        let Ok(bytes) = host.data_files().read(&path) else {
            return;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            return;
        };
        for line in text.lines() {
            let mut parts = line.split('\t');
            match parts.next() {
                Some("bookmark") => {
                    if let Some(id) = parts.next()
                        && !state.bookmarks.iter().any(|item| item == id)
                    {
                        state.bookmarks.push(id.to_owned());
                    }
                }
                Some("hidden") => {
                    if let Some(id) = parts.next() {
                        state.hidden.insert(id.to_owned());
                    }
                }
                Some("cell") => {
                    if let (Some(recipe), Some(cell)) = (parts.next(), parts.next())
                        && let Ok(cell) = cell.parse::<usize>()
                    {
                        state.hidden_cells.insert((recipe.to_owned(), cell));
                    }
                }
                _ => {}
            }
        }
    }

    /// Writes the bookmarks, hidden items and edited recipes back.
    fn save(&self, host: &dyn ClientHost) {
        let state = self.state.lock().unwrap();
        let mut text = String::new();
        for id in &state.bookmarks {
            text.push_str("bookmark\t");
            text.push_str(id);
            text.push('\n');
        }
        for id in &state.hidden {
            text.push_str("hidden\t");
            text.push_str(id);
            text.push('\n');
        }
        for (recipe, cell) in &state.hidden_cells {
            text.push_str(&format!("cell\t{recipe}\t{cell}\n"));
        }
        drop(state);
        if let Ok(path) = ConfigPath::try_from(STATE_FILE.to_owned()) {
            let _ = host.data_files().write(&path, text.as_bytes());
        }
    }

    /// Hides or shows an item in the panel, and re-lists the panel.
    fn toggle_hidden(&self, host: &dyn ClientHost, id: &str) {
        let mut state = self.state.lock().unwrap();
        if !state.hidden.remove(id) {
            state.hidden.insert(id.to_owned());
        }
        drop(state);
        self.save(host);
        self.revision.fetch_add(1, Ordering::Relaxed);
    }

    /// JEI's cheat-mode "delete item": throws every stack of `id` out of the
    /// menu the player has open (their inventory when none is). Each throw is
    /// one normal `ContainerClick` with the whole stack, so the server validates
    /// and corrects it like a real drop.
    fn delete_item(&self, host: &mut dyn ClientHost, id: &str) {
        let Some(player) = host.local_player() else {
            return;
        };
        let Some(menu) = player.container_menu(host) else {
            return;
        };
        let Some(count) = menu.slot_count(host) else {
            return;
        };
        let mut throws = Vec::new();
        for slot in 0..count {
            if let Some(Some(stack)) = menu.slot(host, slot)
                && stack.item().id(host) == id
            {
                throws.push(MenuClick::Throw {
                    slot,
                    whole_stack: true,
                });
            }
        }
        if !throws.is_empty() {
            let _ = menu.click(host, &throws);
        }
    }

    /// JEI's cheat-mode ghost fill: when the open menu already holds `id`, clone
    /// one such slot onto the cursor and spread it across every empty slot, as a
    /// creative quick-craft gesture does. No API writes a ghost straight onto
    /// the cursor, so this is Horizon's closest form of JEI's drag-into-grid.
    fn ghost_fill(&self, host: &mut dyn ClientHost, id: &str) {
        let Some(player) = host.local_player() else {
            return;
        };
        let Some(menu) = player.container_menu(host) else {
            return;
        };
        let Some(count) = menu.slot_count(host) else {
            return;
        };
        let mut source = None;
        let mut empty = Vec::new();
        for slot in 0..count {
            match menu.slot(host, slot) {
                Some(Some(stack)) if stack.item().id(host) == id => {
                    if source.is_none() {
                        source = Some(slot);
                    }
                }
                Some(None) => empty.push(slot),
                _ => {}
            }
        }
        let (Some(source), false) = (source, empty.is_empty()) else {
            return;
        };
        let _ = menu.click(
            host,
            &[
                MenuClick::Clone { slot: source },
                MenuClick::Drag {
                    kind: DragKind::Clone,
                    slots: empty,
                },
            ],
        );
    }

    /// A press at `at`: the bookmark column, the mod's own palette, or the
    /// recipe page's tab, history, page, slot, "+", edit toggle and back.
    fn click_at(&self, host: &dyn ClientHost, at: [f32; 2], button: u8, shift: bool) -> Flow {
        let mut state = self.state.lock().unwrap();
        // A touch that outlived its screen must not click into a page that is
        // no longer shown.
        if !state.screen_open {
            return Flow::Continue;
        }
        let window = state.screen_rect;

        // The bookmark column, even while the page is closed.
        if !state.bookmarks.is_empty() {
            let bars = ui::bookmarks(window, state.bookmarks.len(), state.bookmark_row);
            if ui::contains(bars.frame, at) {
                for (slot, rect) in bars.slots.iter().enumerate() {
                    if !ui::contains(*rect, at) {
                        continue;
                    }
                    let index = state.bookmark_row * ui::BOOKMARK_COLUMNS + slot;
                    let Some(id) = state.bookmarks.get(index).cloned() else {
                        continue;
                    };
                    if button == 1 {
                        state.bookmarks.remove(index);
                        state.bookmark_row = state.bookmark_row.min(state.bookmark_rows());
                        state.pending.push(Pending::Save);
                    } else {
                        state.pending.push(Pending::ShowId(id, Mode::Recipes));
                    }
                    return Flow::Cancel;
                }
                return Flow::Cancel;
            }
        }

        // The mod's own palette: the creative screen, or a touch screen.
        if ui::palette_shown(state.screen_id, self.touch.load(Ordering::Relaxed)) {
            let indices = self.palette_indices(&state.search);
            let items = self.panel.lock().unwrap();
            let palette = ui::palette(state.gui, window, indices.len(), state.palette_page);
            if let Some(palette) = palette {
                // The search box may sit under the window, away from the list.
                if ui::contains(palette.search, at) {
                    state.search_focus = true;
                    return Flow::Cancel;
                }
                if ui::contains(palette.frame, at) {
                    if ui::contains(palette.prev, at) {
                        // The classic buttons wrap around, as JEI's.
                        state.palette_page = if palette.pages > 1 {
                            (palette.page + palette.pages - 1) % palette.pages
                        } else {
                            0
                        };
                        return Flow::Cancel;
                    }
                    if ui::contains(palette.next, at) {
                        state.palette_page = if palette.pages > 1 {
                            (palette.page + 1) % palette.pages
                        } else {
                            0
                        };
                        return Flow::Cancel;
                    }
                    if let Some(cell) = ui::palette_at(&palette, at)
                        && let Some(stack) = indices
                            .get(cell)
                            .and_then(|index| items.get(*index))
                            .cloned()
                    {
                        let mode = if button == 1 { Mode::Uses } else { Mode::Recipes };
                        state.creative = state.creative_screen;
                        drop(items);
                        state.pending.push(Pending::Show(stack, mode));
                    }
                    return Flow::Cancel;
                }
            }
            state.search_focus = false;
        }

        if !state.open || state.target.is_none() {
            return Flow::Continue;
        }
        let entry = state.current.get(state.page).cloned();
        let cells = entry.as_ref().map_or(Cells::Grid, |entry| entry.cells);
        let layout = ui::Layout::new(
            window,
            state.gui,
            cells,
            state.tabs.len(),
            state.bookmarks.len(),
            state.bookmark_row,
        );

        let hit_tab = layout.tabs.iter().position(|rect| ui::contains(*rect, at));
        if let Some(tab) = hit_tab {
            state.tab = tab;
            state.page = 0;
            state.pick();
            return Flow::Cancel;
        }
        if ui::contains(layout.hist_back, at) {
            state.pending.push(Pending::Travel(-1));
            return Flow::Cancel;
        }
        if ui::contains(layout.hist_forward, at) {
            state.pending.push(Pending::Travel(1));
            return Flow::Cancel;
        }
        if ui::contains(layout.edit, at) {
            state.editing = !state.editing;
            return Flow::Cancel;
        }
        if ui::contains(layout.prev, at) {
            if state.page > 0 {
                state.page -= 1;
            }
            return Flow::Cancel;
        }
        if ui::contains(layout.next, at) {
            if state.page + 1 < state.current.len() {
                state.page += 1;
            }
            return Flow::Cancel;
        }
        if ui::contains(layout.bookmark, at) {
            let id = state.target_id.clone();
            state.toggle_bookmark(&id);
            state.pending.push(Pending::Save);
            return Flow::Cancel;
        }
        if ui::contains(layout.back, at) {
            state.open = false;
            return Flow::Cancel;
        }
        if ui::contains(layout.plus, at) {
            if let Some(entry) = &entry
                && !entry.id.starts_with("jei-compat:")
                && plus_fits(&state, entry)
            {
                // `state` is already locked at the top of click_at. Locking
                // again panics this wasm runtime and stops the mod for the
                // whole session (its "+" then goes dead and no later click
                // opens a page) -- push onto the guard we already hold.
                // A touch device has no Shift, so tapping "+" must also craft
                // once; otherwise the ingredients are laid out but the result
                // slot is never clicked and nothing is made.
                let craft = shift || (self.touch.load(Ordering::Relaxed) && button == 0);
                state.pending.push(Pending::Fill(entry.id.clone(), craft));
            }
            return Flow::Cancel;
        }
        for (rect, cell) in &layout.cells {
            if !ui::contains(*rect, at) {
                continue;
            }
            let Some(entry) = &entry else { return Flow::Cancel };
            let Some(stack) = entry.slots.get(*cell).cloned().flatten() else {
                return Flow::Cancel;
            };
            if state.editing {
                // The edit mode hides this cell of this recipe.
                let key = (entry.id.clone(), *cell);
                if !state.hidden_cells.remove(&key) {
                    state.hidden_cells.insert(key);
                }
                state.pending.push(Pending::Save);
                return Flow::Cancel;
            }
            if shift {
                let id = stack.item().id(host);
                state.toggle_bookmark(&id);
                state.pending.push(Pending::Save);
                return Flow::Cancel;
            }
            let mode = if button == 1 { Mode::Uses } else { Mode::Recipes };
            state.pending.push(Pending::Show(stack, mode));
            return Flow::Cancel;
        }
        if ui::contains(layout.output, at)
            && let Some(stack) = entry.as_ref().and_then(|entry| entry.output.clone())
        {
            if shift {
                let id = stack.item().id(host);
                state.toggle_bookmark(&id);
                state.pending.push(Pending::Save);
                return Flow::Cancel;
            }
            let mode = if button == 1 { Mode::Uses } else { Mode::Recipes };
            state.pending.push(Pending::Show(stack, mode));
            return Flow::Cancel;
        }
        if layout.inside(at) {
            return Flow::Cancel;
        }
        Flow::Continue
    }
    /// Whether `at` is on something the mod draws and answers.
    fn point_in_ui(&self, state: &State, at: [f32; 2], gui: [f32; 2]) -> bool {
        // Nothing of the mod's is on screen once the screen closed: the page,
        // the bookmark column and the palette all belong to an open screen.
        if !state.screen_open {
            return false;
        }
        if !state.bookmarks.is_empty() {
            let bars =
                ui::bookmarks(state.screen_rect, state.bookmarks.len(), state.bookmark_row);
            if ui::contains(bars.frame, at) {
                return true;
            }
        }
        if ui::palette_shown(state.screen_id, self.touch.load(Ordering::Relaxed)) {
            let items = self.panel.lock().unwrap();
            if let Some(palette) =
                ui::palette(gui, state.screen_rect, items.len(), state.palette_page)
                && palette.inside(at)
            {
                return true;
            }
        }
        if !state.open || state.target.is_none() {
            return false;
        }
        let cells = state
            .current
            .get(state.page)
            .map_or(Cells::Grid, |entry| entry.cells);
        ui::Layout::new(
            state.screen_rect,
            state.gui,
            cells,
            state.tabs.len(),
            state.bookmarks.len(),
            state.bookmark_row,
        )
        .inside(at)
    }

    /// The settings registered on the mod's page.
    fn settings(registrar: &mut dyn Registrar) {
        let _ = registrar.register_setting(SettingSpec::toggle(
            CHEAT,
            "jei.setting.cheat_mode",
            false,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            TOOLTIPS,
            "jei.setting.tooltips",
            true,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            CENTRED_SEARCH,
            "jei.setting.centred_search",
            true,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            TOOLTIP_LINES,
            "jei.setting.tooltip_lines",
            true,
        ));
    }
    /// JEI's transfer: fill the open crafting grid with one craft's worth of
    /// this recipe, taking the items out of the player's own inventory.
    ///
    /// Only a grid the player already has open is touched, and only through
    /// slot clicks. Nothing at all is sent when the recipe cannot fit: a
    /// packet the server disagrees with makes it close the screen, and a
    /// closed screen takes the page with it, which is why a refused transfer
    /// used to leave the panel unable to show anything until a restart.
    fn fill_recipe(&self, host: &mut dyn ClientHost, id: &str, all: bool) {
        // The state lock is never held across a host call. This wasm runtime
        // panics on a recursive lock rather than blocking, and a panicking mod
        // is stopped for the rest of the session: that is what made the panel
        // stop answering after a refused transfer.
        let entry = match self.state.try_lock() {
            Ok(state) => state.entry_by_id(id),
            Err(_) => return,
        };
        let Some(entry) = entry else {
            return;
        };
        let outcome = self.fill_grid(host, &entry, all);
        let said = match outcome {
            FillOutcome::Done if all => "已合成一次",
            FillOutcome::Done => "已放入合成格",
            FillOutcome::NoGrid => "这个界面没有合成格",
            FillOutcome::NeedsTable => "这个配方需要工作台",
            FillOutcome::Missing => "材料不够",
            FillOutcome::Refused => "合成格放不进去",
        };
        // Read the clock before touching the lock, for the same reason.
        let until = host.millis() + 1600;
        if let Ok(mut state) = self.state.try_lock() {
            state.notice = Some((said.to_owned(), until));
        }
    }

    /// Moves one craft's ingredients into the open grid by clicking slots: pick
    /// a stack up, right-click a cell once per item, put the rest back.
    ///
    /// A recipe is laid out in a 3x3 frame. On a 2x2 grid it is shifted to the
    /// top left, which is where a small recipe sits inside the bigger one, so
    /// a recipe drawn in the bottom right still lands in the right cells.
    fn fill_grid(&self, host: &mut dyn ClientHost, entry: &Entry, craft_once: bool) -> FillOutcome {
        // A furnace or smithing recipe has no grid in an inventory menu.
        if !matches!(entry.cells, Cells::Grid) {
            return FillOutcome::NeedsTable;
        }
        let Some(player) = host.local_player() else {
            return FillOutcome::Refused;
        };
        let Some(menu) = player.container_menu(host) else {
            return FillOutcome::NoGrid;
        };
        let Some(kinds) = menu.slot_kinds(host) else {
            return FillOutcome::NoGrid;
        };
        let grid: Vec<usize> = kinds
            .iter()
            .enumerate()
            .filter(|(_, kind)| matches!(kind, MenuSlotKind::CraftingGrid))
            .map(|(slot, _)| slot)
            .collect();
        let inventory: Vec<usize> = kinds
            .iter()
            .enumerate()
            .filter(|(_, kind)| matches!(kind, MenuSlotKind::Player(_)))
            .map(|(slot, _)| slot)
            .collect();
        if grid.is_empty() || inventory.is_empty() {
            // The creative inventory screen has no grid, and its clicks are
            // refused outright, so there is nothing to try.
            return FillOutcome::NoGrid;
        }
        let side = if grid.len() >= 9 {
            3
        } else if grid.len() >= 4 {
            2
        } else {
            return FillOutcome::NoGrid;
        };

        // The occupied part of the recipe, in its own 3x3 frame.
        let (mut top, mut left, mut bottom, mut right) = (3usize, 3usize, 0usize, 0usize);
        let mut any = false;
        for (cell, slot) in entry.slots.iter().enumerate() {
            if slot.is_some() {
                any = true;
                top = top.min(cell / 3);
                bottom = bottom.max(cell / 3);
                left = left.min(cell % 3);
                right = right.max(cell % 3);
            }
        }
        if !any {
            return FillOutcome::Refused;
        }
        let (rows, cols) = (bottom - top + 1, right - left + 1);
        if rows > side || cols > side {
            return FillOutcome::NeedsTable;
        }

        // Where a recipe cell lands in the grid the player has open.
        let target_of = |cell: usize| -> Option<usize> {
            let (row, col) = (cell / 3, cell % 3);
            if row < top || col < left || row > bottom || col > right {
                return None;
            }
            grid.get((row - top) * side + (col - left)).copied()
        };

        // Choose every source slot before clicking. A recipe that cannot be
        // satisfied must not move anything, or the grid is left half filled.
        let mut reserved: Vec<(usize, u32)> = Vec::new();
        let mut plan: Vec<(usize, usize, u32)> = Vec::new();
        for (cell, wanted) in entry.slots.iter().enumerate() {
            let Some(wanted) = wanted else { continue };
            let Some(target) = target_of(cell) else {
                continue;
            };
            let item = wanted.item();
            let count = wanted.count().max(1);
            let mut source = None;
            for &slot in &inventory {
                let Some(held) = menu.slot(host, slot).flatten() else {
                    continue;
                };
                if held.item() != item {
                    continue;
                }
                let taken = reserved
                    .iter()
                    .find(|(at, _)| *at == slot)
                    .map_or(0, |(_, used)| *used);
                if held.count().saturating_sub(taken) >= count {
                    source = Some(slot);
                    break;
                }
            }
            let Some(source) = source else {
                return FillOutcome::Missing;
            };
            match reserved.iter_mut().find(|(at, _)| *at == source) {
                Some((_, used)) => *used += count,
                None => reserved.push((source, count)),
            }
            plan.push((source, target, count));
        }

        // Clear the grid first: shift-clicking each occupied cell returns it.
        let mut clears = Vec::new();
        for &slot in &grid {
            if menu.slot(host, slot).flatten().is_some() {
                clears.push(MenuClick::QuickMove { slot });
            }
        }
        if !clears.is_empty() && !menu.click(host, &clears) {
            return FillOutcome::Refused;
        }

        for (source, target, count) in plan {
            let mut clicks = vec![MenuClick::Pickup {
                slot: Some(source),
                button: MouseButton::Left,
            }];
            for _ in 0..count {
                clicks.push(MenuClick::Pickup {
                    slot: Some(target),
                    button: MouseButton::Right,
                });
            }
            // Whatever the pickup carried is left over; put it back.
            clicks.push(MenuClick::Pickup {
                slot: Some(source),
                button: MouseButton::Left,
            });
            if !menu.click(host, &clicks) {
                return FillOutcome::Refused;
            }
        }
        if craft_once
            && let Some((slot, _)) = kinds
                .iter()
                .enumerate()
                .find(|(_, kind)| matches!(kind, MenuSlotKind::Result))
        {
            menu.click(host, &[MenuClick::QuickMove { slot }]);
        }
        FillOutcome::Done
    }

}

/// What a transfer attempt managed, for the notice the player sees.
enum FillOutcome {
    Done,
    NoGrid,
    NeedsTable,
    Missing,
    Refused,
}

/// The stack a panel event names.
fn stack_of(stack: &Stack) -> Option<ItemStack> {
    ItemStack::new(stack.item, stack.count).or_else(|| Some(ItemStack::of(stack.item)))
}

/// The shift bit of a screen event's modifiers (GLFW's `MOD_SHIFT`).
fn shift(modifiers: u32) -> bool {
    modifiers & 1 != 0
}

#[mod_api::horizon_mod]
impl Hooks for Jei {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        Self::settings(registrar);
        // Listed under the mod's name on Options > Controls; the panel's
        // key event reads the binding back with `host.mod_key`.
        registrar.register_key_mapping(
            KeyRegistration::new("recipes", "key.keyboard.r").label("key.jei.controls.recipes"),
        );
        registrar.register_key_mapping(
            KeyRegistration::new("uses", "key.keyboard.u").label("key.jei.controls.uses"),
        );
        registrar.register_key_mapping(
            KeyRegistration::new("ghost_fill", "key.keyboard.g")
                .label("key.jei.controls.ghost_fill"),
        );
    }

    /// The item table and the recipes arrive after the first tick of a session:
    /// list them once the registry is complete, and drop the index when the
    /// world is left.
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        if host.local_player().is_none() {
            self.published.store(0, Ordering::Relaxed);
            self.styled.store(false, Ordering::Relaxed);
            self.state.lock().unwrap().clear();
            return;
        }
        self.load(host);
        self.publish_step(host);
        {
            let mut state = self.state.lock().unwrap();
            // No screen, no page: a page left open by a missed close would
            // answer touches in the world over its (invisible) area.
            if !state.screen_open {
                state.open = false;
                state.target = None;
                state.search_focus = false;
            }
            state.start_build();
            state.advance_build(host, 4);
        }
        let (pending, screen_open) = {
            let mut state = self.state.lock().unwrap();
            (std::mem::take(&mut state.pending), state.screen_open)
        };
        for action in pending {
            // A lookup queued as the screen closed must not open a page that
            // no screen shows: it would answer touches in the world.
            if !screen_open && !matches!(&action, Pending::Save) {
                continue;
            }
            match action {
                Pending::Show(stack, mode) => self.state.lock().unwrap().show(host, stack, mode),
                Pending::ShowId(id, mode) => {
                    self.state.lock().unwrap().show_id(host, &id, mode);
                }
                Pending::Travel(step) => self.state.lock().unwrap().travel(host, step),
                Pending::Save => self.save(host),
                Pending::Hidden(id) => self.toggle_hidden(host, &id),
                Pending::Delete(id) => self.delete_item(host, &id),
                Pending::Ghost(id) => self.ghost_fill(host, &id),
                Pending::Fill(id, all) => self.fill_recipe(host, &id, all),
            }
        }
        if let Some((item, count)) = self.give.lock().unwrap().take() {
            let _ = host.give(item, count);
        }

    }



    /// The server sent new recipes: the index is stale.
    fn recipes_received(&self, _: &mut dyn ClientHost, _: &mut RecipesReceivedEvent<'_>) {
        self.state.lock().unwrap().reset_index();
    }

    /// A mod declared the categories of its own recipe types: ask for those
    /// kinds too, so a mod this build never heard of still gets its recipes
    /// listed, with the generic station layout.
    fn recipe_book_categories(&self, _: HostSide, event: &mut RecipeBookCategoriesEvent<'_>) {
        let mut state = self.state.lock().unwrap();
        let mut changed = false;
        for category in event.categories.iter() {
            if category.recipe_type.contains(':')
                && state.extra_kinds.insert(category.recipe_type.clone())
            {
                changed = true;
            }
        }
        if changed {
            state.reset_index();
        }
    }

    /// A finger on the touch screen: the mod's own panel and page answer it, and
    /// a touch elsewhere stays the game's. A tap browses an item's recipes, a
    /// long press its uses, as a right click does with a mouse.
    fn touch_input(&self, host: &mut dyn ClientHost, event: &mut TouchInputEvent) -> Flow {
        self.touch.store(true, Ordering::Relaxed);
        let mut state = self.state.lock().unwrap();
        let gui = if state.gui[0] > 0.0 {
            state.gui
        } else {
            [event.surface[0] as f32, event.surface[1] as f32]
        };
        let at = [event.point[0] * gui[0], event.point[1] * gui[1]];
        match event.phase {
            0 => {
                let ours = self.point_in_ui(&state, at, gui);
                if ours {
                    // The touch system may turn this finger into mouse presses
                    // before it lifts; they are ours, not the screen's.
                    state.ui_finger = true;
                    state.eat_mouse_until = host.millis() + 600;
                }
                state.fingers.insert(
                    event.id,
                    Finger {
                        at,
                        millis: host.millis(),
                        dragged: false,
                    },
                );
                if ours {
                    event.cancelled = true;
                    Flow::Cancel
                } else {
                    Flow::Continue
                }
            }
            1 => {
                let Some(finger) = state.fingers.get(&event.id).copied() else {
                    return Flow::Continue;
                };
                if (at[0] - finger.at[0]).abs() > 12.0 || (at[1] - finger.at[1]).abs() > 12.0 {
                    if let Some(finger) = state.fingers.get_mut(&event.id) {
                        finger.dragged = true;
                    }
                }
                if self.point_in_ui(&state, finger.at, gui) {
                    state.ui_finger = true;
                    state.eat_mouse_until = host.millis() + 600;
                    event.cancelled = true;
                    Flow::Cancel
                } else {
                    Flow::Continue
                }
            }
            2 => {
                let Some(finger) = state.fingers.remove(&event.id) else {
                    return Flow::Continue;
                };
                if !self.point_in_ui(&state, finger.at, gui) {
                    return Flow::Continue;
                }
                // Let the touch system see the lift: it clears the finger it
                // ignored when we took the start. A canceled lift would leave
                // that finger ignored for good (the touch system never hears
                // it end), so drags with it would stop turning the camera.
                state.ui_finger = false;
                state.eat_mouse_until = host.millis() + 400;
                let dragged = finger.dragged;
                let now = host.millis();
                let long = now.saturating_sub(finger.millis) >= 450;
                let (clicked_at, clicked_on) = state.last_mouse_click;
                let answered = now.saturating_sub(clicked_at) < 500
                    && (clicked_on[0] - at[0]).abs() < 10.0
                    && (clicked_on[1] - at[1]).abs() < 10.0;
                drop(state);
                if dragged || answered {
                    return Flow::Continue;
                }
                // A long press is the right click, whose page shows uses.
                self.click_at(host, at, u8::from(long), false);
                Flow::Continue
            }
            _ => {
                state.fingers.remove(&event.id);
                state.ui_finger = false;
                // As above: take no cancel, so the touch system clears its own.
                Flow::Continue
            }
        }
    }

    /// Every item's tooltip gains its mod's namespace, and with advanced
    /// tooltips (F3+H) its registry id, as JEI's does.
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        if !Self::setting_bool(host, TOOLTIP_LINES, true) {
            return;
        }
        let id = event.stack.item().id(host);
        let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", id.as_str()));
        if event.advanced {
            event
                .lines
                .push((Text::literal(format!("ID: {path}")), 0xFF5555FF));
            event
                .lines
                .push((Text::literal(format!("MOD: {namespace}")), 0xFF5555FF));
        } else {
            event
                .lines
                .push((Text::literal(namespace.to_owned()), 0xFF2B2B7F));
        }
    }

    /// A click, a search or a key on this mod's panel.
    fn panel_event(&self, host: &mut dyn ClientHost, event: &mut PanelEventEvent<'_>) {
        if event.mod_id != ID {
            return;
        }
        match event.event {
            PanelEvent::Clicked { index, right } => {
                let search = self.state.lock().unwrap().search.clone();
                let Some(stack) = self.stack_at(&search, *index) else {
                    return;
                };
                let id = stack.item().id(host);
                let cheat = Self::setting_bool(host, CHEAT, false);
                if *right {
                    let editing = self.state.lock().unwrap().editing;
                    if editing {
                        // The edit mode hides an item from the panel.
                        self.state.lock().unwrap().pending.push(Pending::Hidden(id));
                    } else if cheat {
                        // JEI's cheat mode: a right click deletes every stack of
                        // the item from the open menu.
                        self.state.lock().unwrap().pending.push(Pending::Delete(id));
                    }
                } else if cheat {
                    // JEI's cheat mode: a left click takes one from the panel.
                    self.give.lock().unwrap().replace((stack.item(), 1));
                } else {
                    self.state
                        .lock()
                        .unwrap()
                        .pending
                        .push(Pending::Show(stack, Mode::Recipes));
                }
            }
            PanelEvent::Key { key, stack } => {
                let Some(stack) = stack_of(stack) else {
                    return;
                };
                let recipes = Self::mapping_key(host, "recipes", "key.keyboard.r");
                let uses = Self::mapping_key(host, "uses", "key.keyboard.u");
                let ghost = Self::mapping_key(host, "ghost_fill", "key.keyboard.g");
                match key.as_str() {
                    k if k == recipes => {
                        self.state
                            .lock()
                            .unwrap()
                            .pending
                            .push(Pending::Show(stack, Mode::Recipes));
                    }
                    k if k == uses => {
                        self.state
                            .lock()
                            .unwrap()
                            .pending
                            .push(Pending::Show(stack, Mode::Uses));
                    }
                    k if k == ghost && Self::setting_bool(host, CHEAT, false) => {
                        // Cheat mode's ghost fill: spread the hovered item
                        // across the open menu's empty slots.
                        let id = stack.item().id(host);
                        self.state.lock().unwrap().pending.push(Pending::Ghost(id));
                    }
                    _ => {}
                }
            }
            PanelEvent::Search(text) => {
                let mut state = self.state.lock().unwrap();
                state.search = text.clone();
                state.palette_page = 0;
                drop(state);
                // The game keeps the text in its box but does not filter the
                // items itself: resend the matching ones, as publish_step
                // does when it first fills the panel.
                let indices = self.palette_indices(text.as_str());
                let panel = self.panel.lock().unwrap();
                let items: Vec<Stack> = indices
                    .iter()
                    .filter_map(|index| panel.get(*index))
                    .map(|stack| Stack {
                        item: stack.item(),
                        count: 1,
                        components: String::new(),
                    })
                    .collect();
                drop(panel);
                host.panel_items(ID, items);
            }
            _ => {}
        }
    }

    /// A screen opened or changed its rectangle: the page and the columns
    /// belong to an open screen, and a touch in the world is never theirs.
    fn screen_init_post(&self, _: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        let mut state = self.state.lock().unwrap();
        state.screen_open = true;
        state.screen_id = event.screen.id;
        state.creative_screen = event.screen.id == "creative";
        state.crafting_grid = event.screen.menu == Some("minecraft:crafting");
        state.screen_rect = event.screen.rect;
        // The server numbers the menus it opens from 1 (the player's own
        // inventory is 0); the recipe book packet needs that window id, and
        // the engine does not give a mod one.
        if event.screen.menu.is_some() {
            if state.window_next == 0 {
                state.window_next = 1;
            }
            state.menu_window = state.window_next;
            state.window_next += 1;
        } else {
            state.menu_window = 0;
        }
    }

    /// The page over the open screen, the bookmark column beside it and, on a
    /// creative screen or a touch screen, the mod's own item panel.
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        let mut state = self.state.lock().unwrap();
        let window = event.screen.rect;
        let mouse = event.screen.mouse;
        state.gui = event.draw.size();
        state.screen_rect = event.screen.rect;
        state.screen_id = event.screen.id;
        state.creative_screen = event.screen.id == "creative";
        state.crafting_grid = event.screen.menu == Some("minecraft:crafting");
        state.screen_open = true;
        state.block_screen = host.screen_pos().is_some();

        let palette_shown = ui::palette_shown(event.screen.id, self.touch.load(Ordering::Relaxed));
        let indices = if palette_shown {
            self.palette_indices(&state.search)
        } else {
            Vec::new()
        };
        let items = self.panel.lock().unwrap();
        let palette = palette_shown
            .then(|| ui::palette(state.gui, window, indices.len(), state.palette_page))
            .flatten();
        if let Some(palette) = &palette {
            state.palette_page = palette.page;
            ui::draw_palette(
                &mut *event.draw,
                palette,
                &items,
                &indices,
                mouse,
                &state.search,
                state.search_focus,
            );
        }

        // The bookmark column stands on its own: it needs no target.
        if !state.bookmarks.is_empty() {
            let bars = ui::bookmarks(window, state.bookmarks.len(), state.bookmark_row);
            let icons: Vec<Option<ItemStack>> = state
                .bookmarks
                .iter()
                .skip(state.bookmark_row * ui::BOOKMARK_COLUMNS)
                .take(bars.slots.len())
                .map(|id| state.lookup.stack(id))
                .collect();
            ui::draw_bookmarks(&mut *event.draw, &bars, &icons, mouse, state.editing);
        }

        if !state.open || state.target.is_none() {
            if let Some(palette) = &palette
                && Self::setting_bool(host, TOOLTIPS, true)
                && let Some(cell) = ui::palette_at(palette, mouse)
                && let Some(stack) = indices.get(cell).and_then(|index| items.get(*index))
            {
                let name = host.hover_name(stack);
                ui::tooltip(&mut *event.draw, &name, mouse);
            }
            return;
        }
        let entry = state.current.get(state.page).cloned();
        let cells = entry.as_ref().map_or(Cells::Grid, |entry| entry.cells);
        let layout = ui::Layout::new(
            window,
            state.gui,
            cells,
            state.tabs.len(),
            state.bookmarks.len(),
            state.bookmark_row,
        );
        let icons: Vec<Option<ItemStack>> = state
            .tabs
            .iter()
            .map(|(kind, _)| tab_stack(&state, kind))
            .collect();
        let title = state
            .target
            .as_ref()
            .map(|stack| host.hover_name(stack))
            .unwrap_or_default();
        let mode_label = match state.mode {
            Mode::Recipes => "配方",
            Mode::Uses => "用途",
        };
        let hidden: Vec<bool> = entry
            .as_ref()
            .map(|entry| {
                (0..entry.slots.len())
                    .map(|cell| state.hidden_cells.contains(&(entry.id.clone(), cell)))
                    .collect()
            })
            .unwrap_or_default();
        let bookmarked = state.bookmarks.iter().any(|id| *id == state.target_id);
        let plus_fits = entry.as_ref().is_none_or(|entry| plus_fits(&state, entry));
        ui::draw(
            &mut *event.draw,
            &layout,
            entry.as_ref(),
            &icons,
            state.tab,
            state.page,
            state.current.len(),
            mouse,
            &title,
            mode_label,
            &hidden,
            state.editing,
            state.can_back(),
            state.can_forward(),
            bookmarked,
            plus_fits,
            state.creative,
        );
        // JEI's fuel and compostable info on the title line: how long this item
        // burns in a furnace, and its chance to raise a composter.
        if let Some(stack) = state.target.as_ref() {
            let item = stack.item();
            let mut note = String::new();
            if let Some(ticks) = host.item_burn_time(item) {
                note.push_str(&format!("⛽ {:.1}s", ticks as f32 / 20.0));
            }
            if let Some(chance) = host.item_compost_chance(item) {
                if !note.is_empty() {
                    note.push_str("  ");
                }
                note.push_str(&format!("♻ {:.0}%", chance * 100.0));
            }
            if !note.is_empty() {
                let width = event.draw.text_width(&note);
                event.draw.text(
                    &note,
                    [
                        layout.frame[0] + layout.frame[2] - width - 24.0 - 40.0,
                        layout.frame[1] + 6.0,
                    ],
                    0xFF7A7A7A,
                    false,
                );
            }
        }
        if let Some((text, until)) = state.notice.clone() {
            if host.millis() < until {
                let width = event.draw.text_width(&text);
                event.draw.text(
                    &text,
                    [
                        layout.frame[0] + (layout.frame[2] - width) / 2.0,
                        layout.frame[1] + layout.frame[3] + 4.0,
                    ],
                    0xFFFFFFFF,
                    true,
                );
            } else {
                state.notice = None;
            }
        }
        if state.current.is_empty() {
            let note = if state.tabs.is_empty() {
                "没有配方"
            } else {
                "这一页没有配方"
            };
            let width = event.draw.text_width(note);
            event.draw.text(
                note,
                [
                    layout.frame[0] + (layout.frame[2] - width) / 2.0,
                    layout.frame[1] + layout.frame[3] / 2.0 - 4.0,
                ],
                ui::MUTED,
                false,
            );
        }
        // The tooltip of the palette item, then of the page's slot, under the pointer.
        if Self::setting_bool(host, TOOLTIPS, true)
            && let Some(palette) = &palette
            && let Some(cell) = ui::palette_at(palette, mouse)
            && let Some(stack) = indices.get(cell).and_then(|index| items.get(*index))
        {
            let name = host.hover_name(stack);
            ui::tooltip(&mut *event.draw, &name, mouse);
        }
        if Self::setting_bool(host, TOOLTIPS, true)
            && let Some(entry) = &entry
        {
            let mut shown: Option<ItemStack> = None;
            for (rect, cell) in &layout.cells {
                if ui::contains(*rect, mouse) {
                    shown = entry.slots.get(*cell).cloned().flatten();
                }
            }
            if ui::contains(layout.output, mouse) {
                shown = entry.output.clone();
            }
            if let Some(stack) = shown {
                let name = host.hover_name(&stack);
                ui::tooltip(&mut *event.draw, &name, mouse);
            }
        }
    }

    /// The mouse's press, at the pointer.
    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        // A touch's tap comes back to the screen as a synthetic mouse press;
        // the touch hook already answered it.
        let mut state = self.state.lock().unwrap();
        if state.ui_finger || host.millis() < state.eat_mouse_until {
            return Flow::Cancel;
        }
        state.last_mouse_click = (host.millis(), event.screen.mouse);
        drop(state);
        self.click_at(host, event.screen.mouse, event.button as u8, shift(event.modifiers))
    }

    /// The wheel turns the page over the recipe, and the bookmark column over
    /// its rows.
    fn screen_mouse_scrolled_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        let mut state = self.state.lock().unwrap();
        let mouse = event.screen.mouse;
        if ui::palette_shown(state.screen_id, self.touch.load(Ordering::Relaxed)) {
            let items = self.panel.lock().unwrap();
            if let Some(palette) =
                ui::palette(state.gui, event.screen.rect, items.len(), state.palette_page)
                && palette.inside(mouse)
            {
                if event.scroll[1] < 0.0 {
                    state.palette_page = (palette.page + 1).min(palette.pages - 1);
                } else {
                    state.palette_page = palette.page.saturating_sub(1);
                }
                return Flow::Cancel;
            }
        }
        if !state.bookmarks.is_empty() {
            let bars = ui::bookmarks(event.screen.rect, state.bookmarks.len(), state.bookmark_row);
            if ui::contains(bars.frame, mouse) {
                let down = event.scroll[1] < 0.0;
                if down && state.bookmark_row < state.bookmark_rows() {
                    state.bookmark_row += 1;
                } else if !down && state.bookmark_row > 0 {
                    state.bookmark_row -= 1;
                }
                return Flow::Cancel;
            }
        }
        if !state.open || state.target.is_none() {
            return Flow::Continue;
        }
        let entry = state.current.get(state.page).cloned();
        let cells = entry.as_ref().map_or(Cells::Grid, |entry| entry.cells);
        let layout = ui::Layout::new(
            event.screen.rect,
            state.gui,
            cells,
            state.tabs.len(),
            state.bookmarks.len(),
            state.bookmark_row,
        );
        if !layout.inside(mouse) {
            return Flow::Continue;
        }
        if event.scroll[1] > 0.0 {
            if state.page > 0 {
                state.page -= 1;
            }
        } else if state.page + 1 < state.current.len() {
            state.page += 1;
        }
        Flow::Cancel
    }

    /// Escape closes the page, as it closes JEI's, leaving the screen open; the
    /// arrows page and Backspace walks the lookup back.
    fn screen_key_pressed_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        let mut state = self.state.lock().unwrap();
        if ui::palette_shown(state.screen_id, self.touch.load(Ordering::Relaxed))
            && state.search_focus
        {
            match event.key {
                "key.keyboard.backspace" => {
                    state.search.pop();
                    state.palette_page = 0;
                    return Flow::Cancel;
                }
                "key.keyboard.escape" => {
                    state.search_focus = false;
                    return Flow::Cancel;
                }
                key => {
                    // The character itself comes from `screen_char_typed_pre`,
                    // which also receives IME commits and non-Latin scripts.
                    // Cancel the key so the screen cannot act on it while the
                    // search field has focus; the character still arrives.
                    let printable = key.strip_prefix("key.keyboard.").map_or(false, |name| {
                        matches!(
                            name,
                            "space" | "minus" | "period" | "slash" | "semicolon" | "apostrophe"
                        ) || name.chars().count() == 1
                    });
                    if printable {
                        return Flow::Cancel;
                    }
                }
            }
        }
        if !state.open {
            return Flow::Continue;
        }
        match event.key {
            "key.keyboard.escape" => {
                if state.editing {
                    state.editing = false;
                } else {
                    state.open = false;
                }
                Flow::Cancel
            }
            "key.keyboard.right" => {
                if state.page + 1 < state.current.len() {
                    state.page += 1;
                }
                Flow::Cancel
            }
            "key.keyboard.left" => {
                if state.page > 0 {
                    state.page -= 1;
                }
                Flow::Cancel
            }
            "key.keyboard.backspace" => {
                state.pending.push(Pending::Travel(-1));
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    /// Text for the mod's own search field. A key's name only carries a
    /// physical key, so it cannot spell a non-Latin character or an IME
    /// commit; the character hook can, and also gives the ASCII ones.
    fn screen_char_typed_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        let mut state = self.state.lock().unwrap();
        if ui::palette_shown(state.screen_id, self.touch.load(Ordering::Relaxed))
            && state.search_focus
        {
            state.search.push(event.c);
            state.palette_page = 0;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// The screen closed: the page, its queued lookups and every touch state go
    /// with it, so nothing invisible answers a touch in the world afterwards.
    fn screen_closing(&self, _: &dyn ClientHost, _: &mut ScreenClosingEvent<'_>) {
        let mut state = self.state.lock().unwrap();
        state.screen_open = false;
        state.open = false;
        state.target = None;
        state.target_id.clear();
        state.search_focus = false;
        state.editing = false;
        state.pending.clear();
        state.fingers.clear();
        state.ui_finger = false;
        state.eat_mouse_until = 0;
        state.notice = None;
        state.creative = false;
        state.creative_screen = false;
    }
}
