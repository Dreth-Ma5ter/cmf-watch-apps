#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
cmf_wp2_app::app_icon!();
#[cfg(not(test))]
cmf_wp2_app::app_features!(cmf_wp2_app::WIDGET);

use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME, TOUCH_DOWN};
use cmf_wp2_ui::haptic::{Motor, TICK};
use cmf_wp2_ui::Rgb;

#[cfg(not(test))]
cmf_wp2_app::entry!(main);

const W: i16 = 466;
const H: i16 = 466;
const CX: i16 = W / 2;
const CY: i16 = H / 2;

const BG: u16 = 0x0000;
const CARD_BG: u16 = 0x0841;
const WHITE: u16 = 0xFFFF;
const ORANGE: u16 = 0xFA60;
const GREY: u16 = 0x6B4D;
const DIM: u16 = 0x2945;

const MODE_MENU: u8 = 0;
const MODE_FULL_RGB: u8 = 1;
const MODE_CUBES: u8 = 2;

const CROWN_DIVIDER: i32 = 5;
const HUE_STEP_DEG: i32 = 12;

const MENU_CARD_W: i16 = 300;
const MENU_CARD_H: i16 = 96;
const MENU_RGB_Y: i16 = 148;
const MENU_CUBES_Y: i16 = 268;

fn consume_crown(accum: &mut i32, delta: i16) -> i32 {
    if delta == 0 {
        return 0;
    }
    *accum += if delta > 0 { 1 } else { -1 };
    if *accum >= CROWN_DIVIDER {
        *accum -= CROWN_DIVIDER;
        1
    } else if *accum <= -CROWN_DIVIDER {
        *accum += CROWN_DIVIDER;
        -1
    } else {
        0
    }
}

fn step_hue(hue: u16, steps: i32) -> u16 {
    (hue as i32 + steps * HUE_STEP_DEG).rem_euclid(360) as u16
}

fn hue_to_rgb(hue_deg: u16) -> (u8, u8, u8) {
    let h = (hue_deg % 360) as u32;
    let sector = h / 60;
    let rem = h % 60;
    let rising = ((rem * 255) / 60) as u8;
    let falling = 255u8.saturating_sub(rising);
    match sector {
        0 => (255, rising, 0),
        1 => (falling, 255, 0),
        2 => (0, 255, rising),
        3 => (0, falling, 255),
        4 => (rising, 0, 255),
        _ => (255, 0, falling),
    }
}

fn hue_to_565(hue_deg: u16) -> u16 {
    let (r, g, b) = hue_to_rgb(hue_deg);
    Rgb(r, g, b).rgb565()
}

fn hex_digit(n: u8) -> u8 {
    match n & 0x0F {
        0..=9 => b'0' + (n & 0x0F),
        v => b'A' + (v - 10),
    }
}

fn rgb_to_hex(r: u8, g: u8, b: u8, out: &mut [u8; 7]) -> &str {
    out[0] = b'#';
    out[1] = hex_digit(r >> 4);
    out[2] = hex_digit(r);
    out[3] = hex_digit(g >> 4);
    out[4] = hex_digit(g);
    out[5] = hex_digit(b >> 4);
    out[6] = hex_digit(b);
    core::str::from_utf8(out).unwrap_or("#FFFFFF")
}

fn format_widget_value<'a>(mode: u8, rainbow: bool, hex: &str, out: &'a mut [u8; 39]) -> &'a str {
    let name = match mode {
        MODE_FULL_RGB => b"FULL RGB" as &[u8],
        MODE_CUBES if rainbow => b"CUBES / RAINBOW" as &[u8],
        MODE_CUBES => b"CUBES / SINGLE" as &[u8],
        _ => b"GLYPH HUE" as &[u8],
    };
    let mut pos = 0usize;
    let n = name.len().min(out.len());
    out[..n].copy_from_slice(&name[..n]);
    pos += n;
    if pos < out.len() {
        out[pos] = b'\n';
        pos += 1;
    }
    let hb = hex.as_bytes();
    let hn = hb.len().min(out.len() - pos);
    out[pos..pos + hn].copy_from_slice(&hb[..hn]);
    pos += hn;
    core::str::from_utf8(&out[..pos]).unwrap_or("#FFFFFF")
}

fn draw_centered(api: &Api, cx: i16, y: i16, text: &str, color: u16) {
    let w = (text.len() as i16) * 16;
    api.text(cx - w / 2, y, text, color);
}

fn draw_dot(api: &Api, cx: i16, cy: i16, color: u16) {
    api.rect(cx - 2, cy - 1, 5, 3, color);
    api.rect(cx - 1, cy - 2, 3, 5, color);
}

fn draw_card(api: &Api, cx: i16, y: i16, title: &str, sub: &str, accent: u16) {
    let x = cx - MENU_CARD_W / 2;
    let w = MENU_CARD_W as u16;
    let h = MENU_CARD_H as u16;
    api.rect(x + 4, y + 4, w - 8, h - 8, CARD_BG);
    api.rect(x + 6, y, w - 12, 2, accent);
    api.rect(x + 6, y + MENU_CARD_H - 2, w - 12, 2, accent);
    api.rect(x, y + 6, 2, h - 12, accent);
    api.rect(x + MENU_CARD_W - 2, y + 6, 2, h - 12, accent);
    draw_dot(api, x + 2, y + 2, accent);
    draw_dot(api, x + MENU_CARD_W - 3, y + 2, accent);
    draw_dot(api, x + 2, y + MENU_CARD_H - 3, accent);
    draw_dot(api, x + MENU_CARD_W - 3, y + MENU_CARD_H - 3, accent);
    draw_centered(api, cx, y + 26, title, accent);
    draw_centered(api, cx, y + 56, sub, GREY);
}

fn draw_big_cube(api: &Api, x: i16, y: i16, size: i16, color: u16) {
    // Crisp glyph-style rounded cube (flat edges + stepped corners)
    let cut: i16 = 8;
    let s = size as u16;
    api.rect(x + cut, y, (size - cut * 2) as u16, s, color);
    api.rect(x, y + cut, s, (size - cut * 2) as u16, color);
    api.rect(x + 4, y + 4, (size - 8) as u16, (size - 8) as u16, color);
}

fn draw_glyph_cubes(api: &Api, hue: u16, rainbow: bool) {
    // Big 6x6 grid of Glyph cubes filling the entire 466x466 round display
    let cube_size: i16 = 66;
    let gap: i16 = 10;
    let step = cube_size + gap;
    let total = 6 * cube_size + 5 * gap; // 446px
    let start_x = (W - total) / 2;
    let start_y = (H - total) / 2;

    for r in 0..6i16 {
        for c in 0..6i16 {
            let x = start_x + c * step;
            let y = start_y + r * step;
            let offset = if rainbow {
                ((r as u16) * 28 + (c as u16) * 32) % 360
            } else {
                0
            };
            let col = hue_to_565(hue.wrapping_add(offset) % 360);
            draw_big_cube(api, x, y, cube_size, col);
        }
    }
}

fn hit_rect(tx: i16, ty: i16, x: i16, y: i16, w: i16, h: i16) -> bool {
    tx >= x && tx < x + w && ty >= y && ty < y + h
}

fn update_widget(api: &Api, mode: u8, rainbow: bool, hue: u16) {
    let (r, g, b) = hue_to_rgb(hue);
    let mut hb = [0u8; 7];
    let hex = rgb_to_hex(r, g, b, &mut hb);
    let mut wb = [0u8; 39];
    let val = format_widget_value(mode, rainbow, hex, &mut wb);
    let _ = api.widget("Glyph Hue", val);
}

fn paused(api: &Api) -> bool {
    loop {
        match api.event(200).map(|e| e.kind) {
            Some(RESUME) => return true,
            Some(BUTTON) => return false,
            _ => {}
        }
    }
}

fn main(api: &'static Api) -> i32 {
    let mut motor = Motor::new(api);
    let mut mode: u8 = MODE_MENU;
    let mut hue: u16 = 18; // starts on CMF orange
    let mut rainbow = true;
    let mut crown_accum: i32 = 0;
    let mut dirty = true;

    loop {
        motor.update();
        if dirty {
            dirty = false;
            let (r, g, b) = hue_to_rgb(hue);
            let base_col = Rgb(r, g, b).rgb565();
            let mut hb = [0u8; 7];
            let hex = rgb_to_hex(r, g, b, &mut hb);

            match mode {
                MODE_MENU => {
                    api.rect(0, 0, W as u16, H as u16, BG);
                    draw_dot(api, CX, 24, ORANGE);
                    draw_dot(api, CX, H - 24, DIM);
                    draw_centered(api, CX, 56, "GLYPH HUE", WHITE);
                    draw_centered(api, CX, 88, "SELECT MODE", GREY);

                    draw_card(api, CX, MENU_RGB_Y, "FULL RGB", "WHOLE SCREEN", ORANGE);
                    draw_card(api, CX, MENU_CUBES_Y, "GLYPH CUBES", "BIG COLOR GRID", WHITE);

                    draw_centered(api, CX, H - 62, "TAP MODE", DIM);
                }
                MODE_FULL_RGB => {
                    // Entire screen filled with the RGB color
                    api.rect(0, 0, W as u16, H as u16, base_col);
                    let luma = (r as u32 * 299 + g as u32 * 587 + b as u32 * 114) / 1000;
                    let ink = if luma > 140 { BG } else { WHITE };
                    draw_centered(api, CX, 44, "< MENU", ink);
                    draw_centered(api, CX, CY - 8, hex, ink);
                    draw_centered(api, CX, H - 66, "CROWN: RGB", ink);
                }
                _ => {
                    // MODE_CUBES: big rounded Glyph cubes filling the entire screen
                    api.rect(0, 0, W as u16, H as u16, BG);
                    draw_glyph_cubes(api, hue, rainbow);

                    // Clean floating center badge for hex + mode
                    api.rect(CX - 76, CY - 34, 152, 68, BG);
                    draw_centered(api, CX, CY - 22, hex, WHITE);
                    draw_centered(
                        api,
                        CX,
                        CY + 8,
                        if rainbow { "RAINBOW" } else { "SINGLE" },
                        if rainbow { base_col } else { GREY },
                    );
                    // Subtle top menu pill
                    api.rect(CX - 62, 24, 124, 32, BG);
                    draw_centered(api, CX, 32, "< MENU", WHITE);
                }
            }

            api.show();
        }

        let wait = motor.wait().unwrap_or(150);
        if let Some(ev) = api.event(wait) {
            match ev.kind {
                BUTTON => return 0,
                PAUSE => {
                    motor.off();
                    if !paused(api) {
                        return 0;
                    }
                    dirty = true;
                }
                CROWN if ev.delta != 0 => {
                    if mode != MODE_MENU {
                        let steps = consume_crown(&mut crown_accum, ev.delta);
                        if steps != 0 {
                            hue = step_hue(hue, steps);
                            motor.play(TICK);
                            dirty = true;
                        }
                    }
                }
                TOUCH_DOWN => {
                    let tx = ev.x;
                    let ty = ev.y;
                    match mode {
                        MODE_MENU => {
                            let x0 = CX - MENU_CARD_W / 2;
                            if hit_rect(tx, ty, x0, MENU_RGB_Y, MENU_CARD_W, MENU_CARD_H) {
                                mode = MODE_FULL_RGB;
                                crown_accum = 0;
                                update_widget(api, mode, rainbow, hue);
                                motor.play(TICK);
                                dirty = true;
                            } else if hit_rect(tx, ty, x0, MENU_CUBES_Y, MENU_CARD_W, MENU_CARD_H) {
                                mode = MODE_CUBES;
                                crown_accum = 0;
                                update_widget(api, mode, rainbow, hue);
                                motor.play(TICK);
                                dirty = true;
                            }
                        }
                        MODE_FULL_RGB => {
                            if ty < 90 {
                                mode = MODE_MENU;
                                motor.play(TICK);
                                dirty = true;
                            }
                        }
                        _ => {
                            if ty < 90 {
                                mode = MODE_MENU;
                                motor.play(TICK);
                                dirty = true;
                            } else {
                                rainbow = !rainbow;
                                update_widget(api, mode, rainbow, hue);
                                motor.play(TICK);
                                dirty = true;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crown_requires_five_detents_per_step() {
        let mut acc = 0;
        for _ in 0..4 {
            assert_eq!(consume_crown(&mut acc, 1), 0);
        }
        assert_eq!(consume_crown(&mut acc, 1), 1);
        assert_eq!(acc, 0);

        for _ in 0..4 {
            assert_eq!(consume_crown(&mut acc, -1), 0);
        }
        assert_eq!(consume_crown(&mut acc, -1), -1);
    }

    #[test]
    fn hue_wheel_and_hex() {
        assert_eq!(hue_to_rgb(0), (255, 0, 0));
        assert_eq!(hue_to_rgb(120), (0, 255, 0));
        assert_eq!(hue_to_rgb(240), (0, 0, 255));
        let mut hb = [0u8; 7];
        assert_eq!(rgb_to_hex(255, 77, 0, &mut hb), "#FF4D00");
        assert_eq!(step_hue(0, -1), 348);
    }
}
