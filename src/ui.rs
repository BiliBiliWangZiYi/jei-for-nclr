//! The page's geometry and painting: JEI's grey panel with tabs above it, a
//! grid, an arrow, an output, page and history buttons, and the bookmark
//! column along the screen's left edge.
use crate::index::Cells;
use mod_api::{DrawContext, ItemStack, Text};

/// A slot's side in GUI pixels, as the game's own are.
pub const CELL: f32 = 18.0;
/// The page's width, beside its window.
const WIDTH: f32 = 176.0;
const WIDE_WIDTH: f32 = 190.0;
const HEIGHT: f32 = 120.0;
const TAB_W: f32 = 24.0;
const TAB_H: f32 = 22.0;
const BUTTON: f32 = 14.0;

/// The bookmark column's slots: two wide, eight tall, as many as fit beside a
/// window without covering it.
pub const BOOKMARK_COLUMNS: usize = 2;
pub const BOOKMARK_ROWS: usize = 8;
const BOOKMARK_STEP: f32 = 20.0;

pub const PANEL: u32 = 0xFFC6C6C6;
pub const BORDER: u32 = 0xFF555555;
pub const SLOT: u32 = 0xFF8B8B8B;
pub const SLOT_LIGHT: u32 = 0xFFFFFFFF;
pub const SLOT_DARK: u32 = 0xFF373737;
pub const TEXT: u32 = 0xFF3F3F3F;
pub const MUTED: u32 = 0xFF7A7A7A;
pub const OFF: u32 = 0xFF9A9A9A;

/// Where everything on the page sits this frame.
pub struct Layout {
    pub frame: [f32; 4],
    pub tabs: Vec<[f32; 4]>,
    /// Each input slot and the entry cell it shows.
    pub cells: Vec<([f32; 4], usize)>,
    pub output: [f32; 4],
    pub arrow: [f32; 4],
    pub prev: [f32; 4],
    pub next: [f32; 4],
    pub plus: [f32; 4],
    pub back: [f32; 4],
    pub edit: [f32; 4],
    pub hist_back: [f32; 4],
    pub hist_forward: [f32; 4],
    pub bookmark: [f32; 4],
}

impl Layout {
    /// The page laid out over `window`, the open screen's own panel, kept
    /// inside a `gui` sized screen: a small screen or a larger GUI size moves
    /// the page in rather than letting it hang off the edge.
    pub fn new(
        window: [f32; 4],
        gui: [f32; 2],
        cells: Cells,
        tabs: usize,
        _bookmarks: usize,
        _row: usize,
    ) -> Self {
        let width = if cells == Cells::Three {
            WIDE_WIDTH
        } else {
            WIDTH
        };
        let centre = window[0] + window[2] / 2.0;
        let max_x = (gui[0] - width - 4.0).max(4.0);
        // Clear the bookmark column at the screen's left when there is room.
        let min_x = 50.0_f32.min(max_x);
        let x = (centre - width / 2.0).round().clamp(min_x, max_x);
        let y = (window[1] + window[3] / 2.0 - HEIGHT / 2.0)
            .round()
            .clamp(TAB_H + 2.0, (gui[1] - HEIGHT - 4.0).max(TAB_H + 2.0));
        let frame = [x, y, width, HEIGHT];

        let mut tab_rects = Vec::with_capacity(tabs);
        // A page may offer more kinds than there are stations in one row; the
        // extra rows stack upward, so a mod's own station still gets a tab.
        let per_row = (((width - 8.0) / (TAB_W + 1.0)).floor() as usize).max(1);
        for index in 0..tabs {
            let row = index / per_row;
            let column = index % per_row;
            let tx = frame[0] + 4.0 + column as f32 * (TAB_W + 1.0);
            let ty = frame[1] - TAB_H + 2.0 - row as f32 * (TAB_H - 2.0);
            tab_rects.push([tx, ty, TAB_W, TAB_H]);
        }

        let left = frame[0] + 30.0;
        let top = frame[1] + 26.0;
        let mut rects = Vec::new();
        match cells {
            Cells::Grid => {
                for row in 0..3 {
                    for column in 0..3 {
                        let cx = left + column as f32 * CELL;
                        let cy = top + row as f32 * CELL;
                        rects.push(([cx, cy, CELL, CELL], row * 3 + column));
                    }
                }
            }
            Cells::One => rects.push(([left, top + CELL, CELL, CELL], 0)),
            Cells::Three => {
                for index in 0..3 {
                    let cx = left + index as f32 * (CELL + 12.0);
                    rects.push(([cx, top + CELL, CELL, CELL], index));
                }
            }
        }

        let grid_w = match cells {
            Cells::Grid => 3.0 * CELL,
            Cells::One => CELL,
            Cells::Three => 3.0 * (CELL + 12.0) - 12.0,
        };
        let mid = top + 27.5;
        let arrow = [left + grid_w + 4.0, mid - 6.0, 22.0, 12.0];
        let output = [arrow[0] + arrow[2] + 2.0, mid - 9.0, CELL, CELL];

        let bottom = frame[1] + HEIGHT - 20.0;
        let next = [frame[0] + width - 8.0 - BUTTON, bottom, BUTTON, BUTTON];
        let prev = [next[0] - BUTTON - 2.0, bottom, BUTTON, BUTTON];
        let plus = [output[0] + CELL + 6.0, output[1], BUTTON, BUTTON];
        let back = [frame[0] + 6.0, bottom, 34.0, BUTTON];
        let edit = [back[0] + back[2] + 2.0, bottom, 26.0, BUTTON];
        let hist_back = [edit[0] + edit[2] + 4.0, bottom, BUTTON, BUTTON];
        let hist_forward = [hist_back[0] + BUTTON + 1.0, bottom, BUTTON, BUTTON];
        let bookmark = [frame[0] + width - 20.0, frame[1] + 4.0, BUTTON, BUTTON];

        Self {
            frame,
            tabs: tab_rects,
            cells: rects,
            output,
            arrow,
            prev,
            next,
            plus,
            back,
            edit,
            hist_back,
            hist_forward,
            bookmark,
        }
    }

    pub fn inside(&self, at: [f32; 2]) -> bool {
        contains(self.frame, at)
    }
}

/// The bookmark column along the screen's left edge.
pub struct BookmarkBar {
    pub frame: [f32; 4],
    pub slots: Vec<[f32; 4]>,
}

/// The column for `count` bookmarks, its first shown row `row`.
pub fn bookmarks(window: [f32; 4], count: usize, row: usize) -> BookmarkBar {
    let width = BOOKMARK_COLUMNS as f32 * BOOKMARK_STEP + 4.0;
    let rows = count.div_ceil(BOOKMARK_COLUMNS).clamp(1, BOOKMARK_ROWS);
    let height = rows as f32 * BOOKMARK_STEP + 4.0;
    let frame = [
        4.0,
        (window[1] + window[3] / 2.0 - height / 2.0).round().max(4.0),
        width,
        height,
    ];
    let mut slots = Vec::new();
    for index in 0..(BOOKMARK_COLUMNS * BOOKMARK_ROWS) {
        let shown = row * BOOKMARK_COLUMNS + index;
        if shown >= count {
            break;
        }
        let column = index % BOOKMARK_COLUMNS;
        let line = index / BOOKMARK_COLUMNS;
        let x = frame[0] + 2.0 + column as f32 * BOOKMARK_STEP;
        let y = frame[1] + 2.0 + line as f32 * BOOKMARK_STEP;
        slots.push([x, y, CELL, CELL]);
    }
    BookmarkBar { frame, slots }
}

pub fn contains(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

fn slot_background(draw: &mut dyn DrawContext, rect: [f32; 4]) {
    draw.fill(rect, SLOT);
    draw.fill(
        [rect[0] + 1.0, rect[1] + 1.0, rect[2] - 2.0, rect[3] - 2.0],
        SLOT_DARK,
    );
    draw.fill(
        [rect[0] + 1.0, rect[1] + 1.0, rect[2] - 3.0, rect[3] - 3.0],
        SLOT,
    );
}

fn button(draw: &mut dyn DrawContext, rect: [f32; 4], label: &str, hovered: bool, on: bool) {
    let face = if on {
        0xFFA8C6E8
    } else if hovered {
        0xFFE0E0E0
    } else {
        0xFFB0B0B0
    };
    draw.fill(rect, BORDER);
    draw.fill(
        [rect[0] + 1.0, rect[1] + 1.0, rect[2] - 2.0, rect[3] - 2.0],
        face,
    );
    draw.fill(
        [rect[0] + 1.0, rect[1] + 1.0, rect[2] - 2.0, 1.0],
        SLOT_LIGHT,
    );
    let width = draw.text_width(label);
    draw.text(
        label,
        [
            rect[0] + (rect[2] - width) / 2.0,
            rect[1] + (rect[3] - 8.0) / 2.0,
        ],
        TEXT,
        false,
    );
}

/// A small button that is only a glyph, greyed while it does nothing.
fn glyph(draw: &mut dyn DrawContext, rect: [f32; 4], label: &str, hovered: bool, on: bool) {
    let face = if !on {
        0xFFA0A0A0
    } else if hovered {
        0xFFE0E0E0
    } else {
        0xFFB8B8B8
    };
    draw.fill(rect, BORDER);
    draw.fill(
        [rect[0] + 1.0, rect[1] + 1.0, rect[2] - 2.0, rect[3] - 2.0],
        face,
    );
    let width = draw.text_width(label);
    draw.text(
        label,
        [
            rect[0] + (rect[2] - width) / 2.0,
            rect[1] + (rect[3] - 8.0) / 2.0,
        ],
        if on { TEXT } else { OFF },
        false,
    );
}

/// Paints the page: the panel, its tabs, the slots, the arrow and the buttons.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    draw: &mut dyn DrawContext,
    layout: &Layout,
    entry: Option<&crate::index::Entry>,
    icons: &[Option<ItemStack>],
    active_tab: usize,
    page: usize,
    pages: usize,
    mouse: [f32; 2],
    title: &str,
    mode_label: &str,
    hidden: &[bool],
    editing: bool,
    can_back: bool,
    can_forward: bool,
    bookmarked: bool,
    plus_fits: bool,
    creative: bool,
) {
    let frame = layout.frame;
    // The frame's drop shadow, then the panel with its raised edge.
    draw.fill(
        [frame[0] + 2.0, frame[1] + 2.0, frame[2], frame[3]],
        0x40000000,
    );
    draw.fill(frame, BORDER);
    draw.fill(
        [frame[0] + 2.0, frame[1] + 2.0, frame[2] - 4.0, frame[3] - 4.0],
        PANEL,
    );

    draw.text(title, [frame[0] + 30.0, frame[1] + 6.0], TEXT, false);
    let mode_width = draw.text_width(mode_label);
    draw.text(
        mode_label,
        [frame[0] + frame[2] - mode_width - 24.0, frame[1] + 6.0],
        MUTED,
        false,
    );
    draw.fill(
        [frame[0] + 4.0, frame[1] + 17.0, frame[2] - 8.0, 1.0],
        0xFF9A9A9A,
    );

    // The tabs, the active one standing proud of the frame.
    for (index, rect) in layout.tabs.iter().enumerate() {
        let active = index == active_tab;
        draw.fill(*rect, BORDER);
        draw.fill(
            [
                rect[0] + 1.0,
                rect[1] + if active { 1.0 } else { 2.0 },
                rect[2] - 2.0,
                rect[3] - 2.0,
            ],
            if active { PANEL } else { 0xFFA8A8A8 },
        );
        if let Some(Some(stack)) = icons.get(index) {
            let _ = draw.item_stack(stack, [rect[0] + 4.0, rect[1] + 3.0], 16.0);
        }
        if active {
            // The tab joins the panel: erase the seam under it.
            draw.fill(
                [rect[0] + 1.0, rect[1] + rect[3] - 2.0, rect[2] - 2.0, 2.0],
                PANEL,
            );
        }
    }

    for (rect, cell) in &layout.cells {
        slot_background(draw, *rect);
        let is_hidden = hidden.get(*cell).copied().unwrap_or(false);
        if !is_hidden
            && let Some(stack) = entry
                .and_then(|entry| entry.slots.get(*cell))
                .and_then(|slot| slot.as_ref())
        {
            let _ = draw.item_stack(stack, [rect[0] + 1.0, rect[1] + 1.0], 16.0);
        }
        if is_hidden {
            // A hidden cell keeps its place, marked, so the edit mode can undo it.
            let mark = "×";
            let width = draw.text_width(mark);
            draw.text(
                mark,
                [rect[0] + (CELL - width) / 2.0, rect[1] + (CELL - 8.0) / 2.0],
                0xFFAA3333,
                false,
            );
        } else if editing {
            // The edit mode outlines what a click would hide.
            draw.fill([rect[0], rect[1], CELL, 1.0], 0x60FFFFFF);
        }
    }

    // The arrow from the inputs to the output.
    let arrow = layout.arrow;
    let colour = 0xFF8B8B8B;
    draw.fill([arrow[0], arrow[1] + 4.0, arrow[2] - 5.0, 4.0], colour);
    for (index, width) in [(0.0, 10.0), (3.0, 6.0), (6.0, 2.0)] {
        draw.fill(
            [
                arrow[0] + arrow[2] - 6.0,
                arrow[1] + index,
                width,
                12.0 - index * 2.0,
            ],
            colour,
        );
    }

    slot_background(draw, layout.output);
    if let Some(stack) = entry.and_then(|entry| entry.output.as_ref()) {
        let _ = draw.item_stack(stack, [layout.output[0] + 1.0, layout.output[1] + 1.0], 16.0);
        if stack.count() > 1 {
            let label = stack.count().to_string();
            let width = draw.text_width(&label);
            draw.text(
                &label,
                [
                    layout.output[0] + CELL - width - 1.0,
                    layout.output[1] + CELL - 9.0,
                ],
                0xFFFFFFFF,
                true,
            );
        }
    }

    if let Some(time) = entry.and_then(|entry| entry.time) {
        let seconds = format!("{:.1}s", time as f32 / 20.0);
        let width = draw.text_width(&seconds);
        draw.text(
            &seconds,
            [
                layout.output[0] + CELL / 2.0 - width / 2.0,
                layout.output[1] + CELL + 1.0,
            ],
            MUTED,
            false,
        );
    }

    // The buttons: history and the bookmark star above, pages and actions below.
    glyph(
        draw,
        layout.hist_back,
        "‹",
        contains(layout.hist_back, mouse),
        can_back,
    );
    glyph(
        draw,
        layout.hist_forward,
        "›",
        contains(layout.hist_forward, mouse),
        can_forward,
    );
    button(
        draw,
        layout.bookmark,
        if bookmarked { "★" } else { "☆" },
        contains(layout.bookmark, mouse),
        bookmarked,
    );
    button(draw, layout.prev, "<", contains(layout.prev, mouse), true);
    button(draw, layout.next, ">", contains(layout.next, mouse), true);
    // The engine can only place a recipe it has; a compatibility entry has no
    // id it knows, so its page shows no "+".
    if entry.is_none_or(|entry| !entry.id.starts_with("jei-compat:")) {
        button(draw, layout.plus, "+", contains(layout.plus, mouse), plus_fits);
        if !plus_fits {
            // The player's own inventory has a 2×2 grid: JEI says so instead of
            // a button that does nothing. A page opened in creative has no grid
            // at all, and says that instead.
            let hint = if creative { "创造模式" } else { "需工作台" };
            let width = draw.text_width(hint);
            draw.text(
                hint,
                [
                    layout.output[0] + CELL / 2.0 - width / 2.0,
                    layout.output[1] + CELL + 2.0,
                ],
                MUTED,
                false,
            );
        }
    }
    button(draw, layout.back, "返回", contains(layout.back, mouse), false);
    button(draw, layout.edit, "编辑", contains(layout.edit, mouse), editing);
    let counter = format!("{}/{}", page + 1, pages.max(1));
    let width = draw.text_width(&counter);
    draw.text(
        &counter,
        [
            layout.prev[0] - width - 4.0,
            layout.prev[1] + (BUTTON - 8.0) / 2.0,
        ],
        TEXT,
        false,
    );
}

/// The bookmark column: its frame, its slots, the items, and the pointer's
/// slot lit.
pub fn draw_bookmarks(
    draw: &mut dyn DrawContext,
    bars: &BookmarkBar,
    icons: &[Option<ItemStack>],
    mouse: [f32; 2],
    editing: bool,
) {
    draw.fill(bars.frame, BORDER);
    draw.fill(
        [
            bars.frame[0] + 1.0,
            bars.frame[1] + 1.0,
            bars.frame[2] - 2.0,
            bars.frame[3] - 2.0,
        ],
        0xE0C6C6C6,
    );
    for (index, rect) in bars.slots.iter().enumerate() {
        slot_background(draw, *rect);
        if let Some(Some(stack)) = icons.get(index) {
            let _ = draw.item_stack(stack, [rect[0] + 1.0, rect[1] + 1.0], 16.0);
        }
        if contains(*rect, mouse) {
            draw.fill(
                [rect[0] + 1.0, rect[1] + 1.0, CELL - 2.0, CELL - 2.0],
                0x30FFFFFF,
            );
            if editing {
                draw.text("×", [rect[2] - 6.0, rect[1]], 0xFFAA3333, false);
            }
        }
    }
}

/// A tooltip under the pointer for an item of the page.
pub fn tooltip(draw: &mut dyn DrawContext, name: &str, at: [f32; 2]) {
    let _ = draw.gui_tooltip(&[Text::literal(name)], at);
}

/// Whether the mod's own item panel shows: on the creative screen always (the
/// game draws no mod panel there), and on every other container screen once a
/// touch screen has been seen.
pub fn palette_shown(screen: &str, _touch: bool) -> bool {
    screen == "creative"
}

/// The palette: JEI 1.12's item list, drawn on the creative screen (the game
/// shows no mod panel there).
///
/// Its geometry is the game's own classic panel's (`PanelStyle::Classic`): the
/// items flush with the screen's right edge, centred in their height, under a
/// row of square page buttons that always shows (they wrap around); the search
/// box at the foot of the screen under the window (or under the list when there
/// is no room below it). The columns and rows come from the room the screen
/// has, so a small screen or a larger GUI size keeps the window visible.
pub struct Palette {
    /// The panel's whole area, for clicks that hit none of its parts.
    pub frame: [f32; 4],
    pub prev: [f32; 4],
    pub next: [f32; 4],
    pub search: [f32; 4],
    /// The page row's left edge and width: the counter is centred in it.
    pub nav: (f32, f32),
    /// Each slot and the item index it shows.
    pub cells: Vec<([f32; 4], usize)>,
    pub page: usize,
    pub pages: usize,
}

impl Palette {
    /// Whether `at` is on the panel: its list's strip or the search box, which
    /// may sit under the window, away from the strip.
    pub fn inside(&self, at: [f32; 2]) -> bool {
        contains(self.frame, at) || contains(self.search, at)
    }
}

/// The page buttons' side, as JEI's own (the game's classic panel uses 20).
const PAGE_BUTTON: f32 = 20.0;
/// JEI's most columns and the least a screen must still show.
const MAX_COLUMNS: usize = 9;
const MIN_COLUMNS: usize = 3;

/// The palette for `count` items on `page` of a `gui` sized screen, beside
/// `window` (the open screen's own): none when no row fits.
pub fn palette(gui: [f32; 2], window: [f32; 4], count: usize, page: usize) -> Option<Palette> {
    let right = gui[0] - 2.0;
    let left = window[0] + window[2] + 2.0;
    let fit = (((right - left) / CELL).floor().max(0.0) as usize).min(MAX_COLUMNS);
    // No room beside the window: overlay its right edge rather than vanish,
    // as JEI does on a screen too small for the window and the list.
    let columns = fit.max(MIN_COLUMNS);
    let grid_width = columns as f32 * CELL;
    // JEI keeps the list 80 pixels wide at the least, the grid centred in it.
    let list_width = grid_width.max(4.0 * PAGE_BUTTON);
    let list_x = right - list_width;
    let x = list_x + ((list_width - grid_width) / 2.0).floor();
    let top = 2.0 + PAGE_BUTTON;
    let centred = fit >= MIN_COLUMNS && window[1] + window[3] + PAGE_BUTTON + 2.0 < gui[1];
    let foot = gui[1] - PAGE_BUTTON - if centred { 2.0 } else { 4.0 };
    let bottom = if centred { gui[1] - 2.0 } else { foot - 2.0 };
    let rows = ((bottom - top) / CELL).floor().max(0.0) as usize;
    if rows == 0 {
        return None;
    }
    let per_page = columns * rows;
    let pages = count.div_ceil(per_page).max(1);
    let page = page.min(pages - 1);
    let mut cells = Vec::new();
    for row in 0..rows {
        for column in 0..columns {
            let index = page * per_page + row * columns + column;
            if index >= count {
                break;
            }
            cells.push((
                [
                    x + column as f32 * CELL,
                    top + row as f32 * CELL,
                    CELL,
                    CELL,
                ],
                index,
            ));
        }
    }
    let (search_x, search_width) = if centred {
        (window[0], window[2])
    } else {
        (list_x, list_width)
    };
    Some(Palette {
        frame: [left.min(x), 0.0, right - left.min(x), gui[1]],
        prev: [list_x, 2.0, PAGE_BUTTON, PAGE_BUTTON],
        next: [
            list_x + list_width - PAGE_BUTTON,
            2.0,
            PAGE_BUTTON,
            PAGE_BUTTON,
        ],
        search: [search_x, foot, search_width, PAGE_BUTTON],
        nav: (list_x, list_width),
        cells,
        page,
        pages,
    })
}

/// Paints the palette as JEI's list: a page row over the items, the slot under
/// the pointer lit, and the search field at the foot. The list has no panel of
/// its own, as JEI 1.12's has none.
#[allow(clippy::too_many_arguments)]
pub fn draw_palette(
    draw: &mut dyn DrawContext,
    palette: &Palette,
    items: &[ItemStack],
    indices: &[usize],
    mouse: [f32; 2],
    search: &str,
    focused: bool,
) {
    // The page row: JEI's square buttons, its arrow icons and its page counter.
    let hovered = [contains(palette.prev, mouse), contains(palette.next, mouse)];
    let on = palette.pages > 1;
    for (index, rect) in [palette.prev, palette.next].into_iter().enumerate() {
        let lit = on && hovered[index];
        let sprite = match (on, lit) {
            (false, _) => "horizon/jei/button_disabled_v2",
            (true, true) => "horizon/jei/button_highlight_v2",
            (true, false) => "horizon/jei/button_enabled_v2",
        };
        draw.fill(rect, 0xFF8B8B8B);
        draw.gui_nine_slice(sprite, rect, u32::MAX);
        let icon = [
            "horizon/jei/icons/arrow_previous_v2",
            "horizon/jei/icons/arrow_next_v2",
        ][index];
        // JEI's own tint: grey, pale yellow under the pointer, darker when off.
        let tint = if !on {
            0xFFA0A0A0
        } else if lit {
            0xFFFFFFA0
        } else {
            0xFFE0E0E0
        };
        if !draw.sprite(
            icon,
            [0.0, 0.0, 9.0, 7.0],
            [rect[0] + 5.0, rect[1] + 6.0, 9.0, 7.0],
            Some(tint),
        ) {
            draw.text(
                if index == 0 { "<" } else { ">" },
                [rect[0] + 6.0, rect[1] + 6.0],
                0xFFFFFFFF,
                false,
            );
        }
    }
    let counter = format!("{}/{}", palette.page + 1, palette.pages);
    let width = draw.text_width(&counter);
    draw.text(
        &counter,
        [
            (palette.nav.0 + (palette.nav.1 - width) / 2.0).floor(),
            2.0 + 5.0,
        ],
        0xFFFFFFFF,
        true,
    );

    // The items: no slot background, the whole slot lit under the pointer.
    for (rect, cell) in &palette.cells {
        if let Some(index) = indices.get(*cell)
            && let Some(stack) = items.get(*index)
        {
            let _ = draw.item_stack(stack, [rect[0] + 1.0, rect[1] + 1.0], 16.0);
        }
        if contains(*rect, mouse) {
            draw.fill(*rect, 0x80FFFFFF);
        }
    }

    // The search field at the foot: JEI's own background, hint and caret.
    let field = palette.search;
    draw.fill(field, 0xFF000000);
    draw.gui_nine_slice("horizon/jei/search_background_v2", field, u32::MAX);
    let text = if search.is_empty() {
        "搜索物品".to_owned()
    } else {
        search.to_owned()
    };
    let colour = if search.is_empty() && !focused {
        0xFFA0A0A0
    } else {
        0xFFFFFFFF
    };
    draw.text(&text, [field[0] + 4.0, field[1] + 6.0], colour, false);
    if focused {
        let width = draw.text_width(&text);
        draw.fill(
            [field[0] + 5.0 + width, field[1] + 5.0, 1.0, 10.0],
            0xFFFFFFFF,
        );
    }
}

/// The item index under `at` on the palette, if any.
pub fn palette_at(palette: &Palette, at: [f32; 2]) -> Option<usize> {
    palette
        .cells
        .iter()
        .find(|(rect, _)| contains(*rect, at))
        .map(|(_, index)| *index)
}
