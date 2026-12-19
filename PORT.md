# Port: Auto-Hide Hotbar

- Original: Auto-Hide Hotbar 3.1.2, Fabric/NeoForge, Minecraft 26.4.1, https://github.com/peterservices/AutoHideHotbar
- Licence: MIT / MIT -> publishable (keeping LICENSE and NOTICE)
- Horizon pin: 7ec3f5b46c2cd06bff377e8080bffef3e7edff19
- Shape: wasm (same mod_api source builds natively too)
- Scope of this version: Clean-room port of inactivity hiding/dimming for hotbar, health, hunger, armor, air bubbles, XP bar, status effects, held item tooltips, and inventory stats overlay, configured through Horizon's Options > Mods screen.

## Behaviour

Evidence: `observed:` `data:` `docs:` `author:` `vanilla:` `assumed:`.
Status: `todo`, `coded` (written, nothing shows the game calls it), `done` (a test fires its hook, or it was played),
`adapted` (differs from the original, or may), `blocked` (Horizon lacks something), `dropped` (left out on purpose).
Proof: `rule:test_name`, `host:test_name`, `played:BUILD what was seen`.

| ID | Behaviour | Evidence | Horizon home | Proof | Status |
|---|---|---|---|---|---|
| B1 | Hotbar enters inactive state after `hotbarActiveMilliseconds` without slot/inventory/offhand change; supports Nothing / Opacity / Hide | docs:README.md, data:en_us.json | `gui_layer_pre` (`minecraft:hotbar`), `local_player().selected_slot()/inventory_slots()`, `local_held_stack` | rule:hotbar_activity_and_timeout | adapted |
| B2 | Health bar inactivity mode (Nothing / Opacity / Hide), `healthActiveTicks`, `activeWhenHealthFallsBelowPercent`, `healthActivityTrigger` (`All` / `OnlyBelowPercent`) | docs:README.md, data:en_us.json | `health_hud` hook (`HealthInputs`) | rule:health_triggers_and_thresholds | coded |
| B3 | Hunger bar inactivity mode (Nothing / Opacity / Hide), `foodActiveTicks`, `activeWhenHungerFallsBelowPercent`, `hungerActivityTrigger` (`All` / `OnlyBelowPercent`) | docs:README.md, data:en_us.json | `health_hud` hook (`HealthInputs`) | rule:hunger_triggers_and_thresholds | coded |
| B4 | Armor bar inactivity mode (Nothing / Opacity / Hide), `armorActiveTicks` | docs:README.md, data:en_us.json | `health_hud` hook (`HealthInputs`) | rule:armor_timeout | coded |
| B5 | Air bubbles display mode (`Show` / `Opacity` / `Hide`) | data:en_us.json | `health_hud` hook (`HealthInputs`) | rule:air_display_mode | coded |
| B6 | Experience bar inactivity mode (Nothing / Opacity / Hide), `experienceActiveTicks` | docs:README.md, data:en_us.json | `gui_layer_pre` (`minecraft:contextual_info_bar`), `player.experience()` | rule:experience_timeout | adapted |
| B7 | Mount jump/dash bar only shows when charging / powering up | docs:README.md | Missing `jump_riding_scale()` / `current_contextual_bar()` in SDK `7ec3f5b` | | blocked |
| B8 | Locator bar display mode (`Show` / `Opacity` / `NoBackground` / `OpacityAndNoBackground` / `Hide`) | data:en_us.json | Missing `current_contextual_bar()` / `hud_status_layout` in SDK `7ec3f5b` | | blocked |
| B9 | Effects hiding mode (`Never`, `Ambient`, `Infinite`, `AmbientAndInfinite`, `All`) and `effectsBackgroundOpacity` | docs:README.md, data:en_us.json | `gui_layer_pre` (`minecraft:effects`), `living_effects()` | rule:effects_filtering | adapted |
| B10 | Hide held item tooltips (`showHeldItemTooltips`, default off) | docs:README.md, data:en_us.json | `gui_layer_pre` (`minecraft:selected_item_name`) | | coded |
| B11 | Stats visible while inventory is open; optional custom text stats overlay (`showCustomStatsDisplay`) | docs:README.md, data:en_us.json | `screen_render_post`, `observed_screen_id()` | rule:inventory_stats_formatting | coded |
| B12 | Opacity settings (`hotbarBackgroundOpacity`, `hotbarSelectionOpacity`, `hotbarStatsOpacity`, `effectsBackgroundOpacity`) | data:en_us.json | `Registrar::register_setting`, `SettingKind::Range` | rule:opacity_and_element_visibility | adapted |
| B13 | Default timings, thresholds, and opacities | assumed:not specified in README.md or en_us.json | `src/config.rs` | rule:defaults_in_range | adapted |

## Libraries

| Library | What this mod uses from it | Decision and reason |
|---|---|---|
| MidnightLib | GUI configuration screen | Replaced by Horizon's built-in `Registrar::register_setting` + `categorize_setting` (Options > Mods > Config) |
| Architectury API | Cross-loader Fabric/NeoForge abstraction | Not needed on Horizon |

## API gaps

| Rows | What is missing | Counterpart in NeoForge or Fabric | Request |
|---|---|---|---|
| B1 | `gui_draw_item_tinted` is not in SDK `7ec3f5b` (present in newer Horizon HEAD) — dimmed hotbar redraws tint background & selection sprites, while item icons draw un-tinted | RenderGuiLayerEvent / GuiGraphics alpha | Rebuild against newer SDK once published |
| B6, B7, B8 | `current_contextual_bar()`, `jump_riding_scale()`, and `hud_status_layout` are not in SDK `7ec3f5b` (present in newer Horizon HEAD) | `Gui.nextContextualInfoState` / `LocalPlayer.getJumpRidingScale` | Rebuild against newer SDK once published |
| B1 | Millisecond clock is unavailable directly on `gui_layer_pre` in wasm when `health_hud` isn't active; fallback advances by 50 ms per `client_tick_post` | `Util.getMillis()` | Use `HealthInputs.millis` when available, tick fallback otherwise |
| B9 | `living_effects()` provides `EffectKey`, `duration`, `ambient`, `show_icon` on `7ec3f5b`; effect category (beneficial/harmful) is laid out in one row | `MobEffect.isBeneficial()` | Check SDK `effect_category` when updating pin |

## Compatibility

| Build | `check` and `fits` | Tests | Played |
|---|---|---|---|
| `7ec3f5b` | built `autohidehotbar.hmod` (3,365,402 bytes, SHA-256 `528da139c97845c804cca6f3efcee21c3131b075852d2ac1239fa7f825c701ee`), `check <.hmod>` OK | 10/10 unit tests passed, clippy clean | installed in Horizon; earlier build played (opacity bug fixed) |

## Debt

| What | What goes wrong if nobody returns to it |
|---|---|
| Hotbar item icon alpha tinting in `OPACITY` mode | Item icons remain opaque while hotbar background and selection dim; resolved by updating SDK pin to a build exposing `gui_draw_item_tinted` |
| Contextual bar detection (jump bar / locator bar) on `7ec3f5b` | Without `current_contextual_bar()` / `jump_riding_scale()`, jump/locator bar redraw falls back to applying the XP inactivity rule to `contextual_info_bar` |
