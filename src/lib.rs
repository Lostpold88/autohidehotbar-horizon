//! Auto-Hide Hotbar — clean-room port for Horizon.
//! Automatically dims or hides HUD elements after configurable inactivity windows.
mod config;
mod hud_draw;
mod rules;

use crate::rules::{
    EffectsHidingMode, FNV_OFFSET_BASIS, HudTracker, ModConfig, Visibility, air_visibility,
    element_visibility, fnv_hash_update, is_effect_blacklisted, locator_alphas,
};
use mod_api::{
    self, ClientHost, ClientTickPostEvent, ContextualBar, Flow, GuiDraw, GuiLayerPreEvent, Hand,
    HealthHudEvent, Hooks, Registrar, RegistrationContext, ScreenRenderPostEvent,
    SettingChangedEvent,
};
use std::sync::{Mutex, OnceLock};

const MOD_ID: &str = "autohidehotbar";

#[derive(Default)]
struct State {
    config: ModConfig,
    effects_blacklist: Vec<String>,
    config_loaded: bool,
    tracker: HudTracker,
    last_tick: i32,
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(State::default()))
}

fn ensure_config(st: &mut State, host: &dyn ClientHost) {
    if !st.config_loaded {
        st.config = config::load_config(host);
        st.effects_blacklist = config::load_effects_blacklist(host);
        st.config_loaded = true;
    }
}

fn hotbar_fingerprint(
    host: &dyn ClientHost,
    items: &[(u32, mod_api::ItemStack)],
    offhand: Option<&mod_api::ItemStack>,
) -> u64 {
    let mut h = FNV_OFFSET_BASIS;
    for (slot, stack) in items {
        if *slot < 9 {
            fnv_hash_update(&mut h, &slot.to_le_bytes());
            fnv_hash_update(&mut h, stack.item().id(host).as_bytes());
            fnv_hash_update(&mut h, &stack.count().to_le_bytes());
        }
    }
    if let Some(off) = offhand {
        h ^= 0xFF;
        fnv_hash_update(&mut h, off.item().id(host).as_bytes());
        fnv_hash_update(&mut h, &off.count().to_le_bytes());
    }
    h
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        config::register_all(r);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        if event.key == config::keys::RESET_DEFAULTS {
            if host.setting_bool(config::keys::RESET_DEFAULTS) == Some(true)
                && let Ok(mut st) = state().lock()
            {
                st.config = config::reset_all(host);
                st.effects_blacklist.clear();
                st.config_loaded = true;
            }
            return;
        }
        if let Ok(mut st) = state().lock() {
            st.config = config::load_config(host);
            st.effects_blacklist = config::load_effects_blacklist(host);
            st.config_loaded = true;
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        let Ok(mut st) = state().lock() else {
            return;
        };
        ensure_config(&mut st, host);
        let now_ms = host.millis() as i64;
        st.tracker.clock_ms = now_ms;
        st.last_tick = st.last_tick.wrapping_add(1);

        let Some(player) = host.local_player() else {
            st.tracker.reset();
            return;
        };

        let selected = player.selected_slot(host).unwrap_or(0);
        let items = player.inventory_slots(host).unwrap_or_default();
        let offhand = host.local_held_stack(Hand::Off);
        let fp = hotbar_fingerprint(host, &items, offhand.as_ref());
        let active_ms = st.config.hotbar_active_ms;
        st.tracker.update_hotbar(now_ms, selected, fp, active_ms);

        if let Some(xp) = player.experience(host) {
            let tick = st.last_tick;
            let xp_ticks = st.config.experience_active_ticks;
            st.tracker
                .update_experience(tick, xp.level, xp.total, xp_ticks);
        }
    }

    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        let (cfg, hotbar_active, xp_active) = {
            let Ok(mut st) = state().lock() else {
                return Flow::Continue;
            };
            ensure_config(&mut st, host);
            let now_ms = host.millis() as i64;
            let h_active = st
                .tracker
                .is_hotbar_active(now_ms, st.config.hotbar_active_ms);
            let x_active = st
                .tracker
                .is_experience_active(st.last_tick, st.config.experience_active_ticks);
            (st.config, h_active, x_active)
        };

        match event.layer {
            "minecraft:selected_item_name" => {
                if !cfg.show_held_item_tooltips {
                    return Flow::Cancel;
                }
                Flow::Continue
            }
            "minecraft:hotbar" => {
                let bg_vis = element_visibility(hotbar_active, cfg.hotbar_mode, cfg.hotbar_bg_opacity);
                let sel_vis =
                    element_visibility(hotbar_active, cfg.hotbar_mode, cfg.hotbar_sel_opacity);
                let items_vis =
                    element_visibility(hotbar_active, cfg.hotbar_mode, cfg.hotbar_items_opacity);

                // Leave vanilla untouched when every hotbar part is at full opacity.
                if matches!(
                    (bg_vis, sel_vis, items_vis),
                    (Visibility::Full, Visibility::Full, Visibility::Full)
                ) {
                    return Flow::Continue;
                }
                if matches!(
                    (bg_vis, sel_vis, items_vis),
                    (Visibility::Hidden, Visibility::Hidden, Visibility::Hidden)
                ) {
                    return Flow::Cancel;
                }

                if let Some(player) = host.local_player() {
                    let selected = player.selected_slot(host).unwrap_or(0);
                    let items = player.inventory_slots(host).unwrap_or_default();
                    let offhand = host.local_held_stack(Hand::Off);
                    hud_draw::draw_dimmed_hotbar(
                        event.draw,
                        selected,
                        &items,
                        offhand.as_ref(),
                        bg_vis.alpha(),
                        sel_vis.alpha(),
                        items_vis.alpha(),
                    );
                }
                Flow::Cancel
            }
            "minecraft:contextual_info_bar" => match host.current_contextual_bar() {
                ContextualBar::Experience => {
                    let vis = element_visibility(xp_active, cfg.experience_mode, cfg.stats_opacity);
                    match vis {
                        Visibility::Full => Flow::Continue,
                        Visibility::Hidden => Flow::Cancel,
                        Visibility::Alpha(a) => {
                            if let Some(player) = host.local_player()
                                && let Some(xp) = player.experience(host)
                            {
                                hud_draw::draw_dimmed_xp_bar(event.draw, xp.progress, xp.level, a);
                            }
                            Flow::Cancel
                        }
                    }
                }
                ContextualBar::JumpableVehicle => {
                    if cfg.hide_jump_bar_idle && host.jump_riding_scale() <= 0.001 {
                        Flow::Cancel
                    } else {
                        Flow::Continue
                    }
                }
                ContextualBar::Locator => match locator_alphas(cfg.locator_mode, cfg.locator_opacity) {
                    None => Flow::Continue,
                    Some((bg_alpha, dot_alpha)) if bg_alpha <= 0.001 && dot_alpha <= 0.001 => {
                        Flow::Cancel
                    }
                    Some((bg_alpha, dot_alpha)) => {
                        let Some(camera) = host.camera() else {
                            return Flow::Continue;
                        };
                        let Some(waypoints) = host.client_session().client_waypoints() else {
                            return Flow::Continue;
                        };
                        let camera_uuid = host.local_player().map(|p| p.uuid());
                        hud_draw::draw_locator_bar(
                            event.draw,
                            &camera,
                            camera_uuid,
                            &waypoints.entries,
                            bg_alpha,
                            dot_alpha,
                        );
                        Flow::Cancel
                    }
                },
                _ => Flow::Continue,
            },
            "minecraft:effects" => {
                if matches!(cfg.effects_mode, EffectsHidingMode::All) {
                    return Flow::Cancel;
                }
                let blacklist = match state().lock() {
                    Ok(st) => st.effects_blacklist.clone(),
                    Err(_) => Vec::new(),
                };
                if matches!(cfg.effects_mode, EffectsHidingMode::Never)
                    && cfg.effects_bg_opacity >= 0.999
                    && blacklist.is_empty()
                {
                    return Flow::Continue;
                }
                let Some(player) = host.local_player() else {
                    return Flow::Continue;
                };
                let Some(living) = host.living(player.entity()) else {
                    return Flow::Continue;
                };
                let Some(effects) = living.effects(host) else {
                    return Flow::Continue;
                };
                let kept: Vec<_> = effects
                    .into_iter()
                    .filter(|e| {
                        !cfg.effects_mode.should_hide(e.ambient, e.duration)
                            && !is_effect_blacklisted(&e.id.id(host), &blacklist)
                    })
                    .collect();
                hud_draw::draw_filtered_effects(host, event.draw, &kept, cfg.effects_bg_opacity);
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    fn health_hud(
        &self,
        host: &mut dyn ClientHost,
        event: &mut HealthHudEvent<'_>,
    ) -> Option<Vec<GuiDraw>> {
        let Ok(mut st) = state().lock() else {
            return None;
        };
        ensure_config(&mut st, host);
        let cfg = st.config;
        let i = &event.inputs;

        // Keep inventory overlay stats cache fresh even when rows are hidden.
        st.tracker.cached_air = i.air;
        st.tracker.cached_max_air = i.max_air;

        let health_active = st.tracker.update_health(
            i.tick,
            i.health,
            i.max_health,
            i.absorption,
            cfg.health_below_percent,
            cfg.health_trigger,
            cfg.health_active_ticks,
        );
        let hunger_active = st.tracker.update_hunger(
            i.tick,
            i.food,
            cfg.hunger_below_percent,
            cfg.hunger_trigger,
            cfg.food_active_ticks,
        );
        let armor_active = st
            .tracker
            .update_armor(i.tick, i.armor, cfg.armor_active_ticks);

        // Keep status rows fully visible while a player inventory screen is open.
        let inventory_open = host
            .observed_screen_id()
            .is_some_and(|s| s.id == "inventory");
        let (health_vis, hunger_vis, armor_vis, air_vis) = if inventory_open {
            (
                Visibility::Full,
                Visibility::Full,
                Visibility::Full,
                Visibility::Full,
            )
        } else {
            (
                element_visibility(health_active, cfg.health_mode, cfg.stats_opacity),
                element_visibility(hunger_active, cfg.hunger_mode, cfg.stats_opacity),
                element_visibility(armor_active, cfg.armor_mode, cfg.stats_opacity),
                air_visibility(cfg.air_mode, cfg.stats_opacity),
            )
        };

        // Leave vanilla layout untouched (preserving native blink/pop sounds) when all rows are full.
        if matches!(
            (health_vis, hunger_vis, armor_vis, air_vis),
            (
                Visibility::Full,
                Visibility::Full,
                Visibility::Full,
                Visibility::Full
            )
        ) {
            return None;
        }

        Some(hud_draw::build_health_rows(
            i,
            event.wi,
            event.hi,
            health_vis,
            hunger_vis,
            armor_vis,
            air_vis,
        ))
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if event.screen.id != "inventory" {
            return;
        }
        let Ok(mut st) = state().lock() else {
            return;
        };
        ensure_config(&mut st, host);
        if !st.config.show_custom_stats {
            return;
        }
        let lines = st.tracker.format_stats_lines();
        hud_draw::draw_inventory_stats(event.draw, event.screen.rect, &lines);
    }
}
