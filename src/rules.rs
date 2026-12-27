//! Pure inactivity tracking, trigger rules, effect filtering, and opacity math.
//! No Horizon or game types live here so all rules are unit-testable in milliseconds.

/// What to do with an element when it becomes inactive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InactivityMode {
    Nothing,
    Opacity,
    #[default]
    Hide,
}

impl InactivityMode {
    pub fn from_choice(index: u32) -> Self {
        match index {
            0 => Self::Nothing,
            1 => Self::Opacity,
            2 => Self::Hide,
            _ => Self::default(),
        }
    }

    pub fn choice_index(self) -> usize {
        match self {
            Self::Nothing => 0,
            Self::Opacity => 1,
            Self::Hide => 2,
        }
    }
}

/// Which events re-activate health or hunger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ActivityTrigger {
    #[default]
    All,
    BelowPercent,
}

impl ActivityTrigger {
    pub fn from_choice(index: u32) -> Self {
        match index {
            0 => Self::All,
            1 => Self::BelowPercent,
            _ => Self::default(),
        }
    }

    pub fn choice_index(self) -> usize {
        match self {
            Self::All => 0,
            Self::BelowPercent => 1,
        }
    }
}

/// Display mode for the underwater air bubbles row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AirDisplayMode {
    #[default]
    Show,
    Opacity,
    Hide,
}

impl AirDisplayMode {
    pub fn from_choice(index: u32) -> Self {
        match index {
            0 => Self::Show,
            1 => Self::Opacity,
            2 => Self::Hide,
            _ => Self::default(),
        }
    }

    pub fn choice_index(self) -> usize {
        match self {
            Self::Show => 0,
            Self::Opacity => 1,
            Self::Hide => 2,
        }
    }
}

/// Display mode for the locator bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LocatorDisplayMode {
    #[default]
    Show,
    Opacity,
    NoBackground,
    OpacityAndNoBackground,
    Hide,
}

impl LocatorDisplayMode {
    pub fn from_choice(index: u32) -> Self {
        match index {
            0 => Self::Show,
            1 => Self::Opacity,
            2 => Self::NoBackground,
            3 => Self::OpacityAndNoBackground,
            4 => Self::Hide,
            _ => Self::default(),
        }
    }

    pub fn choice_index(self) -> usize {
        match self {
            Self::Show => 0,
            Self::Opacity => 1,
            Self::NoBackground => 2,
            Self::OpacityAndNoBackground => 3,
            Self::Hide => 4,
        }
    }
}

/// Filter controlling which status effect icons are hidden on the HUD.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EffectsHidingMode {
    #[default]
    Never,
    Ambient,
    Infinite,
    AmbientAndInfinite,
    All,
}

impl EffectsHidingMode {
    pub fn from_choice(index: u32) -> Self {
        match index {
            0 => Self::Never,
            1 => Self::Ambient,
            2 => Self::Infinite,
            3 => Self::AmbientAndInfinite,
            4 => Self::All,
            _ => Self::default(),
        }
    }

    pub fn choice_index(self) -> usize {
        match self {
            Self::Never => 0,
            Self::Ambient => 1,
            Self::Infinite => 2,
            Self::AmbientAndInfinite => 3,
            Self::All => 4,
        }
    }

    pub fn should_hide(self, ambient: bool, duration: i32) -> bool {
        let infinite = duration == -1;
        match self {
            Self::Never => false,
            Self::Ambient => ambient,
            Self::Infinite => infinite,
            Self::AmbientAndInfinite => ambient || infinite,
            Self::All => true,
        }
    }
}

/// Returns `true` when `effect_id` matches any non-empty entry in `blacklist`
/// (case-insensitive; bare names without a namespace match `minecraft:<name>`).
pub fn is_effect_blacklisted(effect_id: &str, blacklist: &[String]) -> bool {
    if blacklist.is_empty() {
        return false;
    }
    let id = effect_id.trim().to_ascii_lowercase();
    let short = id.strip_prefix("minecraft:");
    blacklist.iter().any(|raw| {
        let entry = raw.trim().to_ascii_lowercase();
        if entry.is_empty() {
            return false;
        }
        if entry == id {
            return true;
        }
        if let Some(s) = short {
            return entry == s;
        }
        false
    })
}

/// Snapshot of user settings, bounded to valid ranges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModConfig {
    pub hotbar_mode: InactivityMode,
    pub health_mode: InactivityMode,
    pub hunger_mode: InactivityMode,
    pub armor_mode: InactivityMode,
    pub experience_mode: InactivityMode,
    pub locator_mode: LocatorDisplayMode,
    pub air_mode: AirDisplayMode,
    pub effects_mode: EffectsHidingMode,
    pub health_below_percent: f32,
    pub hunger_below_percent: f32,
    pub health_trigger: ActivityTrigger,
    pub hunger_trigger: ActivityTrigger,
    pub show_held_item_tooltips: bool,
    pub show_custom_stats: bool,
    pub hide_jump_bar_idle: bool,
    pub hotbar_active_ms: i64,
    pub health_active_ticks: i32,
    pub food_active_ticks: i32,
    pub armor_active_ticks: i32,
    pub experience_active_ticks: i32,
    pub hotbar_bg_opacity: f32,
    pub hotbar_sel_opacity: f32,
    pub hotbar_items_opacity: f32,
    pub stats_opacity: f32,
    pub locator_opacity: f32,
    pub effects_bg_opacity: f32,
}

impl Default for ModConfig {
    fn default() -> Self {
        Self {
            hotbar_mode: InactivityMode::Hide,
            health_mode: InactivityMode::Hide,
            hunger_mode: InactivityMode::Hide,
            armor_mode: InactivityMode::Hide,
            experience_mode: InactivityMode::Hide,
            locator_mode: LocatorDisplayMode::Show,
            air_mode: AirDisplayMode::Show,
            effects_mode: EffectsHidingMode::Never,
            health_below_percent: 25.0,
            hunger_below_percent: 25.0,
            health_trigger: ActivityTrigger::All,
            hunger_trigger: ActivityTrigger::All,
            show_held_item_tooltips: true,
            show_custom_stats: false,
            hide_jump_bar_idle: true,
            hotbar_active_ms: 3000,
            health_active_ticks: 60,
            food_active_ticks: 60,
            armor_active_ticks: 60,
            experience_active_ticks: 60,
            hotbar_bg_opacity: 1.0,
            hotbar_sel_opacity: 1.0,
            hotbar_items_opacity: 1.0,
            stats_opacity: 1.0,
            locator_opacity: 1.0,
            effects_bg_opacity: 1.0,
        }
    }
}

/// Effective rendering decision for a single HUD element this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Visibility {
    /// Draw normally at full opacity.
    Full,
    /// Draw with the given opacity in `0.0..=1.0`.
    Alpha(f32),
    /// Skip drawing completely.
    Hidden,
}

impl Visibility {
    pub fn alpha(self) -> f32 {
        match self {
            Self::Full => 1.0,
            Self::Alpha(a) => clamp_opacity(a),
            Self::Hidden => 0.0,
        }
    }
}

/// Clamp a unit opacity into `0.0..=1.0` (NaN maps to 1.0 so elements stay safe).
pub fn clamp_opacity(opacity: f32) -> f32 {
    if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Convert a percentage (`0..=100`) to a unit opacity (`0.0..=1.0`).
pub fn percent_to_opacity(percent: f64) -> f32 {
    if percent.is_finite() {
        (percent / 100.0).clamp(0.0, 1.0) as f32
    } else {
        1.0
    }
}

/// Apply an opacity multiplier to a straight-alpha ARGB color (`0xAARRGGBB`).
pub fn tint_argb(base: u32, opacity: f32) -> u32 {
    let a = ((base >> 24) & 0xFF) as f32;
    let scaled = (a * clamp_opacity(opacity)).round().clamp(0.0, 255.0) as u32;
    (scaled << 24) | (base & 0x00FF_FFFF)
}

/// Compute element visibility from its active state, inactivity mode, and configured opacity.
///
/// Mirrors Auto-Hide Hotbar's documented rule:
/// - In `Nothing` or `Hide`, the element uses `configured_opacity` when active.
/// - In `Opacity`, the element is opaque when active and dims to `configured_opacity` when inactive.
pub fn element_visibility(active: bool, mode: InactivityMode, configured_opacity: f32) -> Visibility {
    let op = clamp_opacity(configured_opacity);
    match mode {
        InactivityMode::Nothing => {
            if op >= 0.999 {
                Visibility::Full
            } else {
                Visibility::Alpha(op)
            }
        }
        InactivityMode::Opacity => {
            if active {
                Visibility::Full
            } else if op <= 0.001 {
                Visibility::Hidden
            } else {
                Visibility::Alpha(op)
            }
        }
        InactivityMode::Hide => {
            if !active || op <= 0.001 {
                Visibility::Hidden
            } else if op >= 0.999 {
                Visibility::Full
            } else {
                Visibility::Alpha(op)
            }
        }
    }
}

/// Compute air bubble visibility for its dedicated display mode.
pub fn air_visibility(mode: AirDisplayMode, configured_opacity: f32) -> Visibility {
    match mode {
        AirDisplayMode::Show => Visibility::Full,
        AirDisplayMode::Opacity => {
            let op = clamp_opacity(configured_opacity);
            if op <= 0.001 {
                Visibility::Hidden
            } else {
                Visibility::Alpha(op)
            }
        }
        AirDisplayMode::Hide => Visibility::Hidden,
    }
}

/// Compute `(background_alpha, dot_alpha)` for the locator bar.
/// Returns `None` when vanilla should draw unchanged (`Show`).
pub fn locator_alphas(mode: LocatorDisplayMode, configured_opacity: f32) -> Option<(f32, f32)> {
    let op = clamp_opacity(configured_opacity);
    match mode {
        LocatorDisplayMode::Show => None,
        LocatorDisplayMode::Opacity => {
            if op >= 0.999 {
                None
            } else {
                Some((op, op))
            }
        }
        LocatorDisplayMode::NoBackground => Some((0.0, 1.0)),
        LocatorDisplayMode::OpacityAndNoBackground => Some((0.0, op)),
        LocatorDisplayMode::Hide => Some((0.0, 0.0)),
    }
}

/// Vanilla HUD position `(x, y)` for the `slot_1_based`-th status effect in a row.
/// Beneficial effects occupy the top row (`y = 1`); harmful and neutral occupy the row below (`y = 27`).
pub fn effect_slot_pos(screen_w: i32, beneficial: bool, slot_1_based: i32) -> (i32, i32) {
    let x = screen_w - 25 * slot_1_based;
    let y = if beneficial { 1 } else { 27 };
    (x, y)
}

/// Wrap an angle in degrees into `[-180, 180)`.
pub fn wrap_degrees(angle: f32) -> f32 {
    let mut a = angle % 360.0;
    if a >= 180.0 {
        a -= 360.0;
    }
    if a < -180.0 {
        a += 360.0;
    }
    a
}

/// Vanilla horizontal angle offset (degrees) from camera yaw toward a world point.
pub fn locator_yaw_to(cam_pos: [f64; 3], cam_yaw: f32, target: [f64; 3]) -> f64 {
    let (x, z) = (-(cam_pos[2] - target[2]), cam_pos[0] - target[0]);
    let angle = z.atan2(x) as f32 * (180.0 / std::f32::consts::PI);
    f64::from(wrap_degrees(angle - cam_yaw))
}

/// Screen X position of a 9x9 locator bar dot for `yaw_angle_deg`, or `None` outside `(-60, 60]`.
/// `NaN` stays visible at the center, matching vanilla.
pub fn locator_dot_x(screen_w: i32, yaw_angle_deg: f64) -> Option<i32> {
    if yaw_angle_deg <= -60.0 || yaw_angle_deg > 60.0 {
        return None;
    }
    let middle = ((screen_w - 9) as f32 / 2.0).ceil() as i32;
    let dot = (yaw_angle_deg * 173.0 / 2.0 / 60.0).floor() as i32;
    Some(middle + dot)
}

/// Default vanilla locator bar dot sprite name for a given distance in blocks.
pub fn locator_sprite_for_distance(distance: f32) -> &'static str {
    if distance < 128.0 {
        "hud/locator_bar_dot/default_0"
    } else if distance < 230.0 {
        "hud/locator_bar_dot/default_1"
    } else if distance < 332.0 {
        "hud/locator_bar_dot/default_2"
    } else {
        "hud/locator_bar_dot/default_3"
    }
}

/// Java `UUID.hashCode()` for default waypoint colour generation.
pub fn locator_uuid_hash(uuid: u128) -> i32 {
    let hilo = (uuid >> 64) as u64 ^ uuid as u64;
    ((hilo >> 32) as i32) ^ (hilo as i32)
}

/// Java `String.hashCode()` for named waypoint colour generation.
pub fn locator_string_hash(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

/// Vanilla `ARGB.setBrightness`, used to derive bright default colours from waypoint ids.
pub fn locator_set_brightness(color: u32, brightness: f32) -> u32 {
    let [alpha, r, g, b] = color.to_be_bytes().map(i32::from);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let range = (max - min) as f32;
    let saturation = if max != 0 { range / max as f32 } else { 0.0 };
    let argb =
        |r: i32, g: i32, b: i32| u32::from_be_bytes([alpha as u8, r as u8, g as u8, b as u8]);
    let round = |v: f32| (v * 255.0).round() as i32;
    if saturation == 0.0 {
        let v = round(brightness);
        return argb(v, v, v);
    }
    let (cr, cg, cb) = (
        (max - r) as f32 / range,
        (max - g) as f32 / range,
        (max - b) as f32 / range,
    );
    let mut hue = if r == max {
        cb - cg
    } else if g == max {
        2.0 + cr - cb
    } else {
        4.0 + cg - cr
    } / 6.0;
    if hue < 0.0 {
        hue += 1.0;
    }
    let segment = (hue - hue.floor()) * 6.0;
    let offset = segment - segment.floor();
    let primary = brightness * (1.0 - saturation);
    let secondary = brightness * (1.0 - saturation * offset);
    let tertiary = brightness * (1.0 - saturation * (1.0 - offset));
    let full = round(brightness);
    match segment as i32 {
        0 => argb(full, round(tertiary), round(primary)),
        1 => argb(round(secondary), full, round(primary)),
        2 => argb(round(primary), full, round(tertiary)),
        3 => argb(round(primary), round(secondary), full),
        4 => argb(round(tertiary), round(primary), full),
        5 => argb(full, round(primary), round(secondary)),
        _ => argb(r, g, b),
    }
}

/// Vertical arrow direction for a horizon-level waypoint (`-1` down, `0` none, `1` up).
pub fn locator_horizon_pitch(pitch_deg: f32, fov_deg: f32) -> i8 {
    let h = if pitch_deg <= -90.0 {
        f64::NEG_INFINITY
    } else if pitch_deg >= 90.0 {
        f64::INFINITY
    } else {
        let rad = std::f32::consts::PI / 180.0;
        let denom = f64::from(fov_deg / 2.0 * rad).tan();
        if denom.abs() <= 1e-6 {
            0.0
        } else {
            f64::from(pitch_deg * rad).tan() / denom
        }
    };
    if h < -1.0 {
        -1
    } else if h > 1.0 {
        1
    } else {
        0
    }
}

fn mul_mat4_vec4(m: &[f32; 16], v: [f32; 4]) -> [f32; 4] {
    [
        m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12] * v[3],
        m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13] * v[3],
        m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14] * v[3],
        m[3] * v[0] + m[7] * v[1] + m[11] * v[2] + m[15] * v[3],
    ]
}

/// Vertical arrow direction for a block waypoint (`-1` down, `0` none, `1` up).
/// Uses clip-space `w < 0` so behind-camera detection works with reversed-Z projections.
pub fn locator_block_pitch(
    cam_pos: [f64; 3],
    target: [f64; 3],
    view: &[f32; 16],
    proj: &[f32; 16],
) -> i8 {
    let rel = [
        (target[0] - cam_pos[0]) as f32,
        (target[1] - cam_pos[1]) as f32,
        (target[2] - cam_pos[2]) as f32,
        1.0,
    ];
    let v = mul_mat4_vec4(view, rel);
    let c = mul_mat4_vec4(proj, v);
    if c[3].abs() <= 1e-6 {
        return 0;
    }
    let ndc_y = c[1] / c[3];
    let behind = c[3] < 0.0;
    let check_y = if behind { -ndc_y } else { ndc_y };
    if behind {
        if check_y > 0.0 {
            1
        } else if check_y < 0.0 {
            -1
        } else {
            0
        }
    } else if check_y < -1.0 {
        -1
    } else if check_y > 1.0 {
        1
    } else {
        0
    }
}

/// Check whether `current / max` is strictly below `threshold_percent`.
/// Returns `false` if `threshold_percent <= 0` or `max <= 0`.
pub fn is_below_percent(current: f32, max: f32, threshold_percent: f32) -> bool {
    if !threshold_percent.is_finite() || threshold_percent <= 0.0 || !max.is_finite() || max <= 0.0 {
        return false;
    }
    let ratio_percent = (current / max) * 100.0;
    ratio_percent < threshold_percent
}

/// Tracks the last observed values and activation timestamps for all HUD elements.
#[derive(Clone, Debug, Default)]
pub struct HudTracker {
    // Hotbar
    last_selected_slot: Option<usize>,
    last_hotbar_fingerprint: Option<u64>,
    hotbar_last_active_ms: i64,
    hotbar_seen: bool,

    // Health
    last_health: Option<i32>,
    last_absorption: Option<i32>,
    health_last_active_tick: i32,
    health_seen: bool,

    // Hunger
    last_food: Option<i32>,
    food_last_active_tick: i32,
    food_seen: bool,

    // Armor
    last_armor: Option<i32>,
    armor_last_active_tick: i32,
    armor_seen: bool,

    // Experience
    last_xp_level: Option<i32>,
    last_xp_total: Option<i32>,
    xp_last_active_tick: i32,
    xp_seen: bool,

    // Cached stats for inventory overlay
    pub cached_health: f32,
    pub cached_max_health: f32,
    pub cached_absorption: f32,
    pub cached_food: i32,
    pub cached_armor: i32,
    pub cached_air: i32,
    pub cached_max_air: i32,
    pub cached_xp_level: i32,

    // Fallback monotonic clock (ms) advanced by client ticks when needed
    pub clock_ms: i64,
}

impl HudTracker {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Update hotbar activity state. Returns whether the hotbar is currently active.
    pub fn update_hotbar(
        &mut self,
        now_ms: i64,
        selected_slot: usize,
        fingerprint: u64,
        active_window_ms: i64,
    ) -> bool {
        let changed = self.last_selected_slot != Some(selected_slot)
            || self.last_hotbar_fingerprint != Some(fingerprint);
        if !self.hotbar_seen || changed {
            self.hotbar_seen = true;
            self.last_selected_slot = Some(selected_slot);
            self.last_hotbar_fingerprint = Some(fingerprint);
            self.hotbar_last_active_ms = now_ms;
        }
        let window = active_window_ms.max(0);
        now_ms.saturating_sub(self.hotbar_last_active_ms) <= window
    }

    /// Query hotbar activity without mutating timestamps (for draw hooks).
    pub fn is_hotbar_active(&self, now_ms: i64, active_window_ms: i64) -> bool {
        if !self.hotbar_seen {
            return true;
        }
        now_ms.saturating_sub(self.hotbar_last_active_ms) <= active_window_ms.max(0)
    }

    /// Update health activity and return whether the health bar is currently active.
    #[allow(clippy::too_many_arguments)]
    pub fn update_health(
        &mut self,
        tick: i32,
        health: f32,
        max_health: f32,
        absorption: f32,
        threshold_percent: f32,
        trigger: ActivityTrigger,
        active_ticks: i32,
    ) -> bool {
        self.cached_health = health;
        self.cached_max_health = max_health;
        self.cached_absorption = absorption;

        let h_int = health.ceil() as i32;
        let a_int = absorption.ceil() as i32;
        let below = is_below_percent(health, max_health, threshold_percent);
        let changed = self.last_health != Some(h_int) || self.last_absorption != Some(a_int);

        if !self.health_seen {
            self.health_seen = true;
            self.last_health = Some(h_int);
            self.last_absorption = Some(a_int);
            self.health_last_active_tick = tick;
        } else if changed {
            self.last_health = Some(h_int);
            self.last_absorption = Some(a_int);
            if matches!(trigger, ActivityTrigger::All) {
                self.health_last_active_tick = tick;
            }
        }

        if below {
            self.health_last_active_tick = tick;
            return true;
        }

        match trigger {
            ActivityTrigger::All => {
                tick.saturating_sub(self.health_last_active_tick) <= active_ticks.max(0)
            }
            ActivityTrigger::BelowPercent => false,
        }
    }

    /// Update hunger activity and return whether the hunger bar is currently active.
    pub fn update_hunger(
        &mut self,
        tick: i32,
        food: i32,
        threshold_percent: f32,
        trigger: ActivityTrigger,
        active_ticks: i32,
    ) -> bool {
        self.cached_food = food;
        let below = is_below_percent(food as f32, 20.0, threshold_percent);
        let changed = self.last_food != Some(food);

        if !self.food_seen {
            self.food_seen = true;
            self.last_food = Some(food);
            self.food_last_active_tick = tick;
        } else if changed {
            self.last_food = Some(food);
            if matches!(trigger, ActivityTrigger::All) {
                self.food_last_active_tick = tick;
            }
        }

        if below {
            self.food_last_active_tick = tick;
            return true;
        }

        match trigger {
            ActivityTrigger::All => {
                tick.saturating_sub(self.food_last_active_tick) <= active_ticks.max(0)
            }
            ActivityTrigger::BelowPercent => false,
        }
    }

    /// Update armor activity and return whether the armor bar is currently active.
    pub fn update_armor(&mut self, tick: i32, armor: i32, active_ticks: i32) -> bool {
        self.cached_armor = armor;
        let changed = self.last_armor != Some(armor);
        if !self.armor_seen || changed {
            self.armor_seen = true;
            self.last_armor = Some(armor);
            self.armor_last_active_tick = tick;
        }
        tick.saturating_sub(self.armor_last_active_tick) <= active_ticks.max(0)
    }

    /// Update experience activity and return whether the XP bar is currently active.
    pub fn update_experience(
        &mut self,
        tick: i32,
        level: i32,
        total_xp: i32,
        active_ticks: i32,
    ) -> bool {
        self.cached_xp_level = level;
        let changed = self.last_xp_level != Some(level) || self.last_xp_total != Some(total_xp);
        if !self.xp_seen || changed {
            self.xp_seen = true;
            self.last_xp_level = Some(level);
            self.last_xp_total = Some(total_xp);
            self.xp_last_active_tick = tick;
        }
        tick.saturating_sub(self.xp_last_active_tick) <= active_ticks.max(0)
    }

    pub fn is_experience_active(&self, tick: i32, active_ticks: i32) -> bool {
        if !self.xp_seen {
            return true;
        }
        tick.saturating_sub(self.xp_last_active_tick) <= active_ticks.max(0)
    }

    /// Format a compact stats summary for the optional inventory text overlay.
    pub fn format_stats_lines(&self) -> Vec<String> {
        let mut lines = Vec::with_capacity(5);
        let hearts = (self.cached_health / 2.0 * 10.0).round() / 10.0;
        let max_hearts = (self.cached_max_health / 2.0 * 10.0).round() / 10.0;
        if self.cached_absorption > 0.0 {
            let abs = (self.cached_absorption / 2.0 * 10.0).round() / 10.0;
            lines.push(format!("HP: {hearts}/{max_hearts} (+{abs})"));
        } else {
            lines.push(format!("HP: {hearts}/{max_hearts}"));
        }
        lines.push(format!("Food: {}/20", self.cached_food));
        if self.cached_armor > 0 {
            lines.push(format!("Armor: {}", self.cached_armor));
        }
        if self.cached_max_air > 0 && self.cached_air < self.cached_max_air {
            lines.push(format!("Air: {}/{}", self.cached_air.max(0), self.cached_max_air));
        }
        if self.cached_xp_level > 0 {
            lines.push(format!("Level: {}", self.cached_xp_level));
        }
        lines
    }
}

/// FNV-1a 64-bit helper for lightweight hotbar/item fingerprinting without pulling extra crates.
pub fn fnv_hash_update(hash: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
}

pub const FNV_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotbar_activity_and_timeout() {
        let mut t = HudTracker::default();
        assert!(t.update_hotbar(1000, 0, 11, 3000));
        assert!(t.update_hotbar(4000, 0, 11, 3000));
        assert!(!t.update_hotbar(4001, 0, 11, 3000));
        // Slot change re-activates immediately
        assert!(t.update_hotbar(4002, 1, 11, 3000));
        // Item fingerprint change re-activates immediately
        assert!(t.update_hotbar(8000, 1, 99, 3000));
        assert!(!t.update_hotbar(11_001, 1, 99, 3000));
    }

    #[test]
    fn health_triggers_and_thresholds() {
        let mut t = HudTracker::default();
        assert!(t.update_health(0, 20.0, 20.0, 0.0, 25.0, ActivityTrigger::All, 60));
        assert!(!t.update_health(61, 20.0, 20.0, 0.0, 25.0, ActivityTrigger::All, 60));
        // Taking damage re-activates in All mode
        assert!(t.update_health(62, 18.0, 20.0, 0.0, 25.0, ActivityTrigger::All, 60));
        assert!(!t.update_health(123, 18.0, 20.0, 0.0, 25.0, ActivityTrigger::All, 60));

        // OnlyBelowPercent ignores changes above threshold
        let mut t2 = HudTracker::default();
        assert!(!t2.update_health(0, 20.0, 20.0, 0.0, 25.0, ActivityTrigger::BelowPercent, 60));
        assert!(!t2.update_health(10, 10.0, 20.0, 0.0, 25.0, ActivityTrigger::BelowPercent, 60));
        // Below 25% of 20 (= 5.0) activates
        assert!(t2.update_health(15, 4.0, 20.0, 0.0, 25.0, ActivityTrigger::BelowPercent, 60));
        // Recovering above threshold deactivates immediately
        assert!(!t2.update_health(16, 6.0, 20.0, 0.0, 25.0, ActivityTrigger::BelowPercent, 60));
    }

    #[test]
    fn hunger_triggers_and_thresholds() {
        let mut t = HudTracker::default();
        assert!(t.update_hunger(0, 20, 25.0, ActivityTrigger::All, 40));
        assert!(!t.update_hunger(41, 20, 25.0, ActivityTrigger::All, 40));
        assert!(t.update_hunger(42, 18, 25.0, ActivityTrigger::All, 40));

        let mut t2 = HudTracker::default();
        assert!(!t2.update_hunger(0, 12, 25.0, ActivityTrigger::BelowPercent, 40));
        assert!(t2.update_hunger(1, 4, 25.0, ActivityTrigger::BelowPercent, 40));
        assert!(!t2.update_hunger(2, 6, 25.0, ActivityTrigger::BelowPercent, 40));
    }

    #[test]
    fn armor_timeout() {
        let mut t = HudTracker::default();
        assert!(t.update_armor(0, 10, 20));
        assert!(!t.update_armor(21, 10, 20));
        assert!(t.update_armor(22, 12, 20));
        assert!(!t.update_armor(43, 12, 20));
    }

    #[test]
    fn experience_timeout() {
        let mut t = HudTracker::default();
        assert!(t.update_experience(0, 1, 10, 60));
        assert!(!t.update_experience(61, 1, 10, 60));
        assert!(t.update_experience(62, 1, 12, 60));
        assert!(t.update_experience(120, 2, 12, 60));
    }

    #[test]
    fn air_display_mode() {
        assert_eq!(air_visibility(AirDisplayMode::Show, 0.2), Visibility::Full);
        assert_eq!(
            air_visibility(AirDisplayMode::Opacity, 0.3),
            Visibility::Alpha(0.3)
        );
        assert_eq!(
            air_visibility(AirDisplayMode::Opacity, 0.0),
            Visibility::Hidden
        );
        assert_eq!(air_visibility(AirDisplayMode::Hide, 0.9), Visibility::Hidden);
    }

    #[test]
    fn effects_filtering() {
        assert!(!EffectsHidingMode::Never.should_hide(true, -1));
        assert!(EffectsHidingMode::Ambient.should_hide(true, 100));
        assert!(!EffectsHidingMode::Ambient.should_hide(false, -1));
        assert!(EffectsHidingMode::Infinite.should_hide(false, -1));
        assert!(!EffectsHidingMode::Infinite.should_hide(true, 100));
        assert!(EffectsHidingMode::AmbientAndInfinite.should_hide(true, 100));
        assert!(EffectsHidingMode::AmbientAndInfinite.should_hide(false, -1));
        assert!(!EffectsHidingMode::AmbientAndInfinite.should_hide(false, 100));
        assert!(EffectsHidingMode::All.should_hide(false, 100));
    }

    #[test]
    fn opacity_and_element_visibility() {
        assert_eq!(tint_argb(0xFFFF_FFFF, 0.5), 0x80FF_FFFF);
        assert_eq!(tint_argb(0xFFFF_FFFF, 0.0), 0x00FF_FFFF);
        assert_eq!(tint_argb(0x8011_2233, 0.5), 0x4011_2233);
        assert_eq!(clamp_opacity(f32::NAN), 1.0);
        assert_eq!(clamp_opacity(1.5), 1.0);
        assert_eq!(clamp_opacity(-0.5), 0.0);

        assert_eq!(
            element_visibility(false, InactivityMode::Hide, 1.0),
            Visibility::Hidden
        );
        assert_eq!(
            element_visibility(true, InactivityMode::Hide, 0.5),
            Visibility::Alpha(0.5)
        );
        assert_eq!(
            element_visibility(true, InactivityMode::Opacity, 0.25),
            Visibility::Full
        );
        assert_eq!(
            element_visibility(false, InactivityMode::Opacity, 0.25),
            Visibility::Alpha(0.25)
        );
        assert_eq!(
            element_visibility(false, InactivityMode::Nothing, 0.6),
            Visibility::Alpha(0.6)
        );
    }

    #[test]
    fn inventory_stats_formatting() {
        let t = HudTracker {
            cached_health: 15.0,
            cached_max_health: 20.0,
            cached_absorption: 4.0,
            cached_food: 18,
            cached_armor: 12,
            cached_air: 150,
            cached_max_air: 300,
            cached_xp_level: 7,
            ..Default::default()
        };
        let lines = t.format_stats_lines();
        assert_eq!(
            lines,
            vec![
                "HP: 7.5/10 (+2)",
                "Food: 18/20",
                "Armor: 12",
                "Air: 150/300",
                "Level: 7"
            ]
        );
    }

    #[test]
    fn effect_blacklist_matching() {
        let list = vec![
            "night_vision".to_owned(),
            "  MINECRAFT:Speed ".to_owned(),
            "mymod:glow".to_owned(),
            "".to_owned(),
        ];
        assert!(is_effect_blacklisted("minecraft:night_vision", &list));
        assert!(is_effect_blacklisted("minecraft:speed", &list));
        assert!(is_effect_blacklisted("mymod:glow", &list));
        assert!(!is_effect_blacklisted("other:night_vision", &list));
        assert!(!is_effect_blacklisted("minecraft:haste", &list));
        assert!(!is_effect_blacklisted("minecraft:speed", &[]));
    }

    #[test]
    fn choice_index_round_trips() {
        for i in 0..3 {
            assert_eq!(InactivityMode::from_choice(i).choice_index(), i as usize);
            assert_eq!(AirDisplayMode::from_choice(i).choice_index(), i as usize);
        }
        for i in 0..2 {
            assert_eq!(ActivityTrigger::from_choice(i).choice_index(), i as usize);
        }
        for i in 0..5 {
            assert_eq!(LocatorDisplayMode::from_choice(i).choice_index(), i as usize);
            assert_eq!(EffectsHidingMode::from_choice(i).choice_index(), i as usize);
        }
    }

    #[test]
    fn defaults_in_range() {
        let d = ModConfig::default();
        assert!(d.hotbar_active_ms >= 0);
        assert!(d.health_active_ticks >= 0);
        assert!(d.show_held_item_tooltips);
        assert_eq!(d.hotbar_bg_opacity, 1.0);
        assert_eq!(d.hotbar_sel_opacity, 1.0);
        assert_eq!(d.hotbar_items_opacity, 1.0);
        assert_eq!(d.stats_opacity, 1.0);
        assert_eq!(d.locator_opacity, 1.0);
        assert_eq!(d.effects_bg_opacity, 1.0);
    }

    #[test]
    fn effect_rows_split_beneficial_and_harmful() {
        assert_eq!(effect_slot_pos(400, true, 1), (375, 1));
        assert_eq!(effect_slot_pos(400, true, 2), (350, 1));
        assert_eq!(effect_slot_pos(400, false, 1), (375, 27));
        assert_eq!(effect_slot_pos(400, false, 3), (325, 27));
    }

    #[test]
    fn locator_mode_alphas_and_math() {
        assert_eq!(locator_alphas(LocatorDisplayMode::Show, 0.3), None);
        assert_eq!(
            locator_alphas(LocatorDisplayMode::Opacity, 1.0),
            None
        );
        assert_eq!(
            locator_alphas(LocatorDisplayMode::Opacity, 0.4),
            Some((0.4, 0.4))
        );
        assert_eq!(
            locator_alphas(LocatorDisplayMode::NoBackground, 0.2),
            Some((0.0, 1.0))
        );
        assert_eq!(
            locator_alphas(LocatorDisplayMode::OpacityAndNoBackground, 0.5),
            Some((0.0, 0.5))
        );
        assert_eq!(
            locator_alphas(LocatorDisplayMode::Hide, 0.9),
            Some((0.0, 0.0))
        );

        assert_eq!(locator_sprite_for_distance(10.0), "hud/locator_bar_dot/default_0");
        assert_eq!(locator_sprite_for_distance(128.0), "hud/locator_bar_dot/default_1");
        assert_eq!(locator_sprite_for_distance(230.0), "hud/locator_bar_dot/default_2");
        assert_eq!(locator_sprite_for_distance(332.0), "hud/locator_bar_dot/default_3");

        assert_eq!(locator_dot_x(427, -60.0), None);
        assert_eq!(locator_dot_x(427, 60.1), None);
        assert_eq!(locator_dot_x(427, 0.0), Some(209));
        assert!(locator_dot_x(427, f64::NAN).is_some());

        // Straight ahead (south, +Z) with yaw 0 gives ~0 deg offset
        let ahead = locator_yaw_to([0.0, 64.0, 0.0], 0.0, [0.0, 64.0, 10.0]);
        assert!(ahead.abs() < 0.01, "ahead yaw={ahead}");

        // Horizon arrow direction
        assert_eq!(locator_horizon_pitch(0.0, 70.0), 0);
        assert_eq!(locator_horizon_pitch(80.0, 70.0), 1);
        assert_eq!(locator_horizon_pitch(-80.0, 70.0), -1);

        // Brightness scaling keeps alpha intact
        let bright = locator_set_brightness(0xFF20_4080, 0.9);
        assert_eq!(bright >> 24, 0xFF);
        assert_eq!(bright & 0xFF, 230);

        // Block pitch with simple identity view and perspective-like projection (clip_w = -z)
        let identity = [
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ];
        let proj = [
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 0.0, -1.0,
            0.0, 0.0, 1.0, 0.0,
        ];
        assert_eq!(locator_block_pitch([0.0, 0.0, 0.0], [0.0, 0.0, -10.0], &identity, &proj), 0);
        assert_eq!(locator_block_pitch([0.0, 0.0, 0.0], [0.0, 20.0, -10.0], &identity, &proj), 1);
        assert_eq!(locator_block_pitch([0.0, 0.0, 0.0], [0.0, -20.0, -10.0], &identity, &proj), -1);
        assert_eq!(locator_block_pitch([0.0, 0.0, 0.0], [0.0, 5.0, 10.0], &identity, &proj), 1);
        assert_eq!(locator_block_pitch([0.0, 0.0, 0.0], [0.0, -5.0, 10.0], &identity, &proj), -1);
    }
}
