//! Farmer's Delight 3.6.30's cooking-pot and cutting-board recipes.
//!
//! The Horizon port keeps these in its own Rust code and never registers
//! `farmersdelight:cooking` / `farmersdelight:cutting` as engine recipe types,
//! so `Host::recipes_of_type` gives nothing for them. JEI carries the same
//! table (the ids are the port's own, alternatives already expanded) and
//! only uses it when the engine has no recipes of the kind, so a port that
//! registers them later takes over by itself.

use crate::index::{Cells, Entry, Lookup};
use mod_api::ItemStack;

pub struct Cooking {
    pub result: &'static str,
    pub count: u32,
    pub ingredients: &'static [&'static [&'static str]],
    pub time: u32,
}

pub static COOKING: &[Cooking] = &[
    Cooking {
        result: "farmersdelight:apple_cider",
        count: 1,
        ingredients: &[&["minecraft:apple"], &["minecraft:apple"], &["minecraft:sugar"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:baked_cod_stew",
        count: 1,
        ingredients: &[&["farmersdelight:cod_slice", "minecraft:cod"], &["minecraft:potato"], &["minecraft:blue_egg", "minecraft:brown_egg", "minecraft:egg"], &["farmersdelight:tomato"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:beef_stew",
        count: 1,
        ingredients: &[&["farmersdelight:minced_beef", "minecraft:beef"], &["minecraft:carrot"], &["minecraft:potato"]],
        time: 200,
    },
    Cooking {
        result: "minecraft:beetroot_soup",
        count: 1,
        ingredients: &[&["minecraft:beetroot"], &["minecraft:beetroot"], &["minecraft:beetroot"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:bone_broth",
        count: 1,
        ingredients: &[&["minecraft:bone"], &["minecraft:brown_mushroom", "minecraft:red_mushroom", "minecraft:shelf_mushroom", "minecraft:glow_berries", "minecraft:hanging_roots", "minecraft:glow_lichen"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:cabbage_rolls",
        count: 1,
        ingredients: &[&["farmersdelight:cabbage", "farmersdelight:cabbage_leaf"], &["farmersdelight:bacon", "farmersdelight:chicken_cuts", "farmersdelight:minced_beef", "farmersdelight:mutton_chops", "minecraft:beef", "minecraft:chicken", "minecraft:mutton", "minecraft:porkchop", "minecraft:brown_mushroom", "minecraft:red_mushroom", "minecraft:shelf_mushroom", "farmersdelight:cod_slice", "farmersdelight:salmon_slice", "minecraft:cod", "minecraft:salmon", "farmersdelight:onion", "farmersdelight:tomato"]],
        time: 100,
    },
    Cooking {
        result: "farmersdelight:chicken_soup",
        count: 1,
        ingredients: &[&["farmersdelight:chicken_cuts", "minecraft:chicken"], &["minecraft:carrot"], &["farmersdelight:cabbage", "farmersdelight:cabbage_leaf"], &["farmersdelight:onion", "farmersdelight:tomato"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:cooked_rice",
        count: 1,
        ingredients: &[&["farmersdelight:rice"]],
        time: 100,
    },
    Cooking {
        result: "farmersdelight:dog_food",
        count: 1,
        ingredients: &[&["minecraft:rotten_flesh"], &["minecraft:bone_meal"], &["farmersdelight:bacon", "farmersdelight:chicken_cuts", "farmersdelight:minced_beef", "farmersdelight:mutton_chops", "minecraft:beef", "minecraft:chicken", "minecraft:mutton", "minecraft:porkchop"], &["farmersdelight:rice"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:dumplings",
        count: 2,
        ingredients: &[&["farmersdelight:wheat_dough"], &["farmersdelight:cabbage", "farmersdelight:cabbage_leaf"], &["farmersdelight:onion"], &["farmersdelight:minced_beef", "farmersdelight:chicken_cuts", "farmersdelight:bacon", "minecraft:beef", "minecraft:chicken", "minecraft:porkchop", "minecraft:brown_mushroom"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:fish_stew",
        count: 1,
        ingredients: &[&["farmersdelight:cod_slice", "farmersdelight:salmon_slice", "minecraft:cod", "minecraft:salmon"], &["farmersdelight:tomato_sauce"], &["farmersdelight:onion"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:fried_rice",
        count: 1,
        ingredients: &[&["farmersdelight:rice"], &["minecraft:blue_egg", "minecraft:brown_egg", "minecraft:egg"], &["minecraft:carrot"], &["farmersdelight:onion"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:glow_berry_custard",
        count: 1,
        ingredients: &[&["minecraft:glow_berries"], &["farmersdelight:milk_bottle"], &["minecraft:blue_egg", "minecraft:brown_egg", "minecraft:egg"], &["minecraft:sugar"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:hot_cocoa",
        count: 1,
        ingredients: &[&["farmersdelight:milk_bottle"], &["minecraft:sugar"], &["minecraft:cocoa_beans"], &["minecraft:cocoa_beans"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:mushroom_rice",
        count: 1,
        ingredients: &[&["minecraft:brown_mushroom", "minecraft:red_mushroom", "minecraft:shelf_mushroom"], &["minecraft:brown_mushroom", "minecraft:red_mushroom", "minecraft:shelf_mushroom"], &["farmersdelight:rice"], &["minecraft:carrot", "minecraft:potato"]],
        time: 200,
    },
    Cooking {
        result: "minecraft:mushroom_stew",
        count: 1,
        ingredients: &[&["minecraft:brown_mushroom", "minecraft:red_mushroom", "minecraft:shelf_mushroom"], &["minecraft:brown_mushroom", "minecraft:red_mushroom", "minecraft:shelf_mushroom"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:noodle_soup",
        count: 1,
        ingredients: &[&["farmersdelight:raw_pasta"], &["minecraft:blue_egg", "minecraft:brown_egg", "minecraft:egg"], &["minecraft:dried_kelp"], &["farmersdelight:bacon", "minecraft:porkchop"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:onion_soup",
        count: 1,
        ingredients: &[&["farmersdelight:onion"], &["farmersdelight:onion"], &["minecraft:bread"], &["farmersdelight:milk_bottle"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:pasta_with_meatballs",
        count: 1,
        ingredients: &[&["farmersdelight:minced_beef"], &["farmersdelight:raw_pasta"], &["farmersdelight:tomato_sauce"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:pasta_with_mutton_chop",
        count: 1,
        ingredients: &[&["farmersdelight:mutton_chops", "minecraft:mutton"], &["farmersdelight:raw_pasta"], &["farmersdelight:tomato_sauce"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:pumpkin_soup",
        count: 1,
        ingredients: &[&["farmersdelight:pumpkin_slice"], &["farmersdelight:cabbage", "farmersdelight:cabbage_leaf"], &["farmersdelight:bacon", "minecraft:porkchop"], &["farmersdelight:milk_bottle"]],
        time: 200,
    },
    Cooking {
        result: "minecraft:rabbit_stew",
        count: 1,
        ingredients: &[&["minecraft:potato"], &["minecraft:rabbit"], &["minecraft:carrot"], &["minecraft:brown_mushroom", "minecraft:red_mushroom", "minecraft:shelf_mushroom"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:ratatouille",
        count: 1,
        ingredients: &[&["farmersdelight:tomato"], &["farmersdelight:onion"], &["minecraft:beetroot"], &["farmersdelight:onion", "farmersdelight:tomato"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:squid_ink_pasta",
        count: 1,
        ingredients: &[&["farmersdelight:cod_slice", "farmersdelight:salmon_slice", "minecraft:cod", "minecraft:salmon"], &["farmersdelight:raw_pasta"], &["farmersdelight:tomato"], &["minecraft:ink_sac"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:stuffed_pumpkin_block",
        count: 1,
        ingredients: &[&["farmersdelight:rice"], &["farmersdelight:onion"], &["minecraft:brown_mushroom"], &["minecraft:potato"], &["minecraft:glow_berries", "minecraft:sweet_berries"], &["farmersdelight:onion", "farmersdelight:tomato"]],
        time: 400,
    },
    Cooking {
        result: "farmersdelight:tomato_sauce",
        count: 1,
        ingredients: &[&["farmersdelight:tomato"], &["farmersdelight:tomato"]],
        time: 100,
    },
    Cooking {
        result: "farmersdelight:vegetable_noodles",
        count: 1,
        ingredients: &[&["minecraft:carrot"], &["minecraft:brown_mushroom", "minecraft:red_mushroom", "minecraft:shelf_mushroom"], &["farmersdelight:raw_pasta"], &["farmersdelight:cabbage", "farmersdelight:cabbage_leaf"], &["farmersdelight:onion", "farmersdelight:tomato"]],
        time: 200,
    },
    Cooking {
        result: "farmersdelight:vegetable_soup",
        count: 1,
        ingredients: &[&["minecraft:carrot"], &["minecraft:potato"], &["minecraft:beetroot"], &["farmersdelight:cabbage", "farmersdelight:cabbage_leaf"]],
        time: 200,
    },
];

pub struct Cutting {
    pub inputs: &'static [&'static str],
    pub results: &'static [(&'static str, u32)],
}

pub static CUTTING: &[Cutting] = &[
    Cutting {
        inputs: &["minecraft:acacia_log"],
        results: &[("minecraft:stripped_acacia_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:acacia_wood"],
        results: &[("minecraft:stripped_acacia_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:allium"],
        results: &[("minecraft:magenta_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:amethyst_block"],
        results: &[("minecraft:amethyst_shard", 4)],
    },
    Cutting {
        inputs: &["farmersdelight:apple_pie"],
        results: &[("farmersdelight:apple_pie_slice", 4)],
    },
    Cutting {
        inputs: &["minecraft:azure_bluet"],
        results: &[("minecraft:light_gray_dye", 2)],
    },
    Cutting {
        inputs: &["farmersdelight:bamboo_basket"],
        results: &[("farmersdelight:canvas", 1), ("minecraft:bamboo", 1)],
    },
    Cutting {
        inputs: &["minecraft:bamboo_block"],
        results: &[("minecraft:stripped_bamboo_block", 1), ("farmersdelight:straw", 1)],
    },
    Cutting {
        inputs: &["minecraft:beef"],
        results: &[("farmersdelight:minced_beef", 2)],
    },
    Cutting {
        inputs: &["minecraft:birch_log"],
        results: &[("minecraft:stripped_birch_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:birch_wood"],
        results: &[("minecraft:stripped_birch_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:blue_orchid"],
        results: &[("minecraft:light_blue_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:bricks"],
        results: &[("minecraft:brick", 4)],
    },
    Cutting {
        inputs: &["farmersdelight:brown_mushroom_colony"],
        results: &[("minecraft:brown_mushroom", 5)],
    },
    Cutting {
        inputs: &["farmersdelight:cabbage"],
        results: &[("farmersdelight:cabbage_leaf", 2)],
    },
    Cutting {
        inputs: &["minecraft:cactus_flower"],
        results: &[("minecraft:pink_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:cake"],
        results: &[("farmersdelight:cake_slice", 7)],
    },
    Cutting {
        inputs: &["minecraft:cherry_log"],
        results: &[("minecraft:stripped_cherry_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:cherry_wood"],
        results: &[("minecraft:stripped_cherry_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:chicken"],
        results: &[("farmersdelight:chicken_cuts", 2), ("minecraft:bone_meal", 1)],
    },
    Cutting {
        inputs: &["farmersdelight:chocolate_pie"],
        results: &[("farmersdelight:chocolate_pie_slice", 4)],
    },
    Cutting {
        inputs: &["minecraft:clay"],
        results: &[("minecraft:clay_ball", 4)],
    },
    Cutting {
        inputs: &["minecraft:closed_eyeblossom"],
        results: &[("minecraft:gray_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:cod"],
        results: &[("farmersdelight:cod_slice", 2), ("minecraft:bone_meal", 1)],
    },
    Cutting {
        inputs: &["minecraft:cooked_chicken"],
        results: &[("farmersdelight:cooked_chicken_cuts", 2), ("minecraft:bone_meal", 1)],
    },
    Cutting {
        inputs: &["minecraft:cooked_cod"],
        results: &[("farmersdelight:cooked_cod_slice", 2), ("minecraft:bone_meal", 1)],
    },
    Cutting {
        inputs: &["minecraft:cooked_mutton"],
        results: &[("farmersdelight:cooked_mutton_chops", 2)],
    },
    Cutting {
        inputs: &["minecraft:cooked_salmon"],
        results: &[("farmersdelight:cooked_salmon_slice", 2), ("minecraft:bone_meal", 1)],
    },
    Cutting {
        inputs: &["minecraft:cornflower"],
        results: &[("minecraft:blue_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:crimson_hyphae"],
        results: &[("minecraft:stripped_crimson_hyphae", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:crimson_stem"],
        results: &[("minecraft:stripped_crimson_stem", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:dandelion"],
        results: &[("minecraft:yellow_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:dark_oak_log"],
        results: &[("minecraft:stripped_dark_oak_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:dark_oak_wood"],
        results: &[("minecraft:stripped_dark_oak_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:deepslate"],
        results: &[("minecraft:cobbled_deepslate", 1)],
    },
    Cutting {
        inputs: &["minecraft:golden_dandelion"],
        results: &[("minecraft:yellow_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:gravel"],
        results: &[("minecraft:gravel", 1), ("minecraft:flint", 1)],
    },
    Cutting {
        inputs: &["farmersdelight:ham"],
        results: &[("minecraft:porkchop", 2), ("minecraft:bone", 1)],
    },
    Cutting {
        inputs: &["minecraft:ink_sac"],
        results: &[("minecraft:black_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:jungle_log"],
        results: &[("minecraft:stripped_jungle_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:jungle_wood"],
        results: &[("minecraft:stripped_jungle_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["farmersdelight:kelp_roll"],
        results: &[("farmersdelight:kelp_roll_slice", 3)],
    },
    Cutting {
        inputs: &["minecraft:lily_of_the_valley"],
        results: &[("minecraft:white_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:mangrove_log"],
        results: &[("minecraft:stripped_mangrove_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:mangrove_wood"],
        results: &[("minecraft:stripped_mangrove_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:melon"],
        results: &[("minecraft:melon_slice", 9)],
    },
    Cutting {
        inputs: &["minecraft:mutton"],
        results: &[("farmersdelight:mutton_chops", 2)],
    },
    Cutting {
        inputs: &["minecraft:nether_bricks"],
        results: &[("minecraft:nether_brick", 4)],
    },
    Cutting {
        inputs: &["minecraft:oak_log"],
        results: &[("minecraft:stripped_oak_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:oak_wood"],
        results: &[("minecraft:stripped_oak_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:open_eyeblossom"],
        results: &[("minecraft:orange_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:orange_tulip"],
        results: &[("minecraft:orange_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:oxeye_daisy"],
        results: &[("minecraft:light_gray_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:pale_oak_log"],
        results: &[("minecraft:stripped_pale_oak_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:pale_oak_wood"],
        results: &[("minecraft:stripped_pale_oak_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:pink_tulip"],
        results: &[("minecraft:pink_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:poplar_log"],
        results: &[("minecraft:stripped_poplar_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:poplar_wood"],
        results: &[("minecraft:stripped_poplar_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:poppy"],
        results: &[("minecraft:red_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:porkchop"],
        results: &[("farmersdelight:bacon", 2)],
    },
    Cutting {
        inputs: &["minecraft:pumpkin"],
        results: &[("farmersdelight:pumpkin_slice", 4)],
    },
    Cutting {
        inputs: &["minecraft:pumpkin_pie"],
        results: &[("farmersdelight:pumpkin_pie_slice", 4)],
    },
    Cutting {
        inputs: &["minecraft:quartz_block"],
        results: &[("minecraft:quartz", 4)],
    },
    Cutting {
        inputs: &["farmersdelight:red_mushroom_colony"],
        results: &[("minecraft:red_mushroom", 5)],
    },
    Cutting {
        inputs: &["minecraft:red_tulip"],
        results: &[("minecraft:red_dye", 2)],
    },
    Cutting {
        inputs: &["farmersdelight:rice_panicle"],
        results: &[("farmersdelight:rice", 1), ("farmersdelight:straw", 1)],
    },
    Cutting {
        inputs: &["minecraft:salmon"],
        results: &[("farmersdelight:salmon_slice", 2), ("minecraft:bone_meal", 1)],
    },
    Cutting {
        inputs: &["farmersdelight:smoked_ham"],
        results: &[("minecraft:cooked_porkchop", 2), ("minecraft:bone", 1)],
    },
    Cutting {
        inputs: &["minecraft:spruce_log"],
        results: &[("minecraft:stripped_spruce_log", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:spruce_wood"],
        results: &[("minecraft:stripped_spruce_wood", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:stone"],
        results: &[("minecraft:cobblestone", 1)],
    },
    Cutting {
        inputs: &["farmersdelight:sweet_berry_cheesecake"],
        results: &[("farmersdelight:sweet_berry_cheesecake_slice", 4)],
    },
    Cutting {
        inputs: &["minecraft:torchflower"],
        results: &[("minecraft:orange_dye", 2)],
    },
    Cutting {
        inputs: &["minecraft:warped_hyphae"],
        results: &[("minecraft:stripped_warped_hyphae", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:warped_stem"],
        results: &[("minecraft:stripped_warped_stem", 1), ("farmersdelight:tree_bark", 1)],
    },
    Cutting {
        inputs: &["minecraft:white_tulip"],
        results: &[("minecraft:light_gray_dye", 2)],
    },
    Cutting {
        inputs: &["farmersdelight:wild_beetroots"],
        results: &[("minecraft:beetroot_seeds", 1), ("minecraft:red_dye", 1)],
    },
    Cutting {
        inputs: &["farmersdelight:wild_cabbages"],
        results: &[("farmersdelight:cabbage_seeds", 1), ("minecraft:yellow_dye", 2)],
    },
    Cutting {
        inputs: &["farmersdelight:wild_carrots"],
        results: &[("minecraft:carrot", 1), ("minecraft:light_gray_dye", 2)],
    },
    Cutting {
        inputs: &["farmersdelight:wild_onions"],
        results: &[("farmersdelight:onion", 1), ("minecraft:magenta_dye", 2), ("minecraft:lime_dye", 1)],
    },
    Cutting {
        inputs: &["farmersdelight:wild_potatoes"],
        results: &[("minecraft:potato", 1), ("minecraft:purple_dye", 2)],
    },
    Cutting {
        inputs: &["farmersdelight:wild_rice"],
        results: &[("farmersdelight:rice", 1), ("farmersdelight:straw", 1)],
    },
    Cutting {
        inputs: &["farmersdelight:wild_tomatoes"],
        results: &[("farmersdelight:tomato_seeds", 1), ("farmersdelight:tomato", 1), ("minecraft:green_dye", 1)],
    },
    Cutting {
        inputs: &["minecraft:wither_rose"],
        results: &[("minecraft:black_dye", 2)],
    },
    Cutting {
        inputs: &["farmersdelight:wooden_basket"],
        results: &[("farmersdelight:canvas", 1), ("minecraft:stick", 1)],
    },
];

/// JEI's entries for `kind`, when Farmer's Delight is installed and the
/// engine has no recipes of it: the port keeps them out of the recipe table.
pub fn entries(kind: &str, lookup: &Lookup) -> Option<Vec<Entry>> {
    // Only for this port: any of its items proves it is installed.
    let installed = ["farmersdelight:cooking_pot", "farmersdelight:cutting_board",
        "farmersdelight:rice"]
        .iter()
        .any(|id| lookup.key(id).is_some());
    if !installed {
        return None;
    }
    match kind {
        "farmersdelight:cooking" => Some(cooking_entries(lookup)),
        "farmersdelight:cutting" => Some(cutting_entries(lookup)),
        _ => None,
    }
}

fn cooking_entries(lookup: &Lookup) -> Vec<Entry> {
    let mut entries = Vec::with_capacity(COOKING.len());
    for (index, recipe) in COOKING.iter().enumerate() {
        let Some(output) = stack(lookup, recipe.result, recipe.count) else {
            continue;
        };
        let mut slots: Vec<Option<ItemStack>> = recipe
            .ingredients
            .iter()
            .map(|alternatives| alternatives.iter().find_map(|id| lookup.stack(id)))
            .collect();
        let cells = if slots.len() > 3 {
            slots.resize(9, None);
            Cells::Grid
        } else if slots.len() == 1 {
            Cells::One
        } else {
            slots.resize(3, None);
            Cells::Three
        };
        let inputs = ids(&recipe.ingredients);
        entries.push(Entry {
            id: format!("jei-compat:farmersdelight:cooking/{index}"),
            cells,
            slots,
            inputs,
            output: Some(output),
            output_id: recipe.result.to_owned(),
            time: Some(recipe.time),
        });
    }
    entries
}

fn cutting_entries(lookup: &Lookup) -> Vec<Entry> {
    let mut entries = Vec::with_capacity(CUTTING.len());
    for (index, recipe) in CUTTING.iter().enumerate() {
        let Some(input) = recipe.inputs.iter().find_map(|id| lookup.stack(id)) else {
            continue;
        };
        let inputs: Vec<String> = recipe.inputs.iter().map(|id| (*id).to_owned()).collect();
        for (result_index, (result, count)) in recipe.results.iter().enumerate() {
            let Some(output) = stack(lookup, result, *count) else {
                continue;
            };
            entries.push(Entry {
                id: format!("jei-compat:farmersdelight:cutting/{index}/{result_index}"),
                cells: Cells::One,
                slots: vec![Some(input.clone())],
                inputs: inputs.clone(),
                output: Some(output),
                output_id: (*result).to_owned(),
                time: None,
            });
        }
    }
    entries
}

fn stack(lookup: &Lookup, id: &str, count: u32) -> Option<ItemStack> {
    let key = lookup.key(id)?;
    ItemStack::new(key, count.max(1))
}

fn ids(ingredients: &[&[&str]]) -> Vec<String> {
    let mut ids: Vec<String> = ingredients
        .iter()
        .flat_map(|alternatives| alternatives.iter().map(|id| (*id).to_owned()))
        .collect();
    ids.sort();
    ids.dedup();
    ids.truncate(128);
    ids
}
