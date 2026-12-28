# Port: Auto-Hide Hotbar

- Original: Auto-Hide Hotbar 3.1.2, Fabric/NeoForge, Minecraft 26.4.1, https://github.com/peterservices/AutoHideHotbar
- Licence: MIT / MIT -> publishable (keeping LICENSE and NOTICE)
- Horizon pin: 0ee5716f88bfaa425dfff7755b64244b5e99f17d
- Shape: wasm (same mod_api source builds natively too)
- Scope of this version: Clean-room port of inactivity hiding/dimming for hotbar, health, hunger, armor, air bubbles, XP bar, status effects, held item tooltips, and inventory stats overlay, configured through Horizon's Options > Mods screen.

## Behaviour

Evidence: `observed:` `data:` `docs:` `author:` `vanilla:` `assumed:`.
Status: `todo`, `coded` (written, nothing shows the game calls it), `done` (a test fires its hook, or it was played),
`adapted` (differs from the original, or may), `blocked` (Horizon lacks something), `dropped` (left out on purpose).
Proof: `rule:test_name`, `host:test_name`, `played:BUILD what was seen`.

| ID | Behaviour | Evidence | Horizon home | Proof | Status |
|---|---|---|---|---|---|
| B1 | Hotbar enters inactive state after `hotbarActiveMilliseconds` without slot/inventory/offhand change; supports Nothing / Opacity / Hide, with tinted item icons via `gui_draw_item_tinted` and monotonic `host.millis()` timing | docs:README.md, data:en_us.json | `gui_layer_pre` (`minecraft:hotbar`), `local_player().selected_slot()/inventory_slots()`, `local_held_stack`, `gui_draw_item_tinted`, `host.millis()` | rule:hotbar_activity_and_timeout | adapted |
| B2 | Health bar inactivity mode (Nothing / Opacity / Hide), `healthActiveTicks`, `activeWhenHealthFallsBelowPercent`, `healthActivityTrigger` (`All` / `OnlyBelowPercent`) | docs:README.md, data:en_us.json | `health_hud` hook (`HealthInputs`) | rule:health_triggers_and_thresholds | coded |
| B3 | Hunger bar inactivity mode (Nothing / Opacity / Hide), `foodActiveTicks`, `activeWhenHungerFallsBelowPercent`, `hungerActivityTrigger` (`All` / `OnlyBelowPercent`) | docs:README.md, data:en_us.json | `health_hud` hook (`HealthInputs`) | rule:hunger_triggers_and_thresholds | coded |
| B4 | Armor bar inactivity mode (Nothing / Opacity / Hide), `armorActiveTicks` | docs:README.md, data:en_us.json | `health_hud` hook (`HealthInputs`) | rule:armor_timeout | coded |
| B5 | Air bubbles display mode (`Show` / `Opacity` / `Hide`) | data:en_us.json | `health_hud` hook (`HealthInputs`) | rule:air_display_mode | coded |
| B6 | Experience bar inactivity mode (Nothing / Opacity / Hide), `experienceActiveTicks` (scoped to `ContextualBar::Experience`) | docs:README.md, data:en_us.json | `gui_layer_pre` (`minecraft:contextual_info_bar`), `current_contextual_bar()`, `player.experience()` | rule:experience_timeout | adapted |
| B7 | Mount jump/dash bar only shows when charging / powering up | docs:README.md | `gui_layer_pre` (`minecraft:contextual_info_bar`), `ContextualBar::JumpableVehicle`, `jump_riding_scale()` | | coded |
| B8 | Locator bar display mode (`Show` / `Opacity` / `NoBackground` / `OpacityAndNoBackground` / `Hide`) | data:en_us.json | `gui_layer_pre` (`minecraft:contextual_info_bar`), `ContextualBar::Locator`, `client_session().client_waypoints()`, `camera()` | rule:locator_mode_alphas_and_math | adapted |
| B9 | Effects hiding mode (`Never`, `Ambient`, `Infinite`, `AmbientAndInfinite`, `All`), `effectsBackgroundOpacity`, and beneficial/harmful row split | docs:README.md, data:en_us.json | `gui_layer_pre` (`minecraft:effects`), `living_effects()`, `EffectKey::category(host)` | rule:effects_filtering, rule:effect_rows_split_beneficial_and_harmful | adapted |
| B10 | Hide held item tooltips (`showHeldItemTooltips`, default on) | docs:README.md, data:en_us.json | `gui_layer_pre` (`minecraft:selected_item_name`) | | coded |
| B11 | Stats visible while inventory is open; optional custom text stats overlay (`showCustomStatsDisplay`) | docs:README.md, data:en_us.json | `screen_render_post`, `observed_screen_id()` | rule:inventory_stats_formatting | coded |
| B12 | Opacity settings (`hotbarBackgroundOpacity`, `hotbarSelectionOpacity`, `hotbarItemsOpacity`, `hotbarStatsOpacity`, `locatorOpacity`, `effectsBackgroundOpacity`) in 1% steps | data:en_us.json | `Registrar::register_setting`, `SettingKind::Range` | rule:opacity_and_element_visibility | adapted |
| B13 | Default timings, thresholds, and opacities | assumed:not specified in README.md or en_us.json | `src/config.rs` | rule:defaults_in_range | adapted |

## Libraries

| Library | What this mod uses from it | Decision and reason |
|---|---|---|
| MidnightLib | GUI configuration screen | Replaced by Horizon's built-in `Registrar::register_setting` + `categorize_setting` (Options > Mods > Config) |
| Architectury API | Cross-loader Fabric/NeoForge abstraction | Not needed on Horizon |

## API gaps

| Rows | What is missing | Counterpart in NeoForge or Fabric | Request |
|---|---|---|---|
| B8 | Custom locator bar redraw uses `hud/locator_bar_dot/default_0..3` distance sprites (no `waypoint_style/*.json` asset lookup from mods) | `WaypointStyleManager` | Optional style sprite resolution if exposed by the SDK |

## Compatibility

| Build | `check` and `fits` | Tests | Played |
|---|---|---|---|
| `0ee5716` | built `autohidehotbar-0.1.1.hmod` (4,240,480 bytes, SHA-256 `c8df6b2b10058fb464f16670d45e3ccddca10ac10bffe2dcf6c559c3e0e00865`), root `icon.png` included, `check <.hmod>` OK, `fits <.hmod>` `made for 0ee5716` | 14/14 unit tests passed, clippy clean | installed into `horizon-mods/`; releasing as `0.1.1` |
| `050b304` | built `autohidehotbar.hmod` (4,224,216 bytes, SHA-256 `2dfa1f4148c4e1fd6708ce7776fc89ffe0c73c8e6375912ce9c92a44f7ff41d9`), root `icon.png` included, `check <.hmod>` OK, `fits <.hmod>` `made for 050b304` | 14/14 unit tests passed, clippy clean | published in registry as `0.1.0` (PR #4244 merged) |
| `fe2aeab` | built `autohidehotbar.hmod` (4,123,604 bytes, SHA-256 `445da676caf96339b9efe0d698ac7e28b26896eb745316e1e49c74c6850bba7a`), `check <.hmod>` OK, `fits <.hmod>` `made for fe2aeab` | 10/10 unit tests passed, clippy clean | installed into `horizon-mods/`; not yet played on `fe2aeab` |
| `c666da0` | built `autohidehotbar.hmod` (3,833,754 bytes, SHA-256 `7847a97cd723e7193673f66d8f6bd67db8cebf45a35540ecbfd75b8355373483`), `check <.hmod>` OK, `fits <.hmod>` `made for c666da0` | 10/10 unit tests passed | installed into `horizon-mods/`; not yet played on `c666da0` |
| `7ec3f5b` | built `autohidehotbar.hmod` (3,365,402 bytes, SHA-256 `528da139c97845c804cca6f3efcee21c3131b075852d2ac1239fa7f825c701ee`), `check <.hmod>` OK | 10/10 unit tests passed, clippy clean | earlier build played (opacity bug fixed) |

## Debt

| What | What goes wrong if nobody returns to it |
|---|---|
| Custom locator bar styles | Non-default `waypoint_style/*.json` assets fall back to `default_0..3` distance sprites |
