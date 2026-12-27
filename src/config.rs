//! Registration, reading, and resetting of mod settings
//! (Options > Mods > Auto-Hide Hotbar > Config).
use crate::rules::{
    ActivityTrigger, AirDisplayMode, EffectsHidingMode, InactivityMode, LocatorDisplayMode,
    ModConfig, percent_to_opacity,
};
use mod_api::{ClientHost, Registrar, SettingSpec};

const MOD_ID: &str = "autohidehotbar";

const CAT_HOTBAR: &str = "autohidehotbar.category.hotbar";
const CAT_STATUS_BARS: &str = "autohidehotbar.category.status_bars";
const CAT_CONTEXT_EFFECTS: &str = "autohidehotbar.category.context_and_effects";
const CAT_INVENTORY_RESET: &str = "autohidehotbar.category.inventory_and_reset";

const MAX_EFFECT_ID_LEN: usize = 128;

pub mod keys {
    pub const HOTBAR_MODE: &str = "hotbar_mode";
    pub const HEALTH_MODE: &str = "health_mode";
    pub const HUNGER_MODE: &str = "hunger_mode";
    pub const ARMOR_MODE: &str = "armor_mode";
    pub const EXPERIENCE_MODE: &str = "experience_mode";
    pub const LOCATOR_MODE: &str = "locator_mode";
    pub const AIR_MODE: &str = "air_mode";
    pub const EFFECTS_MODE: &str = "effects_mode";
    pub const EFFECTS_BLACKLIST: &str = "effects_blacklist";
    pub const HEALTH_BELOW_PERCENT: &str = "health_below_percent";
    pub const HUNGER_BELOW_PERCENT: &str = "hunger_below_percent";
    pub const HEALTH_TRIGGER: &str = "health_trigger";
    pub const HUNGER_TRIGGER: &str = "hunger_trigger";
    pub const SHOW_HELD_ITEM_TOOLTIPS: &str = "show_held_item_tooltips";
    pub const SHOW_CUSTOM_STATS: &str = "show_custom_stats";
    pub const HIDE_JUMP_BAR_IDLE: &str = "hide_jump_bar_idle";

    pub const HOTBAR_ACTIVE_MS: &str = "hotbar_active_ms";
    pub const HEALTH_ACTIVE_TICKS: &str = "health_active_ticks";
    pub const FOOD_ACTIVE_TICKS: &str = "food_active_ticks";
    pub const ARMOR_ACTIVE_TICKS: &str = "armor_active_ticks";
    pub const EXPERIENCE_ACTIVE_TICKS: &str = "experience_active_ticks";

    pub const HOTBAR_BG_OPACITY: &str = "hotbar_bg_opacity";
    pub const HOTBAR_SEL_OPACITY: &str = "hotbar_sel_opacity";
    pub const HOTBAR_ITEMS_OPACITY: &str = "hotbar_items_opacity";
    pub const STATS_OPACITY: &str = "stats_opacity";
    pub const LOCATOR_OPACITY: &str = "locator_opacity";
    pub const EFFECTS_BG_OPACITY: &str = "effects_bg_opacity";

    pub const RESET_DEFAULTS: &str = "reset_defaults";
}

const INACTIVITY_OPTIONS: &[&str] = &[
    "autohidehotbar.mode.nothing",
    "autohidehotbar.mode.opacity",
    "autohidehotbar.mode.hide",
];

const TRIGGER_OPTIONS: &[&str] = &[
    "autohidehotbar.trigger.all",
    "autohidehotbar.trigger.below_percent",
];

const LOCATOR_OPTIONS: &[&str] = &[
    "autohidehotbar.locator.show",
    "autohidehotbar.locator.opacity",
    "autohidehotbar.locator.no_background",
    "autohidehotbar.locator.opacity_no_background",
    "autohidehotbar.locator.hide",
];

const AIR_OPTIONS: &[&str] = &[
    "autohidehotbar.air.show",
    "autohidehotbar.air.opacity",
    "autohidehotbar.air.hide",
];

const EFFECTS_OPTIONS: &[&str] = &[
    "autohidehotbar.effects.never",
    "autohidehotbar.effects.ambient",
    "autohidehotbar.effects.infinite",
    "autohidehotbar.effects.ambient_infinite",
    "autohidehotbar.effects.all",
];

fn register_in(r: &mut dyn Registrar, category: &str, spec: SettingSpec) {
    let key = spec.key.clone();
    if r.register_setting(spec).is_ok() {
        let _ = r.categorize_setting(&key, category);
    }
}

pub fn register_all(r: &mut dyn Registrar) {
    let d = ModConfig::default();

    // Hotbar
    register_in(
        r,
        CAT_HOTBAR,
        SettingSpec::choice(
            keys::HOTBAR_MODE,
            "autohidehotbar.setting.hotbar_mode",
            INACTIVITY_OPTIONS.iter().copied(),
            d.hotbar_mode.choice_index(),
        )
        .tooltip("autohidehotbar.setting.hotbar_mode.tooltip"),
    );
    register_in(
        r,
        CAT_HOTBAR,
        SettingSpec::range(
            keys::HOTBAR_ACTIVE_MS,
            "autohidehotbar.setting.hotbar_active_ms",
            0.0,
            30_000.0,
            250.0,
            d.hotbar_active_ms as f64,
        )
        .tooltip("autohidehotbar.setting.hotbar_active_ms.tooltip"),
    );
    register_in(
        r,
        CAT_HOTBAR,
        SettingSpec::range(
            keys::HOTBAR_BG_OPACITY,
            "autohidehotbar.setting.hotbar_bg_opacity",
            0.0,
            100.0,
            1.0,
            f64::from((d.hotbar_bg_opacity * 100.0).round()),
        )
        .tooltip("autohidehotbar.setting.hotbar_bg_opacity.tooltip"),
    );
    register_in(
        r,
        CAT_HOTBAR,
        SettingSpec::range(
            keys::HOTBAR_SEL_OPACITY,
            "autohidehotbar.setting.hotbar_sel_opacity",
            0.0,
            100.0,
            1.0,
            f64::from((d.hotbar_sel_opacity * 100.0).round()),
        )
        .tooltip("autohidehotbar.setting.hotbar_sel_opacity.tooltip"),
    );
    register_in(
        r,
        CAT_HOTBAR,
        SettingSpec::range(
            keys::HOTBAR_ITEMS_OPACITY,
            "autohidehotbar.setting.hotbar_items_opacity",
            0.0,
            100.0,
            1.0,
            f64::from((d.hotbar_items_opacity * 100.0).round()),
        )
        .tooltip("autohidehotbar.setting.hotbar_items_opacity.tooltip"),
    );
    register_in(
        r,
        CAT_HOTBAR,
        SettingSpec::toggle(
            keys::SHOW_HELD_ITEM_TOOLTIPS,
            "autohidehotbar.setting.show_held_item_tooltips",
            d.show_held_item_tooltips,
        )
        .tooltip("autohidehotbar.setting.show_held_item_tooltips.tooltip"),
    );

    // Status bars (Health, Hunger, Armor)
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::choice(
            keys::HEALTH_MODE,
            "autohidehotbar.setting.health_mode",
            INACTIVITY_OPTIONS.iter().copied(),
            d.health_mode.choice_index(),
        )
        .tooltip("autohidehotbar.setting.health_mode.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::choice(
            keys::HEALTH_TRIGGER,
            "autohidehotbar.setting.health_trigger",
            TRIGGER_OPTIONS.iter().copied(),
            d.health_trigger.choice_index(),
        )
        .tooltip("autohidehotbar.setting.health_trigger.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::range(
            keys::HEALTH_BELOW_PERCENT,
            "autohidehotbar.setting.health_below_percent",
            0.0,
            100.0,
            5.0,
            f64::from(d.health_below_percent),
        )
        .tooltip("autohidehotbar.setting.health_below_percent.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::range(
            keys::HEALTH_ACTIVE_TICKS,
            "autohidehotbar.setting.health_active_ticks",
            0.0,
            600.0,
            5.0,
            f64::from(d.health_active_ticks),
        )
        .tooltip("autohidehotbar.setting.health_active_ticks.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::choice(
            keys::HUNGER_MODE,
            "autohidehotbar.setting.hunger_mode",
            INACTIVITY_OPTIONS.iter().copied(),
            d.hunger_mode.choice_index(),
        )
        .tooltip("autohidehotbar.setting.hunger_mode.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::choice(
            keys::HUNGER_TRIGGER,
            "autohidehotbar.setting.hunger_trigger",
            TRIGGER_OPTIONS.iter().copied(),
            d.hunger_trigger.choice_index(),
        )
        .tooltip("autohidehotbar.setting.hunger_trigger.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::range(
            keys::HUNGER_BELOW_PERCENT,
            "autohidehotbar.setting.hunger_below_percent",
            0.0,
            100.0,
            5.0,
            f64::from(d.hunger_below_percent),
        )
        .tooltip("autohidehotbar.setting.hunger_below_percent.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::range(
            keys::FOOD_ACTIVE_TICKS,
            "autohidehotbar.setting.food_active_ticks",
            0.0,
            600.0,
            5.0,
            f64::from(d.food_active_ticks),
        )
        .tooltip("autohidehotbar.setting.food_active_ticks.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::choice(
            keys::ARMOR_MODE,
            "autohidehotbar.setting.armor_mode",
            INACTIVITY_OPTIONS.iter().copied(),
            d.armor_mode.choice_index(),
        )
        .tooltip("autohidehotbar.setting.armor_mode.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::range(
            keys::ARMOR_ACTIVE_TICKS,
            "autohidehotbar.setting.armor_active_ticks",
            0.0,
            600.0,
            5.0,
            f64::from(d.armor_active_ticks),
        )
        .tooltip("autohidehotbar.setting.armor_active_ticks.tooltip"),
    );
    register_in(
        r,
        CAT_STATUS_BARS,
        SettingSpec::range(
            keys::STATS_OPACITY,
            "autohidehotbar.setting.stats_opacity",
            0.0,
            100.0,
            1.0,
            f64::from((d.stats_opacity * 100.0).round()),
        )
        .tooltip("autohidehotbar.setting.stats_opacity.tooltip"),
    );

    // Contextual bars & effects
    register_in(
        r,
        CAT_CONTEXT_EFFECTS,
        SettingSpec::choice(
            keys::EXPERIENCE_MODE,
            "autohidehotbar.setting.experience_mode",
            INACTIVITY_OPTIONS.iter().copied(),
            d.experience_mode.choice_index(),
        )
        .tooltip("autohidehotbar.setting.experience_mode.tooltip"),
    );
    register_in(
        r,
        CAT_CONTEXT_EFFECTS,
        SettingSpec::range(
            keys::EXPERIENCE_ACTIVE_TICKS,
            "autohidehotbar.setting.experience_active_ticks",
            0.0,
            600.0,
            5.0,
            f64::from(d.experience_active_ticks),
        )
        .tooltip("autohidehotbar.setting.experience_active_ticks.tooltip"),
    );
    register_in(
        r,
        CAT_CONTEXT_EFFECTS,
        SettingSpec::toggle(
            keys::HIDE_JUMP_BAR_IDLE,
            "autohidehotbar.setting.hide_jump_bar_idle",
            d.hide_jump_bar_idle,
        )
        .tooltip("autohidehotbar.setting.hide_jump_bar_idle.tooltip"),
    );
    register_in(
        r,
        CAT_CONTEXT_EFFECTS,
        SettingSpec::choice(
            keys::LOCATOR_MODE,
            "autohidehotbar.setting.locator_mode",
            LOCATOR_OPTIONS.iter().copied(),
            d.locator_mode.choice_index(),
        )
        .tooltip("autohidehotbar.setting.locator_mode.tooltip"),
    );
    register_in(
        r,
        CAT_CONTEXT_EFFECTS,
        SettingSpec::range(
            keys::LOCATOR_OPACITY,
            "autohidehotbar.setting.locator_opacity",
            0.0,
            100.0,
            1.0,
            f64::from((d.locator_opacity * 100.0).round()),
        )
        .tooltip("autohidehotbar.setting.locator_opacity.tooltip"),
    );
    register_in(
        r,
        CAT_CONTEXT_EFFECTS,
        SettingSpec::choice(
            keys::AIR_MODE,
            "autohidehotbar.setting.air_mode",
            AIR_OPTIONS.iter().copied(),
            d.air_mode.choice_index(),
        )
        .tooltip("autohidehotbar.setting.air_mode.tooltip"),
    );
    register_in(
        r,
        CAT_CONTEXT_EFFECTS,
        SettingSpec::choice(
            keys::EFFECTS_MODE,
            "autohidehotbar.setting.effects_mode",
            EFFECTS_OPTIONS.iter().copied(),
            d.effects_mode.choice_index(),
        )
        .tooltip("autohidehotbar.setting.effects_mode.tooltip"),
    );
    register_in(
        r,
        CAT_CONTEXT_EFFECTS,
        SettingSpec::range(
            keys::EFFECTS_BG_OPACITY,
            "autohidehotbar.setting.effects_bg_opacity",
            0.0,
            100.0,
            1.0,
            f64::from((d.effects_bg_opacity * 100.0).round()),
        )
        .tooltip("autohidehotbar.setting.effects_bg_opacity.tooltip"),
    );
    register_in(
        r,
        CAT_CONTEXT_EFFECTS,
        SettingSpec::text_list(
            keys::EFFECTS_BLACKLIST,
            "autohidehotbar.setting.effects_blacklist",
            Vec::<String>::new(),
            MAX_EFFECT_ID_LEN,
        )
        .tooltip("autohidehotbar.setting.effects_blacklist.tooltip"),
    );

    // Inventory & reset action (Horizon has no button SettingKind yet, so toggling this resets
    // all values and flips itself back off).
    register_in(
        r,
        CAT_INVENTORY_RESET,
        SettingSpec::toggle(
            keys::SHOW_CUSTOM_STATS,
            "autohidehotbar.setting.show_custom_stats",
            d.show_custom_stats,
        )
        .tooltip("autohidehotbar.setting.show_custom_stats.tooltip"),
    );
    register_in(
        r,
        CAT_INVENTORY_RESET,
        SettingSpec::toggle(
            keys::RESET_DEFAULTS,
            "autohidehotbar.setting.reset_defaults",
            false,
        )
        .tooltip("autohidehotbar.setting.reset_defaults.tooltip"),
    );
}

/// Write every default value back to Horizon's settings store and flip the reset toggle off.
pub fn reset_all(host: &dyn ClientHost) -> ModConfig {
    let d = ModConfig::default();
    let defaults: &[(&str, String)] = &[
        (keys::HOTBAR_MODE, d.hotbar_mode.choice_index().to_string()),
        (keys::HEALTH_MODE, d.health_mode.choice_index().to_string()),
        (keys::HUNGER_MODE, d.hunger_mode.choice_index().to_string()),
        (keys::ARMOR_MODE, d.armor_mode.choice_index().to_string()),
        (
            keys::EXPERIENCE_MODE,
            d.experience_mode.choice_index().to_string(),
        ),
        (
            keys::LOCATOR_MODE,
            d.locator_mode.choice_index().to_string(),
        ),
        (keys::AIR_MODE, d.air_mode.choice_index().to_string()),
        (
            keys::EFFECTS_MODE,
            d.effects_mode.choice_index().to_string(),
        ),
        (keys::EFFECTS_BLACKLIST, String::new()),
        (
            keys::HEALTH_BELOW_PERCENT,
            f64::from(d.health_below_percent).to_string(),
        ),
        (
            keys::HUNGER_BELOW_PERCENT,
            f64::from(d.hunger_below_percent).to_string(),
        ),
        (
            keys::HEALTH_TRIGGER,
            d.health_trigger.choice_index().to_string(),
        ),
        (
            keys::HUNGER_TRIGGER,
            d.hunger_trigger.choice_index().to_string(),
        ),
        (
            keys::SHOW_HELD_ITEM_TOOLTIPS,
            d.show_held_item_tooltips.to_string(),
        ),
        (keys::SHOW_CUSTOM_STATS, d.show_custom_stats.to_string()),
        (keys::HIDE_JUMP_BAR_IDLE, d.hide_jump_bar_idle.to_string()),
        (keys::HOTBAR_ACTIVE_MS, (d.hotbar_active_ms as f64).to_string()),
        (
            keys::HEALTH_ACTIVE_TICKS,
            f64::from(d.health_active_ticks).to_string(),
        ),
        (
            keys::FOOD_ACTIVE_TICKS,
            f64::from(d.food_active_ticks).to_string(),
        ),
        (
            keys::ARMOR_ACTIVE_TICKS,
            f64::from(d.armor_active_ticks).to_string(),
        ),
        (
            keys::EXPERIENCE_ACTIVE_TICKS,
            f64::from(d.experience_active_ticks).to_string(),
        ),
        (
            keys::HOTBAR_BG_OPACITY,
            f64::from((d.hotbar_bg_opacity * 100.0).round()).to_string(),
        ),
        (
            keys::HOTBAR_SEL_OPACITY,
            f64::from((d.hotbar_sel_opacity * 100.0).round()).to_string(),
        ),
        (
            keys::HOTBAR_ITEMS_OPACITY,
            f64::from((d.hotbar_items_opacity * 100.0).round()).to_string(),
        ),
        (
            keys::STATS_OPACITY,
            f64::from((d.stats_opacity * 100.0).round()).to_string(),
        ),
        (
            keys::LOCATOR_OPACITY,
            f64::from((d.locator_opacity * 100.0).round()).to_string(),
        ),
        (
            keys::EFFECTS_BG_OPACITY,
            f64::from((d.effects_bg_opacity * 100.0).round()).to_string(),
        ),
        (keys::RESET_DEFAULTS, "false".to_owned()),
    ];
    for (key, value) in defaults {
        host.set_setting(MOD_ID, key, value);
    }
    d
}

pub fn load_effects_blacklist(host: &dyn ClientHost) -> Vec<String> {
    host.setting_text_list(keys::EFFECTS_BLACKLIST)
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| !entry.trim().is_empty())
        .collect()
}

pub fn load_config(host: &dyn ClientHost) -> ModConfig {
    let d = ModConfig::default();
    let num = |key: &str, fallback: f64, min: f64, max: f64| -> f64 {
        host.setting_f64(key)
            .filter(|v| v.is_finite())
            .map_or(fallback, |v| v.clamp(min, max))
    };

    ModConfig {
        hotbar_mode: host
            .setting_choice(keys::HOTBAR_MODE)
            .map_or(d.hotbar_mode, InactivityMode::from_choice),
        health_mode: host
            .setting_choice(keys::HEALTH_MODE)
            .map_or(d.health_mode, InactivityMode::from_choice),
        hunger_mode: host
            .setting_choice(keys::HUNGER_MODE)
            .map_or(d.hunger_mode, InactivityMode::from_choice),
        armor_mode: host
            .setting_choice(keys::ARMOR_MODE)
            .map_or(d.armor_mode, InactivityMode::from_choice),
        experience_mode: host
            .setting_choice(keys::EXPERIENCE_MODE)
            .map_or(d.experience_mode, InactivityMode::from_choice),
        locator_mode: host
            .setting_choice(keys::LOCATOR_MODE)
            .map_or(d.locator_mode, LocatorDisplayMode::from_choice),
        air_mode: host
            .setting_choice(keys::AIR_MODE)
            .map_or(d.air_mode, AirDisplayMode::from_choice),
        effects_mode: host
            .setting_choice(keys::EFFECTS_MODE)
            .map_or(d.effects_mode, EffectsHidingMode::from_choice),
        health_below_percent: num(
            keys::HEALTH_BELOW_PERCENT,
            f64::from(d.health_below_percent),
            0.0,
            100.0,
        ) as f32,
        hunger_below_percent: num(
            keys::HUNGER_BELOW_PERCENT,
            f64::from(d.hunger_below_percent),
            0.0,
            100.0,
        ) as f32,
        health_trigger: host
            .setting_choice(keys::HEALTH_TRIGGER)
            .map_or(d.health_trigger, ActivityTrigger::from_choice),
        hunger_trigger: host
            .setting_choice(keys::HUNGER_TRIGGER)
            .map_or(d.hunger_trigger, ActivityTrigger::from_choice),
        show_held_item_tooltips: host
            .setting_bool(keys::SHOW_HELD_ITEM_TOOLTIPS)
            .unwrap_or(d.show_held_item_tooltips),
        show_custom_stats: host
            .setting_bool(keys::SHOW_CUSTOM_STATS)
            .unwrap_or(d.show_custom_stats),
        hide_jump_bar_idle: host
            .setting_bool(keys::HIDE_JUMP_BAR_IDLE)
            .unwrap_or(d.hide_jump_bar_idle),
        hotbar_active_ms: num(keys::HOTBAR_ACTIVE_MS, d.hotbar_active_ms as f64, 0.0, 30_000.0)
            .round() as i64,
        health_active_ticks: num(
            keys::HEALTH_ACTIVE_TICKS,
            f64::from(d.health_active_ticks),
            0.0,
            600.0,
        )
        .round() as i32,
        food_active_ticks: num(
            keys::FOOD_ACTIVE_TICKS,
            f64::from(d.food_active_ticks),
            0.0,
            600.0,
        )
        .round() as i32,
        armor_active_ticks: num(
            keys::ARMOR_ACTIVE_TICKS,
            f64::from(d.armor_active_ticks),
            0.0,
            600.0,
        )
        .round() as i32,
        experience_active_ticks: num(
            keys::EXPERIENCE_ACTIVE_TICKS,
            f64::from(d.experience_active_ticks),
            0.0,
            600.0,
        )
        .round() as i32,
        hotbar_bg_opacity: percent_to_opacity(num(
            keys::HOTBAR_BG_OPACITY,
            f64::from(d.hotbar_bg_opacity * 100.0),
            0.0,
            100.0,
        )),
        hotbar_sel_opacity: percent_to_opacity(num(
            keys::HOTBAR_SEL_OPACITY,
            f64::from(d.hotbar_sel_opacity * 100.0),
            0.0,
            100.0,
        )),
        hotbar_items_opacity: percent_to_opacity(num(
            keys::HOTBAR_ITEMS_OPACITY,
            f64::from(d.hotbar_items_opacity * 100.0),
            0.0,
            100.0,
        )),
        stats_opacity: percent_to_opacity(num(
            keys::STATS_OPACITY,
            f64::from(d.stats_opacity * 100.0),
            0.0,
            100.0,
        )),
        locator_opacity: percent_to_opacity(num(
            keys::LOCATOR_OPACITY,
            f64::from(d.locator_opacity * 100.0),
            0.0,
            100.0,
        )),
        effects_bg_opacity: percent_to_opacity(num(
            keys::EFFECTS_BG_OPACITY,
            f64::from(d.effects_bg_opacity * 100.0),
            0.0,
            100.0,
        )),
    }
}
