#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
cmf_wp2_app::app_icon!();
#[cfg(not(test))]
cmf_wp2_app::app_features!(cmf_wp2_app::WIDGET);

use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME, TOUCH_DOWN};
use cmf_wp2_ui::haptic::{ALERT, DOUBLE, Motor, TICK};
use cmf_wp2_ui::text::int;

#[cfg(not(test))]
cmf_wp2_app::entry!(main);

const W: i16 = 466;
const H: i16 = 466;
const CX: i16 = W / 2;
const CY: i16 = H / 2;

const BG: u16 = 0x0000;
const CARD_BG: u16 = 0x0841;
const ORANGE: u16 = 0xFA60;
const WHITE: u16 = 0xFFFF;
const GREY: u16 = 0x6B4D;
const DIM: u16 = 0x2945;
const RED: u16 = 0xF108;

const SAVE_MAGIC: [u8; 4] = *b"DF1\0";

const STATE_TITLE: u8 = 0;
const STATE_PLAYING: u8 = 1;
const STATE_GAME_OVER: u8 = 2;

const FRAME_MS: u32 = 33; // ~30 fps

const CEIL_Y: i32 = 84;
const FLOOR_Y: i32 = 382;

const BIRD_X: i32 = 148;
const BIRD_R: i32 = 12;

// Fixed-point Q8 physics (256 = 1 px)
const GRAVITY_Q8_PER_S: i32 = 760 * 256;
const FLAP_VY_Q8: i32 = -280 * 256;
const MAX_VY_Q8: i32 = 420 * 256;

const PIPE_W: i32 = 48;
const PIPE_GAP: i32 = 132;
const PIPE_SPACING: i32 = 220;
const PIPE_SPEED_PX_S: i32 = 132;
const NUM_PIPES: usize = 3;

const GAP_Y_MIN: i32 = CEIL_Y + 46;
const GAP_Y_MAX: i32 = FLOOR_Y - PIPE_GAP - 46;

#[derive(Clone, Copy)]
struct Pipe {
    x: i32,     // left edge in px
    gap_y: i32, // top of gap in px
    scored: bool,
}

impl Pipe {
    const fn new(x: i32, gap_y: i32) -> Self {
        Self {
            x,
            gap_y,
            scored: false,
        }
    }
}

struct Rng {
    state: u32,
}

impl Rng {
    fn new(seed: u32) -> Self {
        Self {
            state: if seed == 0 { 0xD07F_1A99 } else { seed },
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

    fn next_gap_y(&mut self) -> i32 {
        let span = (GAP_Y_MAX - GAP_Y_MIN + 1) as u32;
        GAP_Y_MIN + (self.next_u32() % span) as i32
    }
}

fn collides_pipe(bird_x: i32, bird_y: i32, bird_r: i32, p: &Pipe) -> bool {
    // Slightly forgiving hitbox (bird_r - 2) for better feel on a watch
    let r = (bird_r - 2).max(4);
    let hits_x = bird_x + r > p.x && bird_x - r < p.x + PIPE_W;
    if !hits_x {
        return false;
    }
    bird_y - r < p.gap_y || bird_y + r > p.gap_y + PIPE_GAP
}

fn encode_scores(best: u32, last: u32) -> [u8; 12] {
    let mut out = [0u8; 12];
    out[0..4].copy_from_slice(&SAVE_MAGIC);
    out[4..8].copy_from_slice(&best.to_le_bytes());
    out[8..12].copy_from_slice(&last.to_le_bytes());
    out
}

fn decode_scores(raw: &[u8]) -> Option<(u32, u32)> {
    if raw.len() < 12 || raw[0..4] != SAVE_MAGIC {
        return None;
    }
    let best = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
    let last = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]);
    Some((best, last))
}

fn format_widget_value<'a>(best: u32, last: u32, buf: &'a mut [u8; 39]) -> &'a str {
    let mut pos = 0usize;
    let mut db = [0u8; 11];
    for s in [
        b"Best: " as &[u8],
        int(best as i32, &mut db).as_bytes(),
    ] {
        let n = s.len().min(buf.len() - pos);
        buf[pos..pos + n].copy_from_slice(&s[..n]);
        pos += n;
    }
    if pos < buf.len() {
        buf[pos] = b'\n';
        pos += 1;
    }
    for s in [
        b"Last: " as &[u8],
        int(last as i32, &mut db).as_bytes(),
    ] {
        let n = s.len().min(buf.len() - pos);
        buf[pos..pos + n].copy_from_slice(&s[..n]);
        pos += n;
    }
    core::str::from_utf8(&buf[..pos]).unwrap_or("Best: 0\nLast: 0")
}

fn draw_centered(api: &Api, cx: i16, y: i16, text: &str, color: u16) {
    let w = (text.len() as i16) * 16;
    api.text(cx - w / 2, y, text, color);
}

fn draw_dot_s(api: &Api, cx: i16, cy: i16, color: u16) {
    api.rect(cx - 1, cy - 1, 3, 3, color);
}

fn draw_dot_m(api: &Api, cx: i16, cy: i16, color: u16) {
    api.rect(cx - 2, cy - 1, 5, 3, color);
    api.rect(cx - 1, cy - 2, 3, 5, color);
}

fn draw_dot_l(api: &Api, cx: i16, cy: i16, color: u16) {
    api.rect(cx - 3, cy - 2, 7, 5, color);
    api.rect(cx - 2, cy - 3, 5, 7, color);
}

fn draw_box(api: &Api, x: i16, y: i16, w: i16, h: i16, accent: u16) {
    let wu = w as u16;
    let hu = h as u16;
    api.rect(x + 3, y + 3, wu - 6, hu - 6, CARD_BG);
    api.rect(x + 5, y, wu - 10, 2, accent);
    api.rect(x + 5, y + h - 2, wu - 10, 2, accent);
    api.rect(x, y + 5, 2, hu - 10, accent);
    api.rect(x + w - 2, y + 5, 2, hu - 10, accent);
    draw_dot_m(api, x + 2, y + 2, accent);
    draw_dot_m(api, x + w - 3, y + 2, accent);
    draw_dot_m(api, x + 2, y + h - 3, accent);
    draw_dot_m(api, x + w - 3, y + h - 3, accent);
}

fn draw_rails(api: &Api, scroll_px: i32) {
    let phase = (scroll_px.rem_euclid(16)) as i16;
    let mut x = 66 - phase;
    while x < W - 66 {
        if x >= 66 {
            draw_dot_s(api, x, CEIL_Y as i16, DIM);
            draw_dot_s(api, x, FLOOR_Y as i16, DIM);
        }
        x += 16;
    }
}

fn draw_pipe(api: &Api, p: &Pipe) {
    let x0 = p.x as i16;
    let x1 = (p.x + PIPE_W - 1) as i16;
    let xmid = (p.x + PIPE_W / 2) as i16;
    if x1 < 44 || x0 > W - 44 {
        return;
    }

    // Top pipe dots (CEIL_Y .. gap_y)
    let mut y = p.gap_y - 4;
    // Orange dot cap
    let mut cx = x0;
    while cx <= x1 {
        draw_dot_m(api, cx, y as i16, ORANGE);
        cx += 12;
    }
    y -= 14;
    while y >= CEIL_Y + 6 {
        draw_dot_m(api, x0, y as i16, WHITE);
        draw_dot_m(api, x1, y as i16, WHITE);
        draw_dot_s(api, xmid, y as i16, DIM);
        y -= 14;
    }

    // Bottom pipe dots (gap_y + PIPE_GAP .. FLOOR_Y)
    let mut y = p.gap_y + PIPE_GAP + 4;
    let mut cx = x0;
    while cx <= x1 {
        draw_dot_m(api, cx, y as i16, ORANGE);
        cx += 12;
    }
    y += 14;
    while y <= FLOOR_Y - 6 {
        draw_dot_m(api, x0, y as i16, WHITE);
        draw_dot_m(api, x1, y as i16, WHITE);
        draw_dot_s(api, xmid, y as i16, DIM);
        y += 14;
    }
}

fn draw_bird(api: &Api, bx: i16, by: i16, wing_up: bool, dead: bool) {
    let body_col = if dead { RED } else { ORANGE };
    // Crisp dot-matrix bird body
    draw_dot_l(api, bx - 6, by, body_col);
    draw_dot_l(api, bx, by, body_col);
    draw_dot_l(api, bx + 6, by, body_col);
    draw_dot_m(api, bx, by - 7, body_col);
    draw_dot_m(api, bx, by + 7, body_col);

    // Flapping white wing dot cluster
    let wy = if wing_up { by - 5 } else { by + 5 };
    draw_dot_m(api, bx - 10, wy, WHITE);
    draw_dot_s(api, bx - 15, wy, WHITE);

    // Eye & beak
    draw_dot_s(api, bx + 5, by - 4, BG);
    draw_dot_m(api, bx + 13, by + 1, WHITE);
}

fn update_widget(api: &Api, best: u32, last: u32) {
    let mut wb = [0u8; 39];
    let val = format_widget_value(best, last, &mut wb);
    let _ = api.widget("Dottybird", val);
}

fn save_scores(api: &Api, best: u32, last: u32) {
    let data = encode_scores(best, last);
    let _ = api.save(&data);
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

fn main(api: &'static Api) -> i32 {
    let mut motor = Motor::new(api);
    let mut rng = Rng::new(api.now() ^ 0xF1A9_91B1);

    let mut best_score: u32 = 0;
    let mut last_score: u32 = 0;
    {
        let mut raw = [0u8; 16];
        let n = api.load(&mut raw);
        if n >= 12 {
            if let Some((b, l)) = decode_scores(&raw[..n as usize]) {
                best_score = b;
                last_score = l;
            }
        }
    }
    update_widget(api, best_score, last_score);

    let mut state: u8 = STATE_TITLE;
    let mut bird_y_q8: i32 = (CY as i32) * 256;
    let mut bird_vy_q8: i32 = 0;
    let mut wing_timer: u32 = 0;
    let mut scroll_px: i32 = 0;
    let mut score: u32 = 0;
    let mut new_best = false;
    let mut crash_at: u32 = 0;

    let mut pipes = [
        Pipe::new(480, 160),
        Pipe::new(480 + PIPE_SPACING, 200),
        Pipe::new(480 + PIPE_SPACING * 2, 150),
    ];

    let mut last_tick = api.now();
    let mut title_phase: u32 = 0;

    loop {
        motor.update();
        let wait = motor.wait().map_or(FRAME_MS, |m| m.min(FRAME_MS));

        if let Some(ev) = api.event(wait) {
            let now = api.now();
            match ev.kind {
                BUTTON => return 0,
                PAUSE => {
                    motor.off();
                    if !paused(api) {
                        return 0;
                    }
                    last_tick = api.now();
                }
                TOUCH_DOWN | CROWN => {
                    if ev.kind == CROWN && ev.delta == 0 {
                        // ignore zero-delta crown
                    } else {
                        match state {
                            STATE_TITLE => {
                                state = STATE_PLAYING;
                                bird_y_q8 = (CY as i32) * 256;
                                bird_vy_q8 = FLAP_VY_Q8;
                                wing_timer = 140;
                                score = 0;
                                new_best = false;
                                scroll_px = 0;
                                pipes[0] = Pipe::new(470, rng.next_gap_y());
                                pipes[1] = Pipe::new(470 + PIPE_SPACING, rng.next_gap_y());
                                pipes[2] = Pipe::new(470 + PIPE_SPACING * 2, rng.next_gap_y());
                                last_tick = now;
                                motor.play(TICK);
                            }
                            STATE_PLAYING => {
                                bird_vy_q8 = FLAP_VY_Q8;
                                wing_timer = 140;
                                motor.play(TICK);
                            }
                            _ => {
                                // Short cooldown after crash so frantic taps don't skip game-over
                                if now.wrapping_sub(crash_at) >= 400 {
                                    state = STATE_PLAYING;
                                    bird_y_q8 = (CY as i32) * 256;
                                    bird_vy_q8 = FLAP_VY_Q8;
                                    wing_timer = 140;
                                    score = 0;
                                    new_best = false;
                                    scroll_px = 0;
                                    pipes[0] = Pipe::new(470, rng.next_gap_y());
                                    pipes[1] = Pipe::new(470 + PIPE_SPACING, rng.next_gap_y());
                                    pipes[2] = Pipe::new(470 + PIPE_SPACING * 2, rng.next_gap_y());
                                    last_tick = now;
                                    motor.play(TICK);
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        let now = api.now();
        let dt_ms = now.wrapping_sub(last_tick).min(60);
        if dt_ms >= FRAME_MS / 2 {
            last_tick = now;

            if state == STATE_TITLE {
                title_phase = title_phase.wrapping_add(dt_ms);
                scroll_px = scroll_px.wrapping_add((dt_ms as i32 * 60) / 1000);
            } else if state == STATE_PLAYING {
                // Physics step
                bird_vy_q8 = (bird_vy_q8 + (GRAVITY_Q8_PER_S * dt_ms as i32) / 1000)
                    .min(MAX_VY_Q8);
                bird_y_q8 += (bird_vy_q8 * dt_ms as i32) / 1000;
                wing_timer = wing_timer.saturating_sub(dt_ms);

                let dx = ((PIPE_SPEED_PX_S * dt_ms as i32) / 1000).max(1);
                scroll_px = scroll_px.wrapping_add(dx);

                let bird_y = bird_y_q8 / 256;
                let mut crashed = bird_y - BIRD_R < CEIL_Y || bird_y + BIRD_R > FLOOR_Y;

                let mut max_x = 0i32;
                for p in pipes.iter() {
                    if p.x > max_x {
                        max_x = p.x;
                    }
                }

                for p in pipes.iter_mut() {
                    p.x -= dx;
                    if !p.scored && p.x + PIPE_W < BIRD_X {
                        p.scored = true;
                        score = score.saturating_add(1);
                        motor.play(TICK);
                    }
                    if collides_pipe(BIRD_X, bird_y, BIRD_R, p) {
                        crashed = true;
                    }
                    if p.x + PIPE_W < -20 {
                        p.x = max_x + PIPE_SPACING;
                        max_x = p.x;
                        p.gap_y = rng.next_gap_y();
                        p.scored = false;
                    }
                }

                if crashed {
                    state = STATE_GAME_OVER;
                    crash_at = now;
                    last_score = score;
                    new_best = score > best_score;
                    if new_best {
                        best_score = score;
                    }
                    save_scores(api, best_score, last_score);
                    update_widget(api, best_score, last_score);
                    motor.play(if new_best { DOUBLE } else { ALERT });
                }
            }

            // Render frame on pure black AMOLED
            api.rect(0, 0, W as u16, H as u16, BG);
            draw_dot_m(api, CX, 20, ORANGE);
            draw_dot_m(api, CX, H - 20, DIM);

            draw_rails(api, scroll_px);

            match state {
                STATE_TITLE => {
                    draw_centered(api, CX, 46, "DOTTYBIRD", WHITE);
                    let bob = (((title_phase / 180) % 4) as i16) - 2;
                    let bob_y = if bob.abs() == 2 { 0 } else { bob * 6 };
                    let wing_up = (title_phase / 200) % 2 == 0;
                    draw_bird(api, CX, CY - 10 + bob_y, wing_up, false);

                    let mut db = [0u8; 11];
                    let bstr = int(best_score as i32, &mut db);
                    let mut buf = [0u8; 20];
                    let prefix = b"BEST: ";
                    buf[..prefix.len()].copy_from_slice(prefix);
                    let bn = bstr.len().min(buf.len() - prefix.len());
                    buf[prefix.len()..prefix.len() + bn].copy_from_slice(&bstr.as_bytes()[..bn]);
                    let lbl = core::str::from_utf8(&buf[..prefix.len() + bn]).unwrap_or("BEST: 0");
                    draw_centered(api, CX, 316, lbl, ORANGE);
                    draw_centered(api, CX, 348, "TAP TO PLAY", GREY);
                }
                STATE_PLAYING => {
                    for p in pipes.iter() {
                        draw_pipe(api, p);
                    }
                    let bird_y = (bird_y_q8 / 256).clamp(CEIL_Y, FLOOR_Y) as i16;
                    draw_bird(api, BIRD_X as i16, bird_y, wing_timer > 0, false);

                    let mut db = [0u8; 11];
                    let sstr = int(score as i32, &mut db);
                    draw_centered(api, CX, 44, sstr, WHITE);
                }
                _ => {
                    for p in pipes.iter() {
                        draw_pipe(api, p);
                    }
                    let bird_y = (bird_y_q8 / 256).clamp(CEIL_Y + BIRD_R, FLOOR_Y - BIRD_R) as i16;
                    draw_bird(api, BIRD_X as i16, bird_y, false, true);

                    draw_box(api, CX - 134, 134, 268, 198, ORANGE);
                    draw_centered(api, CX, 154, "GAME OVER", RED);

                    let mut db = [0u8; 11];
                    let mut buf = [0u8; 20];
                    let sstr = int(score as i32, &mut db);
                    buf[..7].copy_from_slice(b"SCORE: ");
                    let sn = sstr.len().min(10);
                    buf[7..7 + sn].copy_from_slice(&sstr.as_bytes()[..sn]);
                    let sc_lbl = core::str::from_utf8(&buf[..7 + sn]).unwrap_or("SCORE: 0");
                    draw_centered(api, CX, 192, sc_lbl, WHITE);

                    let bstr = int(best_score as i32, &mut db);
                    buf[..6].copy_from_slice(b"BEST: ");
                    let bn = bstr.len().min(10);
                    buf[6..6 + bn].copy_from_slice(&bstr.as_bytes()[..bn]);
                    let b_lbl = core::str::from_utf8(&buf[..6 + bn]).unwrap_or("BEST: 0");
                    draw_centered(api, CX, 224, b_lbl, ORANGE);

                    if new_best {
                        draw_centered(api, CX, 258, "NEW BEST!", ORANGE);
                    } else {
                        draw_centered(api, CX, 258, "NICE TRY", GREY);
                    }
                    draw_centered(api, CX, 290, "TAP TO RETRY", GREY);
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
    fn collision_respects_pipe_gap() {
        let p = Pipe::new(140, 160);
        // Inside gap horizontally and vertically
        assert!(!collides_pipe(150, 160 + PIPE_GAP / 2, BIRD_R, &p));
        // Hits top pipe
        assert!(collides_pipe(150, 155, BIRD_R, &p));
        // Hits bottom pipe
        assert!(collides_pipe(150, 160 + PIPE_GAP + 5, BIRD_R, &p));
        // Clearly past pipe
        assert!(!collides_pipe(140 + PIPE_W + 20, 100, BIRD_R, &p));
    }

    #[test]
    fn scores_round_trip_and_widget_formats() {
        let raw = encode_scores(17, 5);
        assert_eq!(decode_scores(&raw), Some((17, 5)));
        assert_eq!(decode_scores(b"bad"), None);

        let mut wb = [0u8; 39];
        assert_eq!(format_widget_value(17, 5, &mut wb), "Best: 17\nLast: 5");
    }

    #[test]
    fn rng_gap_stays_within_bounds() {
        let mut rng = Rng::new(12345);
        for _ in 0..200 {
            let g = rng.next_gap_y();
            assert!((GAP_Y_MIN..=GAP_Y_MAX).contains(&g));
        }
    }
}
