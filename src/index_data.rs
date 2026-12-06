//! The pack's recipes, generated from vanilla, Farmer's Delight and Twilight
//! Forest data by `work/gen_index.py`: one recipe a line, so a phone can parse
//! it over several ticks instead of asking the engine for a whole kind at once.

pub const INDEX: &str = include_str!("index.tsv");
