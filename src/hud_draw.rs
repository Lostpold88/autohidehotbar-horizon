//! Redraw helpers for dimmed/filtered HUD layers using vanilla sprite names and layout math.
use crate::rules::{
    Visibility, effect_slot_pos, locator_block_pitch, locator_dot_x, locator_horizon_pitch,
    locator_set_brightness, locator_sprite_for_distance, locator_string_hash, locator_uuid_hash,
    locator_yaw_to, tint_argb, wrap_degrees,
};
use mod_api::client::hud_layout::{Blend, HeartKind};
use mod_api::{
    ActiveEffect, Camera, ClientHost, ClientWaypointEntry, ClientWaypointId, ClientWaypointTarget,
    DrawContext, EffectCategory, GuiDraw, HealthInputs, ItemStack, Text,
};
use std::borrow::Cow;

const WHITE: u32 = 0xFFFF_FFFF;

fn ceil_i32(v: f32) -> i32 {
    f64::from(v).ceil() as i32
}

fn sprite_draw(
    name: &'static str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    region: Option<[i32; 4]>,
    alpha: f32,
) -> GuiDraw {
    GuiDraw::Sprite {
        sprite: Cow::Borrowed(name),
        x,
        y,
        w,
        h,
        region,
        color: tint_argb(WHITE, alpha),
        blend: Blend::Textured,
    }
}

fn heart_sprite(
    kind: Option<HeartKind>,
    absorbing: bool,
    hardcore: bool,
    half: bool,
    blink: bool,
) -> &'static str {
    let table: [&'static str; 8] = match (kind, absorbing) {
        (None, _) => [
            "hud/heart/container",
            "hud/heart/container_blinking",
            "hud/heart/container",
            "hud/heart/container_blinking",
            "hud/heart/container_hardcore",
            "hud/heart/container_hardcore_blinking",
            "hud/heart/container_hardcore",
            "hud/heart/container_hardcore_blinking",
        ],
        (_, true) => [
            "hud/heart/absorbing_full",
            "hud/heart/absorbing_full_blinking",
            "hud/heart/absorbing_half",
            "hud/heart/absorbing_half_blinking",
            "hud/heart/absorbing_hardcore_full",
            "hud/heart/absorbing_hardcore_full_blinking",
            "hud/heart/absorbing_hardcore_half",
            "hud/heart/absorbing_hardcore_half_blinking",
        ],
        (Some(HeartKind::Normal), _) => [
            "hud/heart/full",
            "hud/heart/full_blinking",
            "hud/heart/half",
            "hud/heart/half_blinking",
            "hud/heart/hardcore_full",
            "hud/heart/hardcore_full_blinking",
            "hud/heart/hardcore_half",
            "hud/heart/hardcore_half_blinking",
        ],
        (Some(HeartKind::Poisoned), _) => [
            "hud/heart/poisoned_full",
            "hud/heart/poisoned_full_blinking",
            "hud/heart/poisoned_half",
            "hud/heart/poisoned_half_blinking",
            "hud/heart/poisoned_hardcore_full",
            "hud/heart/poisoned_hardcore_full_blinking",
            "hud/heart/poisoned_hardcore_half",
            "hud/heart/poisoned_hardcore_half_blinking",
        ],
        (Some(HeartKind::Withered), _) => [
            "hud/heart/withered_full",
            "hud/heart/withered_full_blinking",
            "hud/heart/withered_half",
            "hud/heart/withered_half_blinking",
            "hud/heart/withered_hardcore_full",
            "hud/heart/withered_hardcore_full_blinking",
            "hud/heart/withered_hardcore_half",
            "hud/heart/withered_hardcore_half_blinking",
        ],
        (Some(HeartKind::Frozen), _) => [
            "hud/heart/frozen_full",
            "hud/heart/frozen_full_blinking",
            "hud/heart/frozen_half",
            "hud/heart/frozen_half_blinking",
            "hud/heart/frozen_hardcore_full",
            "hud/heart/frozen_hardcore_full_blinking",
            "hud/heart/frozen_hardcore_half",
            "hud/heart/frozen_hardcore_half_blinking",
        ],
    };
    table[usize::from(hardcore) * 4 + usize::from(half) * 2 + usize::from(blink)]
}

/// Build custom player-health rows where each row has its own visibility/opacity.
pub fn build_health_rows(
    i: &HealthInputs,
    w: i32,
    h: i32,
    health_vis: Visibility,
    hunger_vis: Visibility,
    armor_vis: Visibility,
    air_vis: Visibility,
) -> Vec<GuiDraw> {
    let mut out = Vec::new();
    let (x_left, x_right, y_base) = (w / 2 - 91, w / 2 + 91, h - 39);
    let current = ceil_i32(i.health);
    let max_health = i.max_health.max(current as f32);
    let absorption = ceil_i32(i.absorption);
    let rows = ceil_i32((max_health + absorption as f32) / 2.0 / 10.0).max(1);
    let row_height = (10 - (rows - 2)).max(3);
    let mut y_air = y_base - 10;

    // Armor row
    if i.armor > 0 && !matches!(armor_vis, Visibility::Hidden) {
        let a = armor_vis.alpha();
        let y = y_base - (rows - 1) * row_height - 10;
        for n in 0..10 {
            let x = x_left + n * 8;
            let name = if n * 2 + 1 < i.armor {
                "hud/armor_full"
            } else if n * 2 + 1 == i.armor {
                "hud/armor_half"
            } else {
                "hud/armor_empty"
            };
            out.push(sprite_draw(name, x, y, 9, 9, None, a));
        }
    }

    // Health hearts row(s)
    if !matches!(health_vis, Visibility::Hidden) {
        let a = health_vis.alpha();
        let containers = f64::from(max_health / 2.0).ceil() as i32;
        let absorb_containers = (f64::from(absorption) / 2.0).ceil() as i32;
        let offset_index = if i.regeneration {
            i.tick % ceil_i32(max_health + 5.0).max(1)
        } else {
            -1
        };
        for c in (0..containers + absorb_containers).rev() {
            let (row, column) = (c / 10, c % 10);
            let x = x_left + column * 8;
            let mut y = y_base - row * row_height;
            if c < containers && c == offset_index {
                y -= 2;
            }
            out.push(sprite_draw(
                heart_sprite(None, false, i.hardcore, false, false),
                x,
                y,
                9,
                9,
                None,
                a,
            ));
            let halves = c * 2;
            if c >= containers {
                let ah = halves - containers * 2;
                if ah < absorption {
                    let withered = i.kind == HeartKind::Withered;
                    out.push(sprite_draw(
                        heart_sprite(
                            Some(i.kind),
                            !withered,
                            i.hardcore,
                            ah + 1 == absorption,
                            false,
                        ),
                        x,
                        y,
                        9,
                        9,
                        None,
                        a,
                    ));
                }
            }
            if halves < current {
                out.push(sprite_draw(
                    heart_sprite(
                        Some(i.kind),
                        false,
                        i.hardcore,
                        halves + 1 == current,
                        false,
                    ),
                    x,
                    y,
                    9,
                    9,
                    None,
                    a,
                ));
            }
        }
    }

    // Food row
    if i.vehicle_hearts == 0 {
        if !matches!(hunger_vis, Visibility::Hidden) {
            let a = hunger_vis.alpha();
            let (empty, half, full) = if i.hunger {
                (
                    "hud/food_empty_hunger",
                    "hud/food_half_hunger",
                    "hud/food_full_hunger",
                )
            } else {
                ("hud/food_empty", "hud/food_half", "hud/food_full")
            };
            for n in 0..10 {
                let x = x_right - n * 8 - 9;
                let y = y_base;
                out.push(sprite_draw(empty, x, y, 9, 9, None, a));
                if n * 2 + 1 < i.food {
                    out.push(sprite_draw(full, x, y, 9, 9, None, a));
                } else if n * 2 + 1 == i.food {
                    out.push(sprite_draw(half, x, y, 9, 9, None, a));
                }
            }
        }
        y_air -= 10;
    }

    // Air bubbles row
    let max_air = i.max_air.max(1);
    let air = i.air.clamp(0, max_air);
    if (i.under_water || air < max_air) && !matches!(air_vis, Visibility::Hidden) {
        let a = air_vis.alpha();
        let v_rows = (f64::from(i.vehicle_hearts.max(0)) / 10.0).ceil() as i32;
        let y = y_air.saturating_sub((v_rows - 1).max(0).saturating_mul(10));
        let bubble = |offset: i32| ceil_i32(((air + offset) * 10) as f32 / max_air as f32);
        let full = bubble(-2);
        let popping = bubble(0);
        let delay = i32::from(air != 0 && i.under_water);
        let empty = 10 - bubble(delay);
        for b in 1..=10 {
            let x = x_right - (b - 1) * 8 - 9;
            if b <= full {
                out.push(sprite_draw("hud/air", x, y, 9, 9, None, a));
            } else if full != popping && b == popping && i.under_water {
                out.push(sprite_draw("hud/air_bursting", x, y, 9, 9, None, a));
            } else if b > 10 - empty {
                out.push(sprite_draw("hud/air_empty", x, y, 9, 9, None, a));
            }
        }
    }

    out
}

/// Redraw the hotbar with tinted background, selection sprites, and item icons.
pub fn draw_dimmed_hotbar(
    draw: &mut dyn DrawContext,
    selected: usize,
    items: &[(u32, ItemStack)],
    offhand: Option<&ItemStack>,
    bg_alpha: f32,
    sel_alpha: f32,
) {
    let [wf, hf] = draw.size();
    let (w, h) = (wf as i32, hf as i32);
    let center = w / 2;
    let (x, y) = (center - 91, h - 22);

    let mut ops = Vec::with_capacity(3);
    if bg_alpha > 0.001 {
        ops.push(sprite_draw("hud/hotbar", x, y, 182, 22, None, bg_alpha));
    }
    if sel_alpha > 0.001 {
        let sel = (selected.min(8)) as i32;
        ops.push(sprite_draw(
            "hud/hotbar_selection",
            x - 1 + sel * 20,
            y - 1,
            24,
            23,
            None,
            sel_alpha,
        ));
    }
    if offhand.is_some() && bg_alpha > 0.001 {
        ops.push(sprite_draw(
            "hud/hotbar_offhand_left",
            center - 91 - 29,
            h - 23,
            29,
            24,
            None,
            bg_alpha,
        ));
    }
    if !ops.is_empty() {
        let _ = draw.gui_paint(&ops);
    }

    // Draw item icons with matching opacity when hotbar isn't fully transparent
    let item_alpha = bg_alpha.max(sel_alpha);
    if item_alpha > 0.001 {
        let tint = tint_argb(WHITE, item_alpha);
        let draw_item = |draw: &mut dyn DrawContext, stack: &ItemStack, at: [f32; 2]| {
            if item_alpha >= 0.999 {
                draw.gui_draw_item_with(stack, at, None);
            } else {
                draw.gui_draw_item_tinted(stack, at, None, tint);
            }
        };
        for (slot, stack) in items {
            if *slot < 9 {
                let ix = (x + 3 + *slot as i32 * 20) as f32;
                let iy = (y + 3) as f32;
                draw_item(draw, stack, [ix, iy]);
            }
        }
        if let Some(off) = offhand {
            let ox = (center - 91 - 26) as f32;
            let oy = (h - 16 - 3) as f32;
            draw_item(draw, off, [ox, oy]);
        }
    }
}

/// Redraw the vanilla experience bar and level number with custom alpha.
pub fn draw_dimmed_xp_bar(draw: &mut dyn DrawContext, progress: f32, level: i32, alpha: f32) {
    if alpha <= 0.001 {
        return;
    }
    let [wf, hf] = draw.size();
    let (w, h) = (wf as i32, hf as i32);
    let (left, top) = (w / 2 - 91, h - 32 + 3);
    let mut ops = Vec::with_capacity(7);
    ops.push(sprite_draw(
        "hud/experience_bar_background",
        left,
        top,
        182,
        5,
        None,
        alpha,
    ));
    let filled = (progress.clamp(0.0, 1.0) * 183.0) as i32;
    if filled > 0 {
        ops.push(sprite_draw(
            "hud/experience_bar_progress",
            left,
            top,
            filled,
            5,
            Some([182, 5, 0, 0]),
            alpha,
        ));
    }
    if level > 0 {
        let label = level.to_string();
        let tw = draw.text_width(&label) as i32;
        let tx = (w - tw) / 2;
        let ty = h - 24 - 9 - 2;
        let outline = tint_argb(0xFF00_0000, alpha);
        let fill = tint_argb(0xFF80_FF20, alpha);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            ops.push(GuiDraw::Text {
                text: Text::literal(label.clone()),
                x: tx + dx,
                y: ty + dy,
                color: outline,
                shadow: false,
            });
        }
        ops.push(GuiDraw::Text {
            text: Text::literal(label),
            x: tx,
            y: ty,
            color: fill,
            shadow: false,
        });
    }
    let _ = draw.gui_paint(&ops);
}

/// Convert a registry effect id (`minecraft:speed` or `mymod:glow`) to its GUI sprite name.
fn effect_sprite_name(id: &str) -> String {
    match id.split_once(':') {
        Some(("minecraft", path)) => format!("mob_effect/{path}"),
        Some((ns, path)) => format!("{ns}:mob_effect/{path}"),
        None => format!("mob_effect/{id}"),
    }
}

/// Redraw the locator bar with configurable background and dot opacity.
pub fn draw_locator_bar(
    draw: &mut dyn DrawContext,
    camera: &Camera,
    camera_uuid: Option<u128>,
    entries: &[ClientWaypointEntry],
    bg_alpha: f32,
    dot_alpha: f32,
) {
    let [wf, hf] = draw.size();
    let (w, h) = (wf as i32, hf as i32);
    let top = h - 32 + 3;
    let mut ops = Vec::with_capacity(1 + entries.len() * 2);

    if bg_alpha > 0.001 {
        ops.push(sprite_draw(
            "hud/locator_bar_background",
            w / 2 - 91,
            top,
            182,
            5,
            None,
            bg_alpha,
        ));
    }

    if dot_alpha > 0.001 && !entries.is_empty() {
        let cam_pos = camera.position;
        let dist_sq = |e: &ClientWaypointEntry| -> f64 {
            let d = |p: [f64; 3]| (0..3).map(|i| (p[i] - cam_pos[i]).powi(2)).sum::<f64>();
            match e.target {
                ClientWaypointTarget::Block(v) => d([
                    f64::from(v.x) + 0.5,
                    f64::from(v.y) + 0.5,
                    f64::from(v.z) + 0.5,
                ]),
                ClientWaypointTarget::Chunk([cx, cz]) => d([
                    f64::from(cx * 16 + 8) + 0.5,
                    cam_pos[1].floor() + 0.5,
                    f64::from(cz * 16 + 8) + 0.5,
                ]),
                _ => f64::INFINITY,
            }
        };

        let mut sorted: Vec<(f64, &ClientWaypointEntry)> =
            entries.iter().map(|e| (dist_sq(e), e)).collect();
        sorted.sort_by(|a, b| b.0.total_cmp(&a.0));

        for (d_sq, entry) in sorted {
            if let (Some(self_uuid), ClientWaypointId::Uuid(id_uuid)) = (camera_uuid, &entry.id)
                && *id_uuid == self_uuid
            {
                continue;
            }
            let yaw_angle = match entry.target {
                ClientWaypointTarget::Empty => f64::NAN,
                ClientWaypointTarget::Block(v) => locator_yaw_to(
                    cam_pos,
                    camera.yaw,
                    [
                        f64::from(v.x) + 0.5,
                        f64::from(v.y) + 0.5,
                        f64::from(v.z) + 0.5,
                    ],
                ),
                ClientWaypointTarget::Chunk([cx, cz]) => locator_yaw_to(
                    cam_pos,
                    camera.yaw,
                    [
                        f64::from(cx * 16 + 8) + 0.5,
                        cam_pos[1],
                        f64::from(cz * 16 + 8) + 0.5,
                    ],
                ),
                ClientWaypointTarget::Azimuth(a) => {
                    f64::from(wrap_degrees(a * (180.0 / std::f32::consts::PI) - camera.yaw))
                }
                _ => continue,
            };
            let Some(dot_x) = locator_dot_x(w, yaw_angle) else {
                continue;
            };
            let base_rgb = entry.color.map_or_else(
                || {
                    let hash = match &entry.id {
                        ClientWaypointId::Uuid(u) => locator_uuid_hash(*u),
                        ClientWaypointId::Name(n) => locator_string_hash(n),
                        _ => 0,
                    };
                    locator_set_brightness(0xFF00_0000 | hash as u32, 0.9)
                },
                |c| 0xFF00_0000 | c,
            );
            let distance = (d_sq as f32).sqrt();
            ops.push(GuiDraw::Sprite {
                sprite: Cow::Borrowed(locator_sprite_for_distance(distance)),
                x: dot_x,
                y: top - 2,
                w: 9,
                h: 9,
                region: None,
                color: tint_argb(base_rgb, dot_alpha),
                blend: Blend::Textured,
            });

            let dir = match entry.target {
                ClientWaypointTarget::Empty => 0,
                ClientWaypointTarget::Chunk(_) | ClientWaypointTarget::Azimuth(_) => {
                    locator_horizon_pitch(camera.pitch, camera.fov_degrees)
                }
                ClientWaypointTarget::Block(v) => locator_block_pitch(
                    cam_pos,
                    [
                        f64::from(v.x) + 0.5,
                        f64::from(v.y) + 0.5,
                        f64::from(v.z) + 0.5,
                    ],
                    &camera.view,
                    &camera.projection,
                ),
                _ => 0,
            };
            let arrow = match dir {
                -1 => Some((6, "hud/locator_bar_arrow_down")),
                1 => Some((-6, "hud/locator_bar_arrow_up")),
                _ => None,
            };
            if let Some((dy, arrow_sprite)) = arrow {
                ops.push(sprite_draw(
                    arrow_sprite,
                    dot_x + 1,
                    top + dy,
                    7,
                    5,
                    None,
                    dot_alpha,
                ));
            }
        }
    }

    if !ops.is_empty() {
        let _ = draw.gui_paint(&ops);
    }
}

/// Redraw filtered status effect icons in vanilla beneficial/harmful rows with configured background opacity.
pub fn draw_filtered_effects(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    effects: &[ActiveEffect],
    bg_alpha: f32,
) {
    if effects.is_empty() {
        return;
    }
    let [wf, _] = draw.size();
    let w = wf as i32;
    let mut ops = Vec::with_capacity(effects.len() * 2);
    let (mut beneficial_idx, mut other_idx) = (0i32, 0i32);

    for e in effects.iter().filter(|e| e.show_icon) {
        let beneficial = matches!(e.id.category(host), Some(EffectCategory::Beneficial));
        let slot = if beneficial {
            beneficial_idx += 1;
            beneficial_idx
        } else {
            other_idx += 1;
            other_idx
        };
        let (x, y) = effect_slot_pos(w, beneficial, slot);
        let bg_name = if e.ambient {
            "hud/effect_background_ambient"
        } else {
            "hud/effect_background"
        };
        if bg_alpha > 0.001 {
            ops.push(sprite_draw(bg_name, x, y, 24, 24, None, bg_alpha));
        }

        let mut icon_alpha = 1.0f32;
        if !e.ambient && e.duration != -1 && e.duration <= 200 {
            let remaining = e.duration.max(0);
            let used = 10 - remaining / 20;
            let wave = (remaining as f32 * std::f32::consts::PI / 5.0).cos();
            icon_alpha = (remaining as f32 / 10.0 / 5.0 * 0.5).clamp(0.0, 0.5)
                + wave * (used as f32 / 10.0 * 0.25).clamp(0.0, 0.25);
            icon_alpha = icon_alpha.clamp(0.0, 1.0);
        }

        let id_str = e.id.id(host);
        let sprite = effect_sprite_name(&id_str);
        ops.push(GuiDraw::Sprite {
            sprite: Cow::Owned(sprite),
            x: x + 3,
            y: y + 3,
            w: 18,
            h: 18,
            region: None,
            color: tint_argb(WHITE, icon_alpha),
            blend: Blend::Textured,
        });
    }

    if !ops.is_empty() {
        let _ = draw.gui_paint(&ops);
    }
}

/// Draw the optional compact text stats overlay when the player's inventory screen is open.
pub fn draw_inventory_stats(draw: &mut dyn DrawContext, rect: [f32; 4], lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let [rx, ry, rw, _rh] = rect;
    let pad = 4.0f32;
    let line_h = 10.0f32;
    let max_w = lines
        .iter()
        .map(|l| draw.text_width(l))
        .fold(0.0f32, f32::max);
    let box_w = max_w + pad * 2.0;
    let box_h = lines.len() as f32 * line_h + pad * 2.0 - 2.0;
    let bx = (rx + rw + 6.0).min((draw.size()[0] - box_w - 4.0).max(4.0));
    let by = ry.max(4.0);

    draw.fill([bx, by, box_w, box_h], 0xB010_1014);
    for (idx, line) in lines.iter().enumerate() {
        draw.text(
            line,
            [bx + pad, by + pad + idx as f32 * line_h],
            0xFFFF_FFFF,
            true,
        );
    }
}
