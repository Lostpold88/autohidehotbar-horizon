# Auto-Hide Hotbar (Horizon Port)

A clean-room Rust port of [Auto-Hide Hotbar](https://github.com/peterservices/AutoHideHotbar) 3.1.2 (MIT) for Horizon.
Automatically dims or hides Minecraft's HUD elements when they haven't changed recently, helping reduce OLED burn-in and keeping the screen clean.

Built against Horizon SDK `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`.

## Features

- **Per-element inactivity modes** (`Do Nothing`, `Decrease Opacity`, `Hide`): hotbar, health, hunger, armor, and experience bar.
- **Configurable timings**: hotbar timeout (ms) and tick timeouts for health, hunger, armor, and experience.
- **Health & hunger thresholds**: keep bars visible when below a configured percentage, or switch to `Only Below Percent`.
- **Air bubbles & effects filtering**: hide or dim air bubbles; filter ambient (beacon/conduit), infinite (`duration == -1`), or all status effect icons, with configurable background opacity.
- **Held item tooltips**: hidden by default (toggleable).
- **Inventory stats**: keeps status rows visible while the inventory screen is open, plus an optional compact text stats overlay beside the inventory.
- **Built-in settings UI**: configured under **Options → Mods → Auto-Hide Hotbar → Config** (English and German translations included).

## Differences from the original

- **No MidnightLib or Architectury**: configuration uses Horizon's built-in mod settings API (`Registrar::register_setting`).
- **Hotbar item icon tinting (SDK `7ec3f5b`)**: dimmed hotbar redraws tint the background, selection frame, and offhand slot sprites, while item icons draw un-tinted because `gui_draw_item_tinted` is only present in newer Horizon builds than SDK `7ec3f5b`.
- **Contextual bar modes (SDK `7ec3f5b`)**: `current_contextual_bar()`, `jump_riding_scale()`, and `hud_status_layout` are not yet in SDK `7ec3f5b`, so `minecraft:contextual_info_bar` currently applies the experience bar inactivity rule across the contextual bar layer. Updating the SDK pin once published will allow separate mount jump-bar and locator-bar redraws.
- **Effect row grouping (SDK `7ec3f5b`)**: filtered status effects draw in one row in the top-right corner with vanilla's expiring-blink alpha and configured background opacity.
- **Hotbar millisecond timer**: advances by 50 ms per client tick (portable across Wasm and native targets).
- **Defaults**: exact default timings, thresholds, and opacities were not specified in the original's README/lang files and are documented as `assumed` in [PORT.md](PORT.md).
- **Untested in-game**: unit tests cover the pure rules in `src/rules.rs`, and the mod has not yet been played inside a Horizon client window.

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
