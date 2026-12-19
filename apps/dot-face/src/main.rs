#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
cmf_wp2_app::app_icon!();
#[cfg(not(test))]
cmf_wp2_app::app_features!(cmf_wp2_app::WIDGET | cmf_wp2_app::PAGE);

use cmf_wp2_app::{Api, BUTTON, HEART, MOTION, PAUSE, RESUME, Time};
use cmf_wp2_ui::motion::{cos, sin};

#[cfg(not(test))]
cmf_wp2_app::entry!(main);

const W: i16 = 466;
const H: i16 = 466;
const CX: i16 = W / 2;
const CY: i16 = H / 2;

const BG: u16 = 0x0000;
const WHITE: u16 = 0xFFFF;
const ORANGE: u16 = 0xFA60;
const SOFT_WHITE: u16 = 0xD69A;
const GREY: u16 = 0x6B4D;
const DIM_TICK: u16 = 0x18E3;
const DIV_DOT: u16 = 0x2965;
const BAR_OFF: u16 = 0x2104;
const GHOST: u16 = 0x1082;

const SAVE_MAGIC: [u8; 4] = *b"DFC1";

const WEEKDAYS: [&[u8]; 7] = [
    b"SUN", b"MON", b"TUE", b"WED", b"THU", b"FRI", b"SAT",
];

const MONTHS: [&[u8]; 12] = [
    b"JAN", b"FEB", b"MAR", b"APR", b"MAY", b"JUN",
    b"JUL", b"AUG", b"SEP", b"OCT", b"NOV", b"DEC",
];

// 3x5 dot-matrix glyphs (row-major, bit 2 = left, bit 0 = right)
fn glyph_3x5(ch: u8) -> [u8; 5] {
    match ch {
        b'0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        b'1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        b'2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        b'3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        b'4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        b'5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        b'6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        b'7' => [0b111, 0b001, 0b001, 0b010, 0b010],
        b'8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        b'9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        b'.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        b'-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        b'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        b'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        b'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        b'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        b'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        b'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        b'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
        b'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        b'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        b'J' => [0b001, 0b001, 0b001, 0b101, 0b111],
        b'K' => [0b101, 0b110, 0b100, 0b110, 0b101],
        b'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        b'M' => [0b101, 0b111, 0b101, 0b101, 0b101],
        b'N' => [0b101, 0b111, 0b111, 0b101, 0b101],
        b'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        b'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        b'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        b'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        b'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        b'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        b'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        b'W' => [0b101, 0b101, 0b101, 0b111, 0b101],
        b'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        _ => [0; 5],
    }
}

fn draw_dot(api: &Api, cx: i16, cy: i16, r: i16, color: u16) {
    if r <= 1 {
        api.rect(cx - 1, cy - 1, 2, 2, color);
    } else if r == 2 {
        api.rect(cx - 1, cy - 2, 3, 5, color);
        api.rect(cx - 2, cy - 1, 5, 3, color);
    } else if r == 3 {
        api.rect(cx - 2, cy - 3, 5, 7, color);
        api.rect(cx - 3, cy - 2, 7, 5, color);
    } else if r == 4 {
        api.rect(cx - 2, cy - 4, 5, 9, color);
        api.rect(cx - 4, cy - 2, 9, 5, color);
        api.rect(cx - 3, cy - 3, 7, 7, color);
    } else {
        api.rect(cx - 3, cy - 6, 7, 13, color);
        api.rect(cx - 6, cy - 3, 13, 7, color);
        api.rect(cx - 5, cy - 5, 11, 11, color);
    }
}

fn draw_dot_text(
    api: &Api,
    cx: i16,
    cy: i16,
    text: &[u8],
    pitch: i16,
    r: i16,
    color: u16,
    ghost: Option<u16>,
) {
    if text.is_empty() {
        return;
    }
    let gap: i16 = 1;
    let w_cells = (text.len() as i16) * 3 + ((text.len() - 1) as i16) * gap;
    let x0 = cx - ((w_cells - 1) * pitch) / 2;
    let y0 = cy - 2 * pitch;

    for (gi, &ch) in text.iter().enumerate() {
        let g = glyph_3x5(ch);
        let gx = x0 + (gi as i16) * (3 + gap) * pitch;
        for row in 0..5i16 {
            for col in 0..3i16 {
                let px = gx + col * pitch;
                let py = y0 + row * pitch;
                let on = (g[row as usize] >> (2 - col)) & 1 == 1;
                if on {
                    draw_dot(api, px, py, r, color);
                } else if let Some(gc) = ghost {
                    draw_dot(api, px, py, (r / 2).max(1), gc);
                }
            }
        }
    }
}

// Crisp 5x5 dot-matrix '%' symbol (zero ambiguity with '2')
fn draw_pct_sign(api: &Api, cx: i16, cy: i16, pitch: i16, r: i16, color: u16) {
    const PTS: [(i16, i16); 13] = [
        (-2, -2), (-1, -2), (-2, -1), (-1, -1),
        (2, -2), (1, -1), (0, 0), (-1, 1), (-2, 2),
        (1, 1), (2, 1), (1, 2), (2, 2),
    ];
    for &(dx, dy) in &PTS {
        draw_dot(api, cx + dx * pitch, cy + dy * pitch, r, color);
    }
}

fn draw_bezel(api: &Api, second: u8) {
    for i in 0..60i32 {
        let a = 49_152u16.wrapping_add(((i * 65_536) / 60) as u16);
        let px = (CX as i32 + ((cos(a) * 214) >> 14)) as i16;
        let py = (CY as i32 + ((sin(a) * 214) >> 14)) as i16;
        let (r, col) = if i == second as i32 {
            (3, ORANGE)
        } else if i == 0 {
            (3, ORANGE)
        } else if i % 15 == 0 {
            (3, GREY)
        } else if i % 5 == 0 {
            (2, DIV_DOT)
        } else {
            (1, DIM_TICK)
        };
        draw_dot(api, px, py, r, col);
    }
}

fn draw_dividers(api: &Api) {
    let mut x: i16 = 113;
    while x < 360 {
        draw_dot(api, x, 136, 1, DIV_DOT);
        draw_dot(api, x, 296, 1, DIV_DOT);
        x += 12;
    }
}

fn fmt_2(v: u8, out: &mut [u8; 2]) {
    out[0] = b'0' + (v / 10) % 10;
    out[1] = b'0' + v % 10;
}

fn fmt_u32(mut v: u32, buf: &mut [u8; 6]) -> &[u8] {
    if v == 0 {
        buf[0] = b'0';
        return &buf[..1];
    }
    let mut tmp = [0u8; 6];
    let mut len = 0usize;
    while v > 0 && len < 6 {
        tmp[len] = b'0' + (v % 10) as u8;
        v /= 10;
        len += 1;
    }
    for i in 0..len {
        buf[i] = tmp[len - 1 - i];
    }
    &buf[..len]
}

// Distance in tenths of km assuming 0.75m average stride (steps * 75 / 10000)
fn fmt_dist_km(steps: u32, buf: &mut [u8; 6]) -> &[u8] {
    let tenths = (steps * 75) / 10_000;
    let whole = tenths / 10;
    let frac = tenths % 10;
    let mut wb = [0u8; 6];
    let ws = fmt_u32(whole, &mut wb);
    let mut pos = 0usize;
    let n = ws.len().min(4);
    buf[..n].copy_from_slice(&ws[..n]);
    pos += n;
    buf[pos] = b'.';
    pos += 1;
    buf[pos] = b'0' + frac as u8;
    pos += 1;
    &buf[..pos]
}

fn encode_steps(day_key: u32, steps: u32) -> [u8; 12] {
    let mut out = [0u8; 12];
    out[0..4].copy_from_slice(&SAVE_MAGIC);
    out[4..8].copy_from_slice(&day_key.to_le_bytes());
    out[8..12].copy_from_slice(&steps.to_le_bytes());
    out
}

fn decode_steps(raw: &[u8]) -> Option<(u32, u32)> {
    if raw.len() < 12 || raw[0..4] != SAVE_MAGIC {
        return None;
    }
    let dk = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
    let st = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]);
    Some((dk, st))
}

fn day_key(t: &Time) -> u32 {
    (t.year as u32) * 10_000 + (t.month as u32) * 100 + (t.day as u32)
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
    let _ = api.heart_rate(true);
    let _ = api.accelerometer(true);

    let mut hr_bpm: u8 = 0;
    let mut saved_day: u32 = 0;
    let mut steps: u32 = 0;
    let mut last_step_ms: u32 = 0;
    let mut last_save_steps: u32 = 0;
    let mut above_thresh = false;

    {
        let mut raw = [0u8; 16];
        let n = api.load(&mut raw);
        if n >= 12 {
            if let Some((dk, st)) = decode_steps(&raw[..n as usize]) {
                saved_day = dk;
                steps = st;
                last_save_steps = st;
            }
        }
    }

    let mut last_sec: u8 = 255;
    let mut last_hr: u8 = 255;
    let mut last_bat: u8 = 255;
    let mut last_steps_drawn: u32 = u32::MAX;
    let mut start_ms = api.now();

    loop {
        if let Some(ev) = api.event(150) {
            let now = api.now();
            match ev.kind {
                BUTTON => {
                    let _ = api.heart_rate(false);
                    let _ = api.accelerometer(false);
                    return 0;
                }
                PAUSE => {
                    let _ = api.heart_rate(false);
                    let _ = api.accelerometer(false);
                    if !paused(api) {
                        return 0;
                    }
                    let _ = api.heart_rate(true);
                    let _ = api.accelerometer(true);
                    last_sec = 255;
                }
                HEART => {
                    if ev.x != 0 && ev.delta > 0 && ev.delta <= 250 {
                        hr_bpm = ev.delta as u8;
                    }
                }
                MOTION => {
                    // MOTION event carries raw accelerometer axes (ev.x, ev.y, ev.delta)
                    let mag = (ev.x as i32).abs() + (ev.y as i32).abs() + (ev.delta as i32).abs();
                    if mag > 1350 && !above_thresh && now.wrapping_sub(last_step_ms) >= 320 {
                        above_thresh = true;
                        last_step_ms = now;
                        steps = steps.saturating_add(1);
                    } else if mag < 1100 {
                        above_thresh = false;
                    }
                }
                _ => {}
            }
        }

        let now = api.now();
        let t = api.time().unwrap_or_else(|| {
            let secs = now.wrapping_sub(start_ms) / 1000;
            Time {
                year: 2026,
                month: 12,
                day: 20,
                hour: ((secs / 3600) % 24) as u8,
                minute: ((secs / 60) % 60) as u8,
                second: (secs % 60) as u8,
                weekday: 6,
                millis: 0,
                utc_offset_min: 0,
            }
        });
        let dk = day_key(&t);
        if saved_day != 0 && dk != saved_day && t.year >= 2024 {
            saved_day = dk;
            steps = 0;
            last_save_steps = 0;
        } else if saved_day == 0 && t.year >= 2024 {
            saved_day = dk;
        }
        if steps >= last_save_steps + 25 && saved_day != 0 {
            let data = encode_steps(saved_day, steps);
            let _ = api.save(&data);
            last_save_steps = steps;
        }

        let bat = api.battery().map_or(0, |b| b.percent.min(100));

        if t.second != last_sec || hr_bpm != last_hr || bat != last_bat || steps != last_steps_drawn {
            last_sec = t.second;
            last_hr = hr_bpm;
            last_bat = bat;
            last_steps_drawn = steps;

            api.rect(0, 0, W as u16, H as u16, BG);
            draw_bezel(api, t.second);
            draw_dividers(api);

            // Top: Battery % + crisp 5x5 '%' + 10-dot bar
            let mut bb = [0u8; 6];
            let bstr = fmt_u32(bat as u32, &mut bb);
            let b_cx = if bstr.len() == 3 { 212 } else { 220 };
            draw_dot_text(api, b_cx, 76, bstr, 7, 2, ORANGE, Some(GHOST));
            draw_pct_sign(api, 268, 76, 5, 2, ORANGE);

            let lit = ((bat as usize) * 10 + 99) / 100;
            for i in 0..10 {
                let col = if i < lit { ORANGE } else { BAR_OFF };
                draw_dot(api, 179 + (i as i16) * 12, 108, 2, col);
            }

            // Center: Big white HH:MM + orange colon + orange SS seconds
            let mut hh = [0u8; 2];
            let mut mm = [0u8; 2];
            let mut ss = [0u8; 2];
            fmt_2(t.hour, &mut hh);
            fmt_2(t.minute, &mut mm);
            fmt_2(t.second, &mut ss);

            draw_dot_text(api, 114, 214, &hh, 16, 6, WHITE, Some(GHOST));
            draw_dot(api, 198, 196, 6, ORANGE);
            draw_dot(api, 198, 232, 6, ORANGE);
            draw_dot_text(api, 282, 214, &mm, 16, 6, WHITE, Some(GHOST));
            draw_dot_text(api, 378, 229, &ss, 9, 3, ORANGE, Some(GHOST));

            // Day + Date row
            let wd = WEEKDAYS[(t.weekday as usize) % 7];
            let mo = MONTHS[(t.month.saturating_sub(1) as usize) % 12];
            let mut date_buf = [0u8; 6];
            fmt_2(t.day, &mut [date_buf[0], date_buf[1]]);
            date_buf[0] = b'0' + (t.day / 10) % 10;
            date_buf[1] = b'0' + t.day % 10;
            date_buf[2] = b' ';
            date_buf[3] = mo[0];
            date_buf[4] = mo[1];
            date_buf[5] = mo[2];
            draw_dot_text(api, 158, 326, wd, 5, 2, ORANGE, None);
            draw_dot(api, 212, 326, 2, DIV_DOT);
            draw_dot_text(api, 292, 326, &date_buf, 5, 2, SOFT_WHITE, None);

            // Bottom stats: Heart rate, Steps, Distance
            let mut hb = [0u8; 6];
            let hstr: &[u8] = if hr_bpm > 0 { fmt_u32(hr_bpm as u32, &mut hb) } else { b"--" };
            draw_dot_text(api, 146, 366, hstr, 5, 2, ORANGE, None);
            draw_dot_text(api, 146, 389, b"BPM", 3, 1, GREY, None);

            draw_dot(api, 192, 374, 2, DIV_DOT);

            let mut sb = [0u8; 6];
            let sstr = fmt_u32(steps, &mut sb);
            draw_dot_text(api, 242, 366, sstr, 5, 2, WHITE, None);
            draw_dot_text(api, 242, 389, b"STEPS", 3, 1, GREY, None);

            draw_dot(api, 294, 374, 2, DIV_DOT);

            let mut db = [0u8; 6];
            let dstr = fmt_dist_km(steps, &mut db);
            draw_dot_text(api, 336, 366, dstr, 5, 2, SOFT_WHITE, None);
            draw_dot_text(api, 336, 389, b"KM", 3, 1, GREY, None);

            api.show();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers_and_distance() {
        let mut b = [0u8; 6];
        assert_eq!(fmt_u32(0, &mut b), b"0");
        assert_eq!(fmt_u32(6420, &mut b), b"6420");
        assert_eq!(fmt_dist_km(6400, &mut b), b"4.8");
        assert_eq!(fmt_dist_km(0, &mut b), b"0.0");
    }

    #[test]
    fn steps_round_trip() {
        let raw = encode_steps(20261220, 4321);
        assert_eq!(decode_steps(&raw), Some((20261220, 4321)));
        assert_eq!(decode_steps(b"short"), None);
    }
}
