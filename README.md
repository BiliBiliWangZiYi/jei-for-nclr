# JEI 物品管理器 for NCLR

Port of [JEI 物品管理器](https://github.com/mezz/JustEnoughItems) to the Horizon mod API, built for the current NCLR engine (`69ab572` + NCLR's 45 iOS patches + NclRf's engine series).

- Mod id: `jei`
- Version: `0.8.2`
- License: `MIT` — the upstream license file is included verbatim in this repository.
- Credits: Original Just Enough Items by mezz; ported to Horizon.

JEI-style item manager for Horizon: every item in a panel beside the container screens, with search, recipes and uses, a recipe page of its own and creative give. Shows vanilla and mod recipe types, including Farmer's Delight's cooking pot and cutting board when the game exposes them, and picks up kinds other mods declare or that jei-recipe-kinds.txt names. Draws its own panel in creative mode and after the first touch, so a creative screen and a finger can browse recipes too.

## Build

Place this directory at `sdk-tree/mods/jei/` in a Horizon SDK checkout, then:

```sh
cargo-horizon-mod build --wasm
```

The relative path dependency in `Cargo.toml` expects the SDK's `crates/horizon-mod-api`.
