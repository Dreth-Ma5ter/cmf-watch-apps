#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
cmf_wp2_app::app_icon!();

use cmf_wp2_app::{Api, BUTTON, CROWN, TOUCH_DOWN};

#[cfg(not(test))]
cmf_wp2_app::entry!(main);
#[cfg(not(test))]
cmf_wp2_app::app_features!(cmf_wp2_app::WIDGET | cmf_wp2_app::PAGE);

const BG_COLOR: u16 = 0x0000;
const CARD_BG_COLOR: u16 = 0x0841;
const GRID_DOT_COLOR: u16 = 0x52AA;
const BEZEL_DOT_COLOR: u16 = 0x2945;
const WHITE: u16 = 0xFFFF;
const CMF_ORANGE: u16 = 0xFA60;
const WIN_COLOR: u16 = 0xF800;

const BOARD_SIZE: i16 = 276;
const CELL_SIZE: i16 = BOARD_SIZE / 3;

const CARD_W: i16 = 300;
const CARD_H: i16 = 96;
const BOT_CARD_Y: i16 = 148;
const PVP_CARD_Y: i16 = 268;

const MODE_BOT: u8 = 0;
const MODE_PVP: u8 = 1;

const STATE_MODE_SELECT: u8 = 0;
const STATE_INTRO: u8 = 1;
const STATE_PLAYING: u8 = 2;
const STATE_BOT_THINKING: u8 = 3;
const STATE_GAME_OVER: u8 = 4;

const MATRIX_X: [u8; 25] = [
    1, 0, 0, 0, 1,
    0, 1, 0, 1, 0,
    0, 0, 1, 0, 0,
    0, 1, 0, 1, 0,
    1, 0, 0, 0, 1,
];

const MATRIX_O: [u8; 25] = [
    0, 1, 1, 1, 0,
    1, 0, 0, 0, 1,
    1, 0, 0, 0, 1,
    1, 0, 0, 0, 1,
    0, 1, 1, 1, 0,
];

const WIN_LINES: [usize; 24] = [
    0, 1, 2,
    3, 4, 5,
    6, 7, 8,
    0, 3, 6,
    1, 4, 7,
    2, 5, 8,
    0, 4, 8,
    2, 4, 6,
];

fn draw_centered(api: &Api, cx: i16, y: i16, text: &str, color: u16) {
    let w = (text.len() as i16) * 16;
    api.text(cx - w / 2, y, text, color);
}

fn draw_dot(api: &Api, cx: i16, cy: i16, r: i16, color: u16) {
    if r <= 0 {
        return;
    }
    if r == 1 {
        api.rect(cx, cy, 2, 2, color);
        return;
    }
    if r == 2 {
        api.rect(cx - 1, cy - 2, 3, 5, color);
        api.rect(cx - 2, cy - 1, 5, 3, color);
        return;
    }
    if r == 3 {
        api.rect(cx - 1, cy - 3, 3, 7, color);
        api.rect(cx - 2, cy - 2, 5, 5, color);
        api.rect(cx - 3, cy - 1, 7, 3, color);
        return;
    }
    api.rect(cx - 1, cy - 4, 3, 9, color);
    api.rect(cx - 3, cy - 3, 7, 7, color);
    api.rect(cx - 4, cy - 1, 9, 3, color);
}

fn draw_card(
    api: &Api,
    cx: i16,
    y: i16,
    title: &str,
    subtitle: &str,
    accent: u16,
) {
    let x = cx - CARD_W / 2;
    let w = CARD_W as u16;
    let h = CARD_H as u16;

    api.rect(x + 4, y + 4, w - 8, h - 8, CARD_BG_COLOR);

    // Thin top/bottom/left/right border leaving space for corner dots
    api.rect(x + 6, y, w - 12, 2, accent);
    api.rect(x + 6, y + CARD_H - 2, w - 12, 2, accent);
    api.rect(x, y + 6, 2, h - 12, accent);
    api.rect(x + CARD_W - 2, y + 6, 2, h - 12, accent);

    // Corner dots matching the Nothing / CMF dot-matrix look
    draw_dot(api, x + 2, y + 2, 2, accent);
    draw_dot(api, x + CARD_W - 3, y + 2, 2, accent);
    draw_dot(api, x + 2, y + CARD_H - 3, 2, accent);
    draw_dot(api, x + CARD_W - 3, y + CARD_H - 3, 2, accent);

    draw_centered(api, cx, y + 26, title, accent);
    draw_centered(api, cx, y + 56, subtitle, GRID_DOT_COLOR);
}

fn draw_dot_grid(api: &Api, offset_x: i16, offset_y: i16, cx: i16, cy: i16, intro_step: i16) {
    let dots_count: i16 = 25;
    let step = BOARD_SIZE / (dots_count - 1);

    for line_idx in 1..=2 {
        let fixed_x = offset_x + line_idx * CELL_SIZE;
        let fixed_y = offset_y + line_idx * CELL_SIZE;

        for i in 0..dots_count {
            let var_pos = i * step;

            let vx = fixed_x;
            let vy = offset_y + var_pos;
            let dist_v = (vx - cx).abs() + (vy - cy).abs();
            let r_v = (intro_step - dist_v / 14).clamp(0, 3);
            draw_dot(api, vx, vy, r_v, GRID_DOT_COLOR);

            let hx = offset_x + var_pos;
            let hy = fixed_y;
            let dist_h = (hx - cx).abs() + (hy - cy).abs();
            let r_h = (intro_step - dist_h / 14).clamp(0, 3);
            draw_dot(api, hx, hy, r_h, GRID_DOT_COLOR);
        }
    }
}

fn draw_dot_symbol(
    api: &Api,
    cell_idx: usize,
    player: u8,
    offset_x: i16,
    offset_y: i16,
    anim_r: i16,
    highlight: bool,
) {
    let col = (cell_idx % 3) as i16;
    let row = (cell_idx / 3) as i16;

    let cell_cx = offset_x + col * CELL_SIZE + CELL_SIZE / 2;
    let cell_cy = offset_y + row * CELL_SIZE + CELL_SIZE / 2;

    let matrix = if player == 1 { &MATRIX_X } else { &MATRIX_O };
    let color = if highlight {
        WIN_COLOR
    } else if player == 1 {
        CMF_ORANGE
    } else {
        WHITE
    };

    let dot_gap: i16 = 12;
    let start_x = cell_cx - 2 * dot_gap;
    let start_y = cell_cy - 2 * dot_gap;

    for r in 0..5 {
        for c in 0..5 {
            if matrix[r * 5 + c] == 1 {
                let dist_center = ((r as i16 - 2).abs() + (c as i16 - 2).abs()) / 2;
                let radius = (anim_r - dist_center).clamp(0, 4);
                let px = start_x + (c as i16) * dot_gap;
                let py = start_y + (r as i16) * dot_gap;
                draw_dot(api, px, py, radius, color);
            }
        }
    }
}

fn check_winner(board: &[u8; 9]) -> (u8, Option<usize>) {
    for line_idx in 0..8 {
        let base = line_idx * 3;
        let a = board[WIN_LINES[base]];
        if a != 0 && a == board[WIN_LINES[base + 1]] && a == board[WIN_LINES[base + 2]] {
            return (a, Some(line_idx));
        }
    }
    let mut full = true;
    for &cell in board.iter() {
        if cell == 0 {
            full = false;
            break;
        }
    }
    if full {
        (3, None)
    } else {
        (0, None)
    }
}

fn minimax(board: &mut [u8; 9], depth: i32, is_max: bool) -> i32 {
    let (status, _) = check_winner(board);
    if status == 2 {
        return 10 - depth;
    }
    if status == 1 {
        return depth - 10;
    }
    if status == 3 {
        return 0;
    }

    if is_max {
        let mut best = -100;
        for i in 0..9 {
            if board[i] == 0 {
                board[i] = 2;
                let score = minimax(board, depth + 1, false);
                board[i] = 0;
                if score > best {
                    best = score;
                }
            }
        }
        best
    } else {
        let mut best = 100;
        for i in 0..9 {
            if board[i] == 0 {
                board[i] = 1;
                let score = minimax(board, depth + 1, true);
                board[i] = 0;
                if score < best {
                    best = score;
                }
            }
        }
        best
    }
}

fn choose_bot_move(board: &mut [u8; 9], seed: u32) -> Option<usize> {
    let mut empty = [0usize; 9];
    let mut count = 0usize;
    for i in 0..9 {
        if board[i] == 0 {
            empty[count] = i;
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }

    if (seed % 5) == 0 {
        return Some(empty[(seed as usize / 7) % count]);
    }

    let mut best_score = -100;
    let mut best_move = empty[0];
    for idx in 0..count {
        let pos = empty[idx];
        board[pos] = 2;
        let score = minimax(board, 0, false);
        board[pos] = 0;
        if score > best_score {
            best_score = score;
            best_move = pos;
        }
    }
    Some(best_move)
}

fn hit_card(tx: i16, ty: i16, cx: i16, card_y: i16) -> bool {
    let x0 = cx - CARD_W / 2;
    tx >= x0 && tx < x0 + CARD_W && ty >= card_y && ty < card_y + CARD_H
}

fn main(api: &'static Api) -> i32 {
    let width = api.width as i16;
    let height = api.height as i16;
    let cx = width / 2;
    let cy = height / 2;

    let offset_x = (width - BOARD_SIZE) / 2;
    let offset_y = (height - BOARD_SIZE) / 2;

    let mut board = [0u8; 9];
    let mut cell_anim = [0i16; 9];

    let mut x_wins: u8 = 0;
    let mut o_wins: u8 = 0;

    let mut mode: u8 = MODE_BOT;
    let mut current_player: u8 = 1;
    let mut state: u8 = STATE_MODE_SELECT;
    let mut winner: u8 = 0;
    let mut win_line_idx: Option<usize> = None;

    let mut intro_step: i16 = 0;
    let mut last_tick = api.now();
    let mut bot_wait_start = 0u32;

    loop {
        let now = api.now();

        if now.wrapping_sub(last_tick) >= 25 {
            last_tick = now;

            if state == STATE_INTRO {
                intro_step += 2;
                if intro_step >= 26 {
                    state = STATE_PLAYING;
                }
            }

            if state != STATE_MODE_SELECT {
                for i in 0..9 {
                    if board[i] != 0 && cell_anim[i] < 6 {
                        cell_anim[i] += 1;
                    }
                }
            }

            if state == STATE_BOT_THINKING && now.wrapping_sub(bot_wait_start) >= 350 {
                if let Some(m) = choose_bot_move(&mut board, now) {
                    board[m] = 2;
                    cell_anim[m] = 1;
                }
                let (res, line) = check_winner(&board);
                if res != 0 {
                    winner = res;
                    win_line_idx = line;
                    state = STATE_GAME_OVER;
                    if res == 1 {
                        x_wins = x_wins.saturating_add(1);
                    } else if res == 2 {
                        o_wins = o_wins.saturating_add(1);
                    }
                } else {
                    current_player = 1;
                    state = STATE_PLAYING;
                }
            }
        }

        api.rect(0, 0, api.width, api.height, BG_COLOR);

        draw_dot(api, cx, 24, 2, CMF_ORANGE);
        draw_dot(api, cx, height - 24, 2, BEZEL_DOT_COLOR);

        if state == STATE_MODE_SELECT {
            draw_centered(api, cx, 56, "DOT X/O", WHITE);
            draw_centered(api, cx, 88, "SELECT MODE", GRID_DOT_COLOR);

            draw_card(api, cx, BOT_CARD_Y, "VS BOT", "YOU VS AI", CMF_ORANGE);
            draw_card(api, cx, PVP_CARD_Y, "2 PLAYERS", "X AND O", WHITE);

            draw_centered(api, cx, height - 62, "TAP MODE", BEZEL_DOT_COLOR);
        } else {
            draw_centered(api, cx, 36, "< MODE", GRID_DOT_COLOR);

            let mut score_str = [b'X', b':', b'0', b' ', b' ', b'O', b':', b'0'];
            score_str[2] = b'0' + (x_wins % 10);
            score_str[7] = b'0' + (o_wins % 10);
            let score_label = core::str::from_utf8(&score_str).unwrap_or("X:0  O:0");
            draw_centered(api, cx, 62, score_label, CMF_ORANGE);

            draw_dot_grid(api, offset_x, offset_y, cx, cy, intro_step);

            for i in 0..9 {
                if board[i] != 0 {
                    let is_win_cell = if let Some(l_idx) = win_line_idx {
                        let base = l_idx * 3;
                        WIN_LINES[base] == i
                            || WIN_LINES[base + 1] == i
                            || WIN_LINES[base + 2] == i
                    } else {
                        false
                    };
                    draw_dot_symbol(
                        api,
                        i,
                        board[i],
                        offset_x,
                        offset_y,
                        cell_anim[i],
                        is_win_cell,
                    );
                }
            }

            match state {
                STATE_INTRO => draw_centered(api, cx, height - 74, "LOADING...", GRID_DOT_COLOR),
                STATE_PLAYING => {
                    if mode == MODE_BOT {
                        draw_centered(api, cx, height - 74, "YOUR TURN", WHITE);
                    } else if current_player == 1 {
                        draw_centered(api, cx, height - 74, "X TURN", CMF_ORANGE);
                    } else {
                        draw_centered(api, cx, height - 74, "O TURN", WHITE);
                    }
                }
                STATE_BOT_THINKING => {
                    draw_centered(api, cx, height - 74, "BOT TURN..", CMF_ORANGE)
                }
                _ => {
                    if winner == 1 {
                        let label = if mode == MODE_BOT {
                            "YOU WIN!"
                        } else {
                            "X WINS!"
                        };
                        draw_centered(api, cx, height - 84, label, CMF_ORANGE);
                    } else if winner == 2 {
                        let label = if mode == MODE_BOT {
                            "BOT WINS"
                        } else {
                            "O WINS!"
                        };
                        draw_centered(api, cx, height - 84, label, WHITE);
                    } else {
                        draw_centered(api, cx, height - 84, "DRAW!", GRID_DOT_COLOR);
                    }
                    draw_centered(api, cx, height - 58, "TAP TO RETRY", GRID_DOT_COLOR);
                }
            }
        }

        api.show();

        if let Some(event) = api.event(20) {
            match event.kind {
                BUTTON => return 0,

                CROWN => {
                    if state == STATE_GAME_OVER {
                        board = [0u8; 9];
                        cell_anim = [0i16; 9];
                        current_player = 1;
                        winner = 0;
                        win_line_idx = None;
                        intro_step = 0;
                        state = STATE_INTRO;
                    }
                }

                TOUCH_DOWN => {
                    let tx = event.x;
                    let ty = event.y;

                    if state == STATE_MODE_SELECT {
                        if hit_card(tx, ty, cx, BOT_CARD_Y) {
                            mode = MODE_BOT;
                            x_wins = 0;
                            o_wins = 0;
                            board = [0u8; 9];
                            cell_anim = [0i16; 9];
                            current_player = 1;
                            winner = 0;
                            win_line_idx = None;
                            intro_step = 0;
                            state = STATE_INTRO;
                        } else if hit_card(tx, ty, cx, PVP_CARD_Y) {
                            mode = MODE_PVP;
                            x_wins = 0;
                            o_wins = 0;
                            board = [0u8; 9];
                            cell_anim = [0i16; 9];
                            current_player = 1;
                            winner = 0;
                            win_line_idx = None;
                            intro_step = 0;
                            state = STATE_INTRO;
                        }
                    } else if ty < offset_y - 4 {
                        board = [0u8; 9];
                        cell_anim = [0i16; 9];
                        current_player = 1;
                        winner = 0;
                        win_line_idx = None;
                        intro_step = 0;
                        state = STATE_MODE_SELECT;
                    } else if state == STATE_INTRO {
                        intro_step = 26;
                        state = STATE_PLAYING;
                    } else if state == STATE_GAME_OVER {
                        board = [0u8; 9];
                        cell_anim = [0i16; 9];
                        current_player = 1;
                        winner = 0;
                        win_line_idx = None;
                        intro_step = 0;
                        state = STATE_INTRO;
                    } else if state == STATE_PLAYING
                        && tx >= offset_x
                        && tx < offset_x + BOARD_SIZE
                        && ty >= offset_y
                        && ty < offset_y + BOARD_SIZE
                    {
                        let col = ((tx - offset_x) / CELL_SIZE) as usize;
                        let row = ((ty - offset_y) / CELL_SIZE) as usize;
                        let idx = row * 3 + col;
                        if idx < 9 && board[idx] == 0 {
                            let placed = current_player;
                            board[idx] = placed;
                            cell_anim[idx] = 1;
                            let (res, line) = check_winner(&board);
                            if res != 0 {
                                winner = res;
                                win_line_idx = line;
                                state = STATE_GAME_OVER;
                                if res == 1 {
                                    x_wins = x_wins.saturating_add(1);
                                } else if res == 2 {
                                    o_wins = o_wins.saturating_add(1);
                                }
                            } else if mode == MODE_BOT {
                                current_player = 2;
                                state = STATE_BOT_THINKING;
                                bot_wait_start = api.now();
                            } else {
                                current_player = if placed == 1 { 2 } else { 1 };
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
    fn detects_row_col_diag_wins_and_draw() {
        let row_win = [1, 1, 1, 0, 2, 0, 2, 0, 0];
        assert_eq!(check_winner(&row_win), (1, Some(0)));

        let col_win = [0, 2, 1, 0, 2, 1, 1, 2, 0];
        assert_eq!(check_winner(&col_win), (2, Some(4)));

        let diag_win = [1, 2, 0, 2, 1, 0, 0, 0, 1];
        assert_eq!(check_winner(&diag_win), (1, Some(6)));

        let draw = [1, 2, 1, 1, 2, 2, 2, 1, 1];
        assert_eq!(check_winner(&draw), (3, None));

        let ongoing = [1, 0, 2, 0, 1, 0, 0, 0, 0];
        assert_eq!(check_winner(&ongoing), (0, None));
    }

    #[test]
    fn bot_blocks_immediate_win() {
        let mut board = [1, 1, 0, 0, 2, 0, 0, 0, 0];
        // seed % 5 != 0 ensures minimax path
        assert_eq!(choose_bot_move(&mut board, 1), Some(2));
    }

    #[test]
    fn hit_card_matches_bounds() {
        let cx = 233;
        assert!(hit_card(233, BOT_CARD_Y + 10, cx, BOT_CARD_Y));
        assert!(hit_card(233, PVP_CARD_Y + 10, cx, PVP_CARD_Y));
        assert!(!hit_card(233, BOT_CARD_Y + 10, cx, PVP_CARD_Y));
        assert!(!hit_card(10, BOT_CARD_Y + 10, cx, BOT_CARD_Y));
    }
}
