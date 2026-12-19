#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
cmf_wp2_app::app_icon!();
#[cfg(not(test))]
cmf_wp2_app::app_features!(cmf_wp2_app::WIDGET);

use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME, TOUCH_DOWN};
use cmf_wp2_ui::draw::ring;
use cmf_wp2_ui::haptic::{ALERT, DOUBLE, Motor, TICK};
use cmf_wp2_ui::motion::{cos, sin};
use cmf_wp2_ui::text::{big, big_width, int};
use cmf_wp2_ui::{Rgb, Surface};

#[cfg(not(test))]
cmf_wp2_app::entry!(main);

const SIZE: i32 = 466;
const C: i32 = SIZE / 2;

const BG: Rgb = Rgb(0, 0, 0);
const CARD_BG: Rgb = Rgb(12, 12, 12);
const ORANGE: Rgb = Rgb(255, 77, 0);
const WHITE: Rgb = Rgb(255, 255, 255);
const GREY: Rgb = Rgb(105, 105, 105);
const DIM: Rgb = Rgb(48, 48, 48);
const GREEN: Rgb = Rgb(48, 210, 120);
const RED: Rgb = Rgb(240, 68, 68);

const STATE_TITLE: u8 = 0;
const STATE_PLAYING: u8 = 1;
const STATE_CRACKED: u8 = 2;

const DIAL_R: i32 = 178;
const DIAL_STEPS: i32 = 10;

// 10-step tick angle starting at 12 o'clock (49152) going clockwise
fn dial_angle(digit: u8) -> u16 {
    49_152u16.wrapping_add(((digit as u32 * 65_536) / DIAL_STEPS as u32) as u16)
}

fn dial_pos(digit: u8, radius: i32) -> (i32, i32) {
    let a = dial_angle(digit);
    (C + ((cos(a) * radius) >> 14), C + ((sin(a) * radius) >> 14))
}

fn dial_distance(a: u8, b: u8) -> u8 {
    let diff = (a as i32 - b as i32).abs();
    let wrapped = (DIAL_STEPS - diff).abs();
    diff.min(wrapped) as u8
}

fn step_dial(cur: u8, delta: i16) -> u8 {
    let d = if delta >= 0 { 1 } else { -1 };
    ((cur as i32 + d).rem_euclid(DIAL_STEPS)) as u8
}

struct Rng {
    state: u32,
}

impl Rng {
    fn new(seed: u32) -> Self {
        Self {
            state: if seed == 0 { 0xB7E1_5162 } else { seed },
        }
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = if x == 0 { 0x9E37_79B9 } else { x };
        self.state
    }

    fn new_combo(&mut self) -> [u8; 3] {
        [
            (self.next_u32() % 10) as u8,
            (self.next_u32() % 10) as u8,
            (self.next_u32() % 10) as u8,
        ]
    }
}

fn format_tenths(ms: u32, buf: &mut [u8; 16]) -> &str {
    let tenths = ms / 100;
    let secs = tenths / 10;
    let frac = tenths % 10;
    let mut sb = [0u8; 11];
    let sbytes = int(secs as i32, &mut sb).as_bytes();
    let mut pos = 0usize;
    let n = sbytes.len().min(10);
    buf[..n].copy_from_slice(&sbytes[..n]);
    pos += n;
    buf[pos] = b'.';
    pos += 1;
    buf[pos] = b'0' + frac as u8;
    pos += 1;
    buf[pos] = b's';
    pos += 1;
    core::str::from_utf8(&buf[..pos]).unwrap_or("0.0s")
}

fn format_widget_value(best_ms: Option<u32>, cracked: u32, buf: &mut [u8; 39]) -> &str {
    let mut pos = 0usize;
    let prefix = b"Best: ";
    buf[pos..pos + prefix.len()].copy_from_slice(prefix);
    pos += prefix.len();

    if let Some(ms) = best_ms {
        let mut tb = [0u8; 16];
        let t = format_tenths(ms, &mut tb).as_bytes();
        let n = t.len().min(buf.len() - pos);
        buf[pos..pos + n].copy_from_slice(&t[..n]);
        pos += n;
    } else {
        buf[pos..pos + 2].copy_from_slice(b"--");
        pos += 2;
    }

    let mid = b"\n";
    if pos < buf.len() {
        buf[pos] = mid[0];
        pos += 1;
    }

    let mut cb = [0u8; 11];
    let cstr = int(cracked as i32, &mut cb).as_bytes();
    let cn = cstr.len().min(buf.len() - pos);
    buf[pos..pos + cn].copy_from_slice(&cstr[..cn]);
    pos += cn;

    let suffix = b" cracked";
    let sn = suffix.len().min(buf.len() - pos);
    buf[pos..pos + sn].copy_from_slice(&suffix[..sn]);
    pos += sn;

    core::str::from_utf8(&buf[..pos]).unwrap_or("Best: --")
}

fn centre_big(s: &mut impl Surface, cx: i32, y: i32, text: &str, scale: i32, c: Rgb) {
    big(s, cx - big_width(text, scale) / 2, y, text, scale, c.rgb565());
}

fn draw_dot(s: &mut impl Surface, cx: i32, cy: i32, r: i32, c: Rgb) {
    let c565 = c.rgb565();
    if r <= 2 {
        s.rect(cx - 1, cy - 2, 3, 5, c565);
        s.rect(cx - 2, cy - 1, 5, 3, c565);
    } else if r <= 4 {
        s.rect(cx - 2, cy - 4, 5, 9, c565);
        s.rect(cx - 4, cy - 2, 9, 5, c565);
        s.rect(cx - 3, cy - 3, 7, 7, c565);
    } else {
        s.rect(cx - 3, cy - 6, 7, 13, c565);
        s.rect(cx - 6, cy - 3, 13, 7, c565);
        s.rect(cx - 5, cy - 5, 11, 11, c565);
    }
}

fn draw_dot_box(s: &mut impl Surface, x: i32, y: i32, w: i32, h: i32, accent: Rgb) {
    let a = accent.rgb565();
    s.rect(x + 4, y + 4, w - 8, h - 8, CARD_BG.rgb565());
    s.rect(x + 6, y, w - 12, 2, a);
    s.rect(x + 6, y + h - 2, w - 12, 2, a);
    s.rect(x, y + 6, 2, h - 12, a);
    s.rect(x + w - 2, y + 6, 2, h - 12, a);
    draw_dot(s, x + 2, y + 2, 2, accent);
    draw_dot(s, x + w - 3, y + 2, 2, accent);
    draw_dot(s, x + 2, y + h - 3, 2, accent);
    draw_dot(s, x + w - 3, y + h - 3, 2, accent);
}

fn draw_dial_ring(s: &mut impl Surface, active_digit: u8, dist: u8, locked_count: usize, cracked: bool) {
    let outer_col = if cracked {
        GREEN
    } else if dist == 0 {
        ORANGE
    } else if dist == 1 {
        Rgb(160, 60, 12)
    } else {
        DIM
    };
    ring(s, C, C, 206, 212, outer_col, BG);

    for d in 0..10u8 {
        let (px, py) = dial_pos(d, DIAL_R);
        let is_cur = d == active_digit;
        let (r, col) = if is_cur {
            let c = if cracked {
                GREEN
            } else if dist == 0 {
                ORANGE
            } else {
                WHITE
            };
            (6, c)
        } else {
            (2, if locked_count > 0 { GREY } else { DIM })
        };
        draw_dot(s, px, py, r, col);
    }
}

fn paused(api: &Api) -> bool {
    loop {
        match api.event(u32::MAX).map(|e| e.kind) {
            Some(RESUME) => return true,
            Some(BUTTON) => return false,
            _ => {}
        }
    }
}

fn update_widget(api: &Api, best_ms: Option<u32>, cracked: u32) {
    let mut wb = [0u8; 39];
    let val = format_widget_value(best_ms, cracked, &mut wb);
    let _ = api.widget("Safe Cracker", val);
}

fn main(api: &'static Api) -> i32 {
    let mut s = api;
    let mut motor = Motor::new(api);
    let mut rng = Rng::new(api.now() ^ 0xCAFE_1234);

    let mut state: u8 = STATE_TITLE;
    let mut combo = rng.new_combo();
    let mut tumbler: usize = 0;
    let mut dial: u8 = 0;
    let mut start_ms: u32 = 0;
    let mut final_ms: u32 = 0;
    let mut penalty_ms: u32 = 0;
    let mut wrong_flash_until: u32 = 0;
    let mut best_ms: Option<u32> = None;
    let mut cracked_count: u32 = 0;
    let mut new_best = false;

    update_widget(api, best_ms, cracked_count);

    let mut last_draw = api.now().wrapping_sub(200);

    loop {
        motor.update();
        let now = api.now();
        let wait = if state == STATE_PLAYING {
            50
        } else {
            motor.wait().unwrap_or(200)
        };

        let mut dirty = false;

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
                    if state == STATE_PLAYING {
                        dial = step_dial(dial, ev.delta);
                        let dist = dial_distance(dial, combo[tumbler]);
                        if dist == 0 {
                            motor.play(DOUBLE);
                        } else {
                            motor.play(TICK);
                        }
                        dirty = true;
                    } else if state == STATE_CRACKED {
                        combo = rng.new_combo();
                        tumbler = 0;
                        dial = 0;
                        penalty_ms = 0;
                        start_ms = api.now();
                        new_best = false;
                        state = STATE_PLAYING;
                        motor.play(TICK);
                        dirty = true;
                    }
                }
                TOUCH_DOWN => {
                    let tx = ev.x as i32;
                    let ty = ev.y as i32;
                    match state {
                        STATE_TITLE | STATE_CRACKED => {
                            combo = rng.new_combo();
                            tumbler = 0;
                            dial = 0;
                            penalty_ms = 0;
                            start_ms = api.now();
                            new_best = false;
                            state = STATE_PLAYING;
                            motor.play(TICK);
                            dirty = true;
                        }
                        _ => {
                            // Small < / > buttons at bottom for touch-only dialing
                            if ty >= 318 && ty <= 386 && tx < C - 48 {
                                dial = step_dial(dial, -1);
                                let dist = dial_distance(dial, combo[tumbler]);
                                motor.play(if dist == 0 { DOUBLE } else { TICK });
                                dirty = true;
                            } else if ty >= 318 && ty <= 386 && tx > C + 48 {
                                dial = step_dial(dial, 1);
                                let dist = dial_distance(dial, combo[tumbler]);
                                motor.play(if dist == 0 { DOUBLE } else { TICK });
                                dirty = true;
                            } else {
                                // Lock in current digit!
                                if dial == combo[tumbler] {
                                    tumbler += 1;
                                    if tumbler >= 3 {
                                        final_ms = api.now().wrapping_sub(start_ms).saturating_add(penalty_ms);
                                        cracked_count = cracked_count.saturating_add(1);
                                        new_best = best_ms.is_none_or(|b| final_ms < b);
                                        if new_best {
                                            best_ms = Some(final_ms);
                                        }
                                        state = STATE_CRACKED;
                                        motor.play(ALERT);
                                        update_widget(api, best_ms, cracked_count);
                                    } else {
                                        motor.play(DOUBLE);
                                    }
                                } else {
                                    penalty_ms = penalty_ms.saturating_add(2000);
                                    wrong_flash_until = api.now().wrapping_add(260);
                                    motor.play(ALERT);
                                }
                                dirty = true;
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        let now = api.now();
        let timer_due = state == STATE_PLAYING && now.wrapping_sub(last_draw) >= 100;
        let flash_active = state == STATE_PLAYING && (wrong_flash_until.wrapping_sub(now) as i32) > 0;

        if dirty || timer_due || flash_active {
            last_draw = now;
            s.rect(0, 0, SIZE as u16, SIZE as u16, BG.rgb565());

            match state {
                STATE_TITLE => {
                    draw_dial_ring(&mut s, 0, 2, 0, false);
                    centre_big(&mut s, C, 96, "SAFE", 4, ORANGE);
                    centre_big(&mut s, C, 138, "CRACKER", 3, WHITE);

                    let mut tb = [0u8; 16];
                    let best_lbl = if let Some(ms) = best_ms {
                        format_tenths(ms, &mut tb)
                    } else {
                        "--"
                    };
                    centre_big(&mut s, C, 206, "BEST:", 2, GREY);
                    centre_big(&mut s, C, 232, best_lbl, 3, WHITE);

                    draw_dot_box(&mut s, C - 96, 286, 192, 62, ORANGE);
                    centre_big(&mut s, C, 309, "CRACK!", 2, ORANGE);
                    centre_big(&mut s, C, 368, "USE CROWN", 2, DIM);
                }
                STATE_PLAYING => {
                    let dist = dial_distance(dial, combo[tumbler]);
                    draw_dial_ring(&mut s, dial, dist, tumbler, false);

                    let elapsed = now.wrapping_sub(start_ms).saturating_add(penalty_ms);
                    let mut tb = [0u8; 16];
                    let tstr = format_tenths(elapsed, &mut tb);
                    centre_big(&mut s, C, 78, tstr, 2, GREY);

                    // 3 tumbler indicator slots
                    for i in 0..3 {
                        let sx = C - 92 + i as i32 * 68;
                        let sy = 112;
                        let locked = i < tumbler;
                        let active = i == tumbler;
                        let col = if locked {
                            GREEN
                        } else if active {
                            if flash_active { RED } else { ORANGE }
                        } else {
                            DIM
                        };
                        draw_dot_box(&mut s, sx, sy, 50, 44, col);
                        if locked {
                            let mut db = [0u8; 11];
                            let dtxt = int(combo[i] as i32, &mut db);
                            centre_big(&mut s, sx + 25, sy + 14, dtxt, 2, GREEN);
                        } else if active {
                            centre_big(&mut s, sx + 25, sy + 14, "?", 2, col);
                        } else {
                            centre_big(&mut s, sx + 25, sy + 14, "-", 2, DIM);
                        }
                    }

                    // Center giant digit readout
                    let center_col = if flash_active {
                        RED
                    } else if dist == 0 {
                        ORANGE
                    } else {
                        WHITE
                    };
                    let mut db = [0u8; 11];
                    let dtxt = int(dial as i32, &mut db);
                    centre_big(&mut s, C, 186, dtxt, 8, center_col);

                    if flash_active {
                        centre_big(&mut s, C, 276, "+2.0s!", 2, RED);
                    } else if dist == 0 {
                        centre_big(&mut s, C, 276, "CLICK! TAP", 2, ORANGE);
                    } else if dist == 1 {
                        centre_big(&mut s, C, 276, "CLOSE!", 2, Rgb(200, 100, 30));
                    } else {
                        centre_big(&mut s, C, 276, "TURN CROWN", 2, GREY);
                    }

                    // Touch fallback arrows + lock label
                    draw_dot_box(&mut s, C - 114, 326, 60, 48, GREY);
                    centre_big(&mut s, C - 84, 342, "<", 2, WHITE);
                    draw_dot_box(&mut s, C + 54, 326, 60, 48, GREY);
                    centre_big(&mut s, C + 84, 342, ">", 2, WHITE);
                    centre_big(&mut s, C, 342, "LOCK", 2, center_col);
                }
                _ => {
                    draw_dial_ring(&mut s, dial, 0, 3, true);
                    centre_big(&mut s, C, 96, "UNLOCKED!", 3, GREEN);

                    let mut cb = [b'0', b' ', b'-', b' ', b'0', b' ', b'-', b' ', b'0'];
                    cb[0] = b'0' + combo[0];
                    cb[4] = b'0' + combo[1];
                    cb[8] = b'0' + combo[2];
                    let cstr = core::str::from_utf8(&cb).unwrap_or("0 - 0 - 0");
                    centre_big(&mut s, C, 152, cstr, 3, WHITE);

                    let mut tb = [0u8; 16];
                    let tstr = format_tenths(final_ms, &mut tb);
                    centre_big(&mut s, C, 212, tstr, 4, ORANGE);

                    if new_best {
                        centre_big(&mut s, C, 260, "NEW BEST!", 2, GREEN);
                    }

                    draw_dot_box(&mut s, C - 96, 302, 192, 60, ORANGE);
                    centre_big(&mut s, C, 324, "AGAIN", 2, ORANGE);
                }
            }

            api.show();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dial_distance_wraps_around_ten() {
        assert_eq!(dial_distance(0, 0), 0);
        assert_eq!(dial_distance(0, 9), 1);
        assert_eq!(dial_distance(9, 0), 1);
        assert_eq!(dial_distance(2, 7), 5);
        assert_eq!(dial_distance(1, 8), 3);
    }

    #[test]
    fn step_dial_wraps_cleanly() {
        assert_eq!(step_dial(0, -1), 9);
        assert_eq!(step_dial(9, 1), 0);
        assert_eq!(step_dial(4, 1), 5);
    }

    #[test]
    fn formats_time_and_widget_value() {
        let mut tb = [0u8; 16];
        assert_eq!(format_tenths(12_450, &mut tb), "12.4s");

        let mut wb = [0u8; 39];
        assert_eq!(format_widget_value(None, 0, &mut wb), "Best: --\n0 cracked");
        assert_eq!(format_widget_value(Some(9_300), 5, &mut wb), "Best: 9.3s\n5 cracked");
    }
}
