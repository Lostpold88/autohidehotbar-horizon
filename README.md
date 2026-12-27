# Auto-Hide Hotbar (Horizon Port)

A clean-room Rust port of [Auto-Hide Hotbar](https://github.com/peterservices/AutoHideHotbar) 3.1.2 (MIT) for Horizon.
Automatically dims or hides Minecraft's HUD elements when they haven't changed recently, helping reduce OLED burn-in and keeping the screen clean.

Built against Horizon SDK `050b30414bdb49c022cc73e0bcdee6af25f6ea6a` (API 0.2).

## Features

- **Per-element inactivity modes** (`Do Nothing`, `Decrease Opacity`, `Hide`): hotbar, health, hunger, armor, and experience bar.
- **Configurable timings**: hotbar timeout (250 ms steps) and tick timeouts for health, hunger, armor, and experience (5-tick steps).
- **Fine-grained opacity**: 1% steps for hotbar background, selection outline, item icons (`hotbar_items_opacity`), status bars, locator bar (`locator_opacity`), and effect backgrounds.
- **Health & hunger thresholds**: keep bars visible when below a configured percentage, or switch to `Only Below Percent`.
- **Air bubbles & effects filtering**: hide or dim air bubbles; filter ambient (beacon/conduit), infinite (`duration == -1`), all status effect icons, or specific effect IDs via `effects_blacklist` (`SettingKind::TextList`).
- **Contextual bar awareness**: distinguishes the experience bar, mount jump bar (`hide_jump_bar_idle` hides the bar while not charging), and locator bar (`Show`, `Opacity`, `NoBackground`, `OpacityAndNoBackground`, and `Hide` modes using `client_session().client_waypoints()` and `camera()`).
- **Held item tooltips**: toggleable (shown by default).
- **Inventory stats**: keeps status rows visible while the inventory screen is open, plus an optional compact text stats overlay beside the inventory (HP, Food, Armor, Air when below max, Level).
- **Built-in settings UI**: grouped into **Hotbar**, **Status bars**, **Contextual bars & effects**, and **Inventory & reset** under **Options → Mods → Auto-Hide Hotbar → Config** (English and German translations included).

## Differences from the original

- **No MidnightLib or Architectury**: configuration uses Horizon's built-in mod settings API (`Registrar::register_setting`).
- **Hotbar item icon tinting**: dimmed hotbar redraws tint the background, selection frame, offhand slot sprites, and item icons (via `gui_draw_item_tinted`) independently with `hotbar_bg_opacity`, `hotbar_sel_opacity`, and `hotbar_items_opacity`.
- **Contextual bar modes**: `current_contextual_bar()` and `jump_riding_scale()` separate the experience bar, mount jump bar (`hide_jump_bar_idle`), and locator bar (`Show`, `Opacity`, `NoBackground`, `OpacityAndNoBackground`, and `Hide`). Custom locator bar redraws use the vanilla `hud/locator_bar_dot/default_0..3` distance sprites (since mods do not read `waypoint_style/*.json`).
- **Effect row grouping**: filtered status effects split into vanilla's beneficial (`y = 1`) and harmful/neutral (`y = 27`) rows using `EffectKey::category(host)`, with vanilla's expiring-blink alpha and configured background opacity.
- **Hotbar millisecond timer**: uses real monotonic milliseconds from `host.millis()` on both ticks and draw calls.
- **Defaults**: exact default timings, thresholds, and opacities were not specified in the original's README/lang files and are documented as `assumed` in [PORT.md](PORT.md).
- **Build & test status**: unit tests cover the pure rules in `src/rules.rs`, `cargo clippy --all-targets -- -D warnings` is clean, and the built `.hmod` passes `cargo horizon-mod check` and `fits` for `050b304`; the updated `050b304` build has not yet been played in-game.

## Build & Check

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo horizon-mod check --uses
cargo horizon-mod build --wasm
```

## Credits & Licence

MIT License — see [LICENSE](LICENSE) and [NOTICE](NOTICE).
Original project by Ticataco (peterservices) and AlphaYT (OLED Saver). Written clean-room without reading or decompiling the original Java source.
