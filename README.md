# Auto-Hide Hotbar (Horizon Port)

A clean-room Rust port of [Auto-Hide Hotbar](https://github.com/peterservices/AutoHideHotbar) 3.1.2 (MIT) for Horizon.
Automatically dims or hides Minecraft's HUD elements when they haven't changed recently, helping reduce OLED burn-in and keeping the screen clean.

Built against Horizon SDK `fe2aeab55844548807f4d4569ef6d4eae54906b1` (API 0.2).

## Features

- **Per-element inactivity modes** (`Do Nothing`, `Decrease Opacity`, `Hide`): hotbar, health, hunger, armor, and experience bar.
- **Configurable timings**: hotbar timeout (ms) and tick timeouts for health, hunger, armor, and experience.
- **Health & hunger thresholds**: keep bars visible when below a configured percentage, or switch to `Only Below Percent`.
- **Air bubbles & effects filtering**: hide or dim air bubbles; filter ambient (beacon/conduit), infinite (`duration == -1`), or all status effect icons, with configurable background opacity.
- **Contextual bar awareness**: distinguishes the experience bar, mount jump bar (`hide_jump_bar_idle` hides the bar while not charging), and locator bar (`Hide` mode).
- **Held item tooltips**: toggleable (shown by default).
- **Inventory stats**: keeps status rows visible while the inventory screen is open, plus an optional compact text stats overlay beside the inventory.
- **Built-in settings UI**: configured under **Options → Mods → Auto-Hide Hotbar → Config** (English and German translations included).

## Differences from the original

- **No MidnightLib or Architectury**: configuration uses Horizon's built-in mod settings API (`Registrar::register_setting`).
- **Hotbar item icon tinting**: dimmed hotbar redraws tint the background, selection frame, offhand slot sprites, and item icons (via `gui_draw_item_tinted`, using `bg_alpha.max(sel_alpha)` so items stay visible whenever either background or selection is shown).
- **Contextual bar modes**: `current_contextual_bar()` and `jump_riding_scale()` separate the experience bar, mount jump bar (`hide_jump_bar_idle`), and locator bar (`Hide` mode). The locator bar's `Opacity`, `NoBackground`, and `OpacityAndNoBackground` modes currently leave vanilla's locator bar untouched (`Flow::Continue`).
- **Effect row grouping**: filtered status effects draw in one row in the top-right corner with vanilla's expiring-blink alpha and configured background opacity.
- **Hotbar millisecond timer**: uses real monotonic milliseconds from `host.millis()` on both ticks and draw calls.
- **Defaults**: exact default timings, thresholds, and opacities were not specified in the original's README/lang files and are documented as `assumed` in [PORT.md](PORT.md).
- **Build & test status**: unit tests cover the pure rules in `src/rules.rs`, `cargo clippy --all-targets -- -D warnings` is clean, and the built `.hmod` passes `cargo horizon-mod check` and `fits` for `fe2aeab`; the updated `fe2aeab` build has not yet been played in-game.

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
