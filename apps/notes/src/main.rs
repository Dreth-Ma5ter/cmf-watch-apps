#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
cmf_wp2_app::app_icon!();
#[cfg(not(test))]
cmf_wp2_app::app_features!(cmf_wp2_app::WIDGET);

use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME, TOUCH_DOWN};
use cmf_wp2_ui::draw::rrect;
use cmf_wp2_ui::haptic::{DOUBLE, Motor, TICK};
use cmf_wp2_ui::Rgb;

#[cfg(not(test))]
cmf_wp2_app::entry!(main);

const W: i32 = 466;
const H: i32 = 466;
const CX: i32 = W / 2;

// Android Material You dark palette (Google Keep inspired)
const BG: Rgb = Rgb(13, 15, 20);
const CARD: Rgb = Rgb(30, 34, 43);
const KEY_BG: Rgb = Rgb(43, 49, 64);
const KEY_UTIL: Rgb = Rgb(56, 66, 86);
const BORDER: Rgb = Rgb(62, 70, 88);
const PRIMARY: Rgb = Rgb(168, 199, 250);       // Material 3 primary blue
const ON_PRIMARY: Rgb = Rgb(6, 46, 111);       // Material 3 on-primary
const KEEP_YELLOW: Rgb = Rgb(253, 226, 147);   // Google Keep title accent
const TEXT: Rgb = Rgb(227, 227, 227);          // on-surface
const MUTED: Rgb = Rgb(154, 160, 166);         // on-surface-variant
const DANGER_BG: Rgb = Rgb(96, 20, 16);        // Material error-container
const DANGER_FG: Rgb = Rgb(242, 184, 181);     // Material on-error-container
const DANGER_SOLID: Rgb = Rgb(220, 54, 46);

const MAGIC: [u8; 4] = *b"NT1\0";
const MAX_NOTES: usize = 8;
const MAX_TITLE_LEN: usize = 24;
const MAX_BODY_LEN: usize = 160;
const BLOB_CAP: usize = 5 + MAX_NOTES * (2 + MAX_TITLE_LEN + MAX_BODY_LEN);

const SCREEN_LIST: u8 = 0;
const SCREEN_READ: u8 = 1;
const SCREEN_EDIT: u8 = 2;

const FIELD_TITLE: u8 = 0;
const FIELD_BODY: u8 = 1;

// QWERTY layout constants sized for 466x466 round AMOLED
const KEY_W: i32 = 36;
const KEY_H: i32 = 38;
const KEY_GAP: i32 = 3;
const ROW1_Y: i32 = 198;
const ROW2_Y: i32 = 240;
const ROW3_Y: i32 = 282;
const ROW4_Y: i32 = 324;

const ROW1_X0: i32 = CX - (10 * KEY_W + 9 * KEY_GAP) / 2; // 39..427 (safe at y=198)
const ROW2_X0: i32 = CX - (9 * KEY_W + 8 * KEY_GAP) / 2;  // 59..407
const ROW3_X0: i32 = CX - (9 * KEY_W + 8 * KEY_GAP) / 2;  // 59..407

// Bottom utility row (fits cleanly inside circle at y=362)
const UTIL_SYM_X: i32 = 78;
const UTIL_SYM_W: i32 = 70;
const UTIL_SPC_X: i32 = 154;
const UTIL_SPC_W: i32 = 122;
const UTIL_DOT_X: i32 = 282;
const UTIL_DOT_W: i32 = 44;
const UTIL_RET_X: i32 = 332;
const UTIL_RET_W: i32 = 56;

const ROW1_UPPER: [u8; 10] = *b"QWERTYUIOP";
const ROW2_UPPER: [u8; 9] = *b"ASDFGHJKL";
const ROW3_UPPER: [u8; 7] = *b"ZXCVBNM";

const ROW1_LOWER: [u8; 10] = *b"qwertyuiop";
const ROW2_LOWER: [u8; 9] = *b"asdfghjkl";
const ROW3_LOWER: [u8; 7] = *b"zxcvbnm";

const ROW1_SYM: [u8; 10] = *b"1234567890";
const ROW2_SYM: [u8; 9] = *b"-/:;()$&@";
const ROW3_SYM: [u8; 7] = *b"!?,\"'=+";

const LIST_PAGE_SIZE: usize = 3;
const LIST_CARD_X: i32 = 64;
const LIST_CARD_W: i32 = 338;
const LIST_CARD_H: i32 = 74;
const LIST_CARD_Y0: i32 = 112;
const LIST_CARD_GAP: i32 = 12;

const READ_COLS: usize = 19;
const READ_VISIBLE_LINES: usize = 7;

#[derive(Clone, Copy)]
struct Note {
    tlen: u8,
    blen: u8,
    title: [u8; MAX_TITLE_LEN],
    body: [u8; MAX_BODY_LEN],
}

impl Note {
    const fn empty() -> Self {
        Self {
            tlen: 0,
            blen: 0,
            title: [0; MAX_TITLE_LEN],
            body: [0; MAX_BODY_LEN],
        }
    }

    fn title_bytes(&self) -> &[u8] {
        let n = (self.tlen as usize).min(MAX_TITLE_LEN);
        &self.title[..n]
    }

    fn body_bytes(&self) -> &[u8] {
        let n = (self.blen as usize).min(MAX_BODY_LEN);
        &self.body[..n]
    }

    fn is_empty(&self) -> bool {
        self.tlen == 0 && self.blen == 0
    }

    fn push_title(&mut self, b: u8) -> bool {
        if b == b'\n' {
            return false;
        }
        let n = self.tlen as usize;
        if n < MAX_TITLE_LEN {
            self.title[n] = b;
            self.tlen = (n + 1) as u8;
            true
        } else {
            false
        }
    }

    fn pop_title(&mut self) -> bool {
        if self.tlen > 0 {
            self.tlen -= 1;
            true
        } else {
            false
        }
    }

    fn push_body(&mut self, b: u8) -> bool {
        let n = self.blen as usize;
        if n < MAX_BODY_LEN {
            self.body[n] = b;
            self.blen = (n + 1) as u8;
            true
        } else {
            false
        }
    }

    fn pop_body(&mut self) -> bool {
        if self.blen > 0 {
            self.blen -= 1;
            true
        } else {
            false
        }
    }

    fn copy_from(&mut self, other: &Note) {
        self.tlen = other.tlen;
        self.blen = other.blen;
        let tn = (other.tlen as usize).min(MAX_TITLE_LEN);
        let bn = (other.blen as usize).min(MAX_BODY_LEN);
        self.title[..tn].copy_from_slice(&other.title[..tn]);
        self.body[..bn].copy_from_slice(&other.body[..bn]);
    }
}

struct Notebook {
    count: usize,
    notes: [Note; MAX_NOTES],
}

impl Notebook {
    const fn new() -> Self {
        Self {
            count: 0,
            notes: [Note::empty(); MAX_NOTES],
        }
    }

    fn serialize(&self, out: &mut [u8]) -> usize {
        if out.len() < 5 {
            return 0;
        }
        out[0..4].copy_from_slice(&MAGIC);
        let cnt = self.count.min(MAX_NOTES);
        out[4] = cnt as u8;
        let mut pos = 5usize;
        for i in 0..cnt {
            let tn = (self.notes[i].tlen as usize).min(MAX_TITLE_LEN);
            let bn = (self.notes[i].blen as usize).min(MAX_BODY_LEN);
            if pos + 2 + tn + bn > out.len() {
                break;
            }
            out[pos] = tn as u8;
            out[pos + 1] = bn as u8;
            pos += 2;
            out[pos..pos + tn].copy_from_slice(&self.notes[i].title[..tn]);
            pos += tn;
            out[pos..pos + bn].copy_from_slice(&self.notes[i].body[..bn]);
            pos += bn;
        }
        pos
    }

    fn deserialize(&mut self, src: &[u8]) -> bool {
        if src.len() < 5 || src[0..4] != MAGIC {
            return false;
        }
        let cnt = (src[4] as usize).min(MAX_NOTES);
        let mut pos = 5usize;
        self.count = 0;
        for i in 0..cnt {
            if pos + 2 > src.len() {
                break;
            }
            let tn = (src[pos] as usize).min(MAX_TITLE_LEN);
            let bn = (src[pos + 1] as usize).min(MAX_BODY_LEN);
            pos += 2;
            if pos + tn + bn > src.len() {
                break;
            }
            self.notes[i].tlen = tn as u8;
            self.notes[i].blen = bn as u8;
            self.notes[i].title[..tn].copy_from_slice(&src[pos..pos + tn]);
            pos += tn;
            self.notes[i].body[..bn].copy_from_slice(&src[pos..pos + bn]);
            pos += bn;
            self.count += 1;
        }
        true
    }

    fn save_note(&mut self, edit_idx: Option<usize>, note: &Note) -> usize {
        match edit_idx {
            Some(i) if i < self.count => {
                self.notes[i].copy_from(note);
                i
            }
            _ => {
                let limit = if self.count < MAX_NOTES {
                    self.count
                } else {
                    MAX_NOTES - 1
                };
                for j in (1..=limit).rev() {
                    let pt = self.notes[j - 1].tlen;
                    let pb = self.notes[j - 1].blen;
                    self.notes[j].tlen = pt;
                    self.notes[j].blen = pb;
                    let tn = (pt as usize).min(MAX_TITLE_LEN);
                    let bn = (pb as usize).min(MAX_BODY_LEN);
                    for k in 0..tn {
                        self.notes[j].title[k] = self.notes[j - 1].title[k];
                    }
                    for k in 0..bn {
                        self.notes[j].body[k] = self.notes[j - 1].body[k];
                    }
                }
                self.notes[0].copy_from(note);
                if self.count < MAX_NOTES {
                    self.count += 1;
                }
                0
            }
        }
    }

    fn delete(&mut self, idx: usize) {
        if idx >= self.count {
            return;
        }
        for j in idx..self.count - 1 {
            let nt = self.notes[j + 1].tlen;
            let nb = self.notes[j + 1].blen;
            self.notes[j].tlen = nt;
            self.notes[j].blen = nb;
            let tn = (nt as usize).min(MAX_TITLE_LEN);
            let bn = (nb as usize).min(MAX_BODY_LEN);
            for k in 0..tn {
                self.notes[j].title[k] = self.notes[j + 1].title[k];
            }
            for k in 0..bn {
                self.notes[j].body[k] = self.notes[j + 1].body[k];
            }
        }
        self.count -= 1;
        self.notes[self.count].tlen = 0;
        self.notes[self.count].blen = 0;
    }
}

static mut BOOK: Notebook = Notebook::new();
static mut RAW_BUF: [u8; BLOB_CAP] = [0; BLOB_CAP];
static mut DRAFT: Note = Note::empty();

fn count_wrapped_lines(data: &[u8], cols: usize) -> usize {
    if data.is_empty() {
        return 1;
    }
    let mut lines = 1usize;
    let mut cur = 0usize;
    for &b in data {
        if b == b'\n' {
            lines += 1;
            cur = 0;
        } else {
            if cur >= cols {
                lines += 1;
                cur = 0;
            }
            cur += 1;
        }
    }
    lines
}

fn draw_wrapped_window(
    api: &Api,
    data: &[u8],
    cols: usize,
    first_line: usize,
    max_lines: usize,
    x: i16,
    y0: i16,
    line_h: i16,
    color: u16,
    cursor: bool,
) {
    let mut line_buf = [0u8; 22];
    let mut cur_len = 0usize;
    let mut line_idx = 0usize;
    let limit = cols.min(20);

    let emit = |idx: usize, buf: &mut [u8; 22], len: usize, is_last: bool| {
        if idx >= first_line && idx < first_line + max_lines {
            let mut n = len.min(20);
            if cursor && is_last && n < 21 {
                buf[n] = b'_';
                n += 1;
            }
            let s = core::str::from_utf8(&buf[..n]).unwrap_or("");
            let row = (idx - first_line) as i16;
            api.text(x, y0 + row * line_h, s, color);
        }
    };

    for &b in data {
        if b == b'\n' {
            emit(line_idx, &mut line_buf, cur_len, false);
            line_idx += 1;
            cur_len = 0;
            continue;
        }
        if cur_len >= limit {
            emit(line_idx, &mut line_buf, cur_len, false);
            line_idx += 1;
            cur_len = 0;
        }
        line_buf[cur_len] = b;
        cur_len += 1;
    }
    emit(line_idx, &mut line_buf, cur_len, true);
}

fn clip_str<'a>(bytes: &[u8], max_chars: usize, fallback: &'a str, out: &'a mut [u8; 24]) -> &'a str {
    if bytes.is_empty() {
        return fallback;
    }
    let mut n = 0usize;
    for &b in bytes {
        if b == b'\n' || n >= max_chars.min(out.len()) {
            break;
        }
        out[n] = b;
        n += 1;
    }
    if n == 0 {
        fallback
    } else {
        core::str::from_utf8(&out[..n]).unwrap_or(fallback)
    }
}

fn write_usize(mut v: usize, dst: &mut [u8]) -> usize {
    if dst.is_empty() {
        return 0;
    }
    if v == 0 {
        dst[0] = b'0';
        return 1;
    }
    let mut tmp = [0u8; 10];
    let mut len = 0usize;
    while v > 0 && len < tmp.len() {
        tmp[len] = b'0' + (v % 10) as u8;
        v /= 10;
        len += 1;
    }
    let n = len.min(dst.len());
    for i in 0..n {
        dst[i] = tmp[len - 1 - i];
    }
    n
}

fn format_pair<'a>(a: usize, sep: &[u8], b: usize, out: &'a mut [u8; 16]) -> &'a str {
    let mut pos = 0usize;
    pos += write_usize(a, &mut out[pos..]);
    let sn = sep.len().min(out.len() - pos);
    out[pos..pos + sn].copy_from_slice(&sep[..sn]);
    pos += sn;
    pos += write_usize(b, &mut out[pos..]);
    core::str::from_utf8(&out[..pos]).unwrap_or("")
}

fn format_widget_value<'a>(book: &Notebook, buf: &'a mut [u8; 39]) -> &'a str {
    let mut pos = 0usize;
    pos += write_usize(book.count, &mut buf[pos..]);
    let word = if book.count == 1 {
        b" note\n" as &[u8]
    } else {
        b" notes\n" as &[u8]
    };
    let wn = word.len().min(buf.len() - pos);
    buf[pos..pos + wn].copy_from_slice(&word[..wn]);
    pos += wn;

    if book.count == 0 {
        let hint = b"Tap + New";
        let hn = hint.len().min(buf.len() - pos);
        buf[pos..pos + hn].copy_from_slice(&hint[..hn]);
        pos += hn;
    } else {
        let mut tbuf = [0u8; 24];
        let label = clip_str(book.notes[0].title_bytes(), 18, "Untitled", &mut tbuf).as_bytes();
        let ln = label.len().min(buf.len() - pos);
        buf[pos..pos + ln].copy_from_slice(&label[..ln]);
        pos += ln;
    }
    core::str::from_utf8(&buf[..pos]).unwrap_or("0 notes")
}

fn qwerty_rows(sym: bool, shift: bool) -> (&'static [u8; 10], &'static [u8; 9], &'static [u8; 7]) {
    if sym {
        (&ROW1_SYM, &ROW2_SYM, &ROW3_SYM)
    } else if shift {
        (&ROW1_UPPER, &ROW2_UPPER, &ROW3_UPPER)
    } else {
        (&ROW1_LOWER, &ROW2_LOWER, &ROW3_LOWER)
    }
}

fn hit_rect(tx: i32, ty: i32, x: i32, y: i32, w: i32, h: i32) -> bool {
    tx >= x && tx < x + w && ty >= y && ty < y + h
}

fn draw_centered(api: &Api, cx: i32, y: i32, text: &str, color: Rgb) {
    let w = (text.len() as i32) * 16;
    api.text((cx - w / 2) as i16, y as i16, text, color.rgb565());
}

fn draw_pill(api: &'static Api, x: i32, y: i32, w: i32, h: i32, r: i32, fill: Rgb, under: Rgb) {
    let mut s = api;
    rrect(&mut s, x, y, w, h, r, fill, under);
}

fn draw_outlined_pill(
    api: &'static Api,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    r: i32,
    fill: Rgb,
    border: Rgb,
    under: Rgb,
) {
    let mut s = api;
    rrect(&mut s, x, y, w, h, r, border, under);
    rrect(&mut s, x + 2, y + 2, w - 4, h - 4, (r - 2).max(2), fill, border);
}

fn draw_key(api: &'static Api, x: i32, y: i32, w: i32, label: &str, fill: Rgb, ink: Rgb) {
    draw_pill(api, x, y, w, KEY_H, 8, fill, BG);
    draw_centered(api, x + w / 2, y + 11, label, ink);
}

fn save_notebook(api: &Api, book: &Notebook) {
    let raw = unsafe { &mut *core::ptr::addr_of_mut!(RAW_BUF) };
    let n = book.serialize(raw);
    let _ = api.save(&raw[..n]);
}

fn update_widget(api: &Api, book: &Notebook) {
    let mut wb = [0u8; 39];
    let val = format_widget_value(book, &mut wb);
    let _ = api.widget("Notes", val);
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

fn push_active(draft: &mut Note, field: u8, b: u8) -> bool {
    if field == FIELD_TITLE {
        draft.push_title(b)
    } else {
        draft.push_body(b)
    }
}

fn pop_active(draft: &mut Note, field: u8) -> bool {
    if field == FIELD_TITLE {
        draft.pop_title()
    } else {
        draft.pop_body()
    }
}

fn main(api: &'static Api) -> i32 {
    let mut motor = Motor::new(api);
    let book = unsafe { &mut *core::ptr::addr_of_mut!(BOOK) };
    let raw = unsafe { &mut *core::ptr::addr_of_mut!(RAW_BUF) };
    let draft = unsafe { &mut *core::ptr::addr_of_mut!(DRAFT) };

    book.count = 0;
    draft.tlen = 0;
    draft.blen = 0;

    let loaded = api.load(raw);
    if loaded > 0 && (loaded as usize) <= BLOB_CAP {
        let _ = book.deserialize(&raw[..loaded as usize]);
    }

    let mut screen: u8 = SCREEN_LIST;
    let mut list_page: usize = 0;
    let mut sel_idx: usize = 0;
    let mut read_scroll: usize = 0;
    let mut confirm_delete = false;

    let mut edit_idx: Option<usize> = None;
    let mut active_field: u8 = FIELD_TITLE;
    let mut shift = true;
    let mut sym = false;
    let mut dirty = true;

    loop {
        motor.update();
        if dirty {
            dirty = false;
            api.rect(0, 0, W as u16, H as u16, BG.rgb565());

            match screen {
                SCREEN_LIST => {
                    // Material You top header + Keep-style cards + FAB
                    draw_centered(api, CX, 34, "Notes", TEXT);
                    let mut cb = [0u8; 16];
                    let clbl = format_pair(book.count, b"/", MAX_NOTES, &mut cb);
                    draw_centered(api, CX, 62, clbl, MUTED);

                    if book.count == 0 {
                        draw_pill(api, LIST_CARD_X, 152, LIST_CARD_W, 118, 24, CARD, BG);
                        draw_centered(api, CX, 184, "No notes yet", TEXT);
                        draw_centered(api, CX, 216, "Tap + New below", MUTED);
                    } else {
                        let start = list_page * LIST_PAGE_SIZE;
                        for slot in 0..LIST_PAGE_SIZE {
                            let idx = start + slot;
                            if idx >= book.count {
                                break;
                            }
                            let y = LIST_CARD_Y0 + (slot as i32) * (LIST_CARD_H + LIST_CARD_GAP);
                            draw_pill(api, LIST_CARD_X, y, LIST_CARD_W, LIST_CARD_H, 20, CARD, BG);

                            let mut tbuf = [0u8; 24];
                            let title = clip_str(book.notes[idx].title_bytes(), 18, "Untitled", &mut tbuf);
                            api.text((LIST_CARD_X + 20) as i16, (y + 15) as i16, title, KEEP_YELLOW.rgb565());

                            let mut bbuf = [0u8; 24];
                            let snippet = clip_str(book.notes[idx].body_bytes(), 18, "(empty)", &mut bbuf);
                            api.text((LIST_CARD_X + 20) as i16, (y + 42) as i16, snippet, MUTED.rgb565());
                        }
                    }

                    // Bottom Material 3 Extended FAB (+ New) with page arrows
                    let total_pages = (book.count + LIST_PAGE_SIZE - 1).max(1) / LIST_PAGE_SIZE;
                    if total_pages > 1 && list_page > 0 {
                        draw_pill(api, 72, 376, 46, 46, 23, CARD, BG);
                        draw_centered(api, 95, 391, "<", TEXT);
                    }
                    draw_pill(api, CX - 78, 372, 156, 52, 26, PRIMARY, BG);
                    draw_centered(api, CX, 390, "+ New", ON_PRIMARY);
                    if total_pages > 1 && list_page + 1 < total_pages {
                        draw_pill(api, W - 118, 376, 46, 46, 23, CARD, BG);
                        draw_centered(api, W - 95, 391, ">", TEXT);
                    }
                }

                SCREEN_READ => {
                    draw_pill(api, CX - 76, 26, 152, 34, 17, CARD, BG);
                    draw_centered(api, CX, 35, "< Notes", MUTED);

                    draw_pill(api, 58, 70, 350, 286, 24, CARD, BG);

                    let note = if sel_idx < book.count {
                        &book.notes[sel_idx]
                    } else {
                        &*draft
                    };

                    let mut tbuf = [0u8; 24];
                    let title = clip_str(note.title_bytes(), 19, "Untitled", &mut tbuf);
                    api.text(78, 86, title, KEEP_YELLOW.rgb565());
                    api.rect(78, 112, 310, 2, BORDER.rgb565());

                    let lcount = count_wrapped_lines(note.body_bytes(), READ_COLS);
                    let max_scroll = lcount.saturating_sub(READ_VISIBLE_LINES);
                    if read_scroll > max_scroll {
                        read_scroll = max_scroll;
                    }
                    draw_wrapped_window(
                        api,
                        note.body_bytes(),
                        READ_COLS,
                        read_scroll,
                        READ_VISIBLE_LINES,
                        78,
                        126,
                        30,
                        TEXT.rgb565(),
                        false,
                    );

                    // Material 3 action pills: Edit + Delete (2-tap confirm)
                    draw_pill(api, 92, 370, 134, 48, 24, PRIMARY, BG);
                    draw_centered(api, 159, 386, "Edit", ON_PRIMARY);

                    let (dfill, dtxt, dcol) = if confirm_delete {
                        (DANGER_SOLID, "Sure?", TEXT)
                    } else {
                        (DANGER_BG, "Delete", DANGER_FG)
                    };
                    draw_pill(api, 240, 370, 134, 48, 24, dfill, BG);
                    draw_centered(api, 307, 386, dtxt, dcol);
                }

                _ => {
                    // Android Material 3 Top Bar (Cancel / Save)
                    draw_pill(api, 96, 24, 126, 38, 19, CARD, BG);
                    draw_centered(api, 159, 35, "Cancel", MUTED);

                    draw_pill(api, 244, 24, 126, 38, 19, PRIMARY, BG);
                    draw_centered(api, 307, 35, "Save", ON_PRIMARY);

                    // Material 3 segmented tab for Title / Body
                    let is_title = active_field == FIELD_TITLE;
                    draw_pill(
                        api,
                        78,
                        70,
                        148,
                        34,
                        17,
                        if is_title { PRIMARY } else { CARD },
                        BG,
                    );
                    draw_centered(api, 152, 79, "Title", if is_title { ON_PRIMARY } else { MUTED });

                    draw_pill(
                        api,
                        240,
                        70,
                        148,
                        34,
                        17,
                        if !is_title { PRIMARY } else { CARD },
                        BG,
                    );
                    draw_centered(api, 314, 79, "Body", if !is_title { ON_PRIMARY } else { MUTED });

                    // Active input box
                    draw_outlined_pill(api, 60, 112, 346, 76, 18, CARD, PRIMARY, BG);
                    if is_title {
                        let mut tbuf = [0u8; 22];
                        let n = (draft.tlen as usize).min(19);
                        tbuf[..n].copy_from_slice(&draft.title[..n]);
                        tbuf[n] = b'_';
                        let s = core::str::from_utf8(&tbuf[..n + 1]).unwrap_or("_");
                        api.text(78, 142, s, KEEP_YELLOW.rgb565());
                    } else {
                        let lcount = count_wrapped_lines(draft.body_bytes(), 19);
                        let first = lcount.saturating_sub(2);
                        draw_wrapped_window(
                            api,
                            draft.body_bytes(),
                            19,
                            first,
                            2,
                            78,
                            126,
                            26,
                            TEXT.rgb565(),
                            true,
                        );
                    }

                    // Gboard-style QWERTY keyboard
                    let (r1, r2, r3) = qwerty_rows(sym, shift);
                    for (i, &b) in r1.iter().enumerate() {
                        let kx = ROW1_X0 + (i as i32) * (KEY_W + KEY_GAP);
                        let ch = [b];
                        draw_key(api, kx, ROW1_Y, KEY_W, core::str::from_utf8(&ch).unwrap_or(" "), KEY_BG, TEXT);
                    }
                    for (i, &b) in r2.iter().enumerate() {
                        let kx = ROW2_X0 + (i as i32) * (KEY_W + KEY_GAP);
                        let ch = [b];
                        draw_key(api, kx, ROW2_Y, KEY_W, core::str::from_utf8(&ch).unwrap_or(" "), KEY_BG, TEXT);
                    }
                    // Row 3: Shift + 7 keys + Backspace
                    let shift_fill = if !sym && shift { PRIMARY } else { KEY_UTIL };
                    let shift_ink = if !sym && shift { ON_PRIMARY } else { TEXT };
                    draw_key(api, ROW3_X0, ROW3_Y, KEY_W, if sym { "#" } else { "^" }, shift_fill, shift_ink);
                    for (i, &b) in r3.iter().enumerate() {
                        let kx = ROW3_X0 + ((i + 1) as i32) * (KEY_W + KEY_GAP);
                        let ch = [b];
                        draw_key(api, kx, ROW3_Y, KEY_W, core::str::from_utf8(&ch).unwrap_or(" "), KEY_BG, TEXT);
                    }
                    let bs_x = ROW3_X0 + 8 * (KEY_W + KEY_GAP);
                    draw_key(api, bs_x, ROW3_Y, KEY_W, "<", DANGER_BG, DANGER_FG);

                    // Row 4: ?123 | space | . | enter
                    draw_key(api, UTIL_SYM_X, ROW4_Y, UTIL_SYM_W, if sym { "ABC" } else { "123" }, KEY_UTIL, TEXT);
                    draw_key(api, UTIL_SPC_X, ROW4_Y, UTIL_SPC_W, "space", KEY_BG, MUTED);
                    draw_key(api, UTIL_DOT_X, ROW4_Y, UTIL_DOT_W, ".", KEY_BG, TEXT);
                    draw_key(api, UTIL_RET_X, ROW4_Y, UTIL_RET_W, "OK", PRIMARY, ON_PRIMARY);
                }
            }

            api.show();
        }

        let wait = motor.wait().unwrap_or(200);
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
                    let d = if ev.delta > 0 { 1i32 } else { -1i32 };
                    match screen {
                        SCREEN_LIST => {
                            let total_pages =
                                (book.count + LIST_PAGE_SIZE - 1).max(1) / LIST_PAGE_SIZE;
                            if total_pages > 1 {
                                let next = (list_page as i32 + d).clamp(0, total_pages as i32 - 1)
                                    as usize;
                                if next != list_page {
                                    list_page = next;
                                    motor.play(TICK);
                                    dirty = true;
                                }
                            }
                        }
                        SCREEN_READ => {
                            let next = (read_scroll as i32 + d).max(0) as usize;
                            if next != read_scroll {
                                read_scroll = next;
                                motor.play(TICK);
                                dirty = true;
                            }
                        }
                        _ => {
                            shift = !shift;
                            motor.play(TICK);
                            dirty = true;
                        }
                    }
                }
                TOUCH_DOWN => {
                    let tx = ev.x as i32;
                    let ty = ev.y as i32;
                    match screen {
                        SCREEN_LIST => {
                            let total_pages =
                                (book.count + LIST_PAGE_SIZE - 1).max(1) / LIST_PAGE_SIZE;
                            if hit_rect(tx, ty, CX - 78, 368, 156, 60) {
                                edit_idx = None;
                                draft.tlen = 0;
                                draft.blen = 0;
                                active_field = FIELD_TITLE;
                                shift = true;
                                sym = false;
                                screen = SCREEN_EDIT;
                                motor.play(TICK);
                                dirty = true;
                            } else if total_pages > 1 && ty >= 364 && tx < CX - 78 && list_page > 0 {
                                list_page -= 1;
                                motor.play(TICK);
                                dirty = true;
                            } else if total_pages > 1
                                && ty >= 364
                                && tx > CX + 78
                                && list_page + 1 < total_pages
                            {
                                list_page += 1;
                                motor.play(TICK);
                                dirty = true;
                            } else {
                                let start = list_page * LIST_PAGE_SIZE;
                                for slot in 0..LIST_PAGE_SIZE {
                                    let idx = start + slot;
                                    if idx >= book.count {
                                        break;
                                    }
                                    let y = LIST_CARD_Y0
                                        + (slot as i32) * (LIST_CARD_H + LIST_CARD_GAP);
                                    if hit_rect(tx, ty, LIST_CARD_X, y, LIST_CARD_W, LIST_CARD_H) {
                                        sel_idx = idx;
                                        read_scroll = 0;
                                        confirm_delete = false;
                                        screen = SCREEN_READ;
                                        motor.play(TICK);
                                        dirty = true;
                                        break;
                                    }
                                }
                            }
                        }

                        SCREEN_READ => {
                            if ty < 68 {
                                confirm_delete = false;
                                screen = SCREEN_LIST;
                                motor.play(TICK);
                                dirty = true;
                            } else if hit_rect(tx, ty, 92, 366, 134, 56) {
                                if sel_idx < book.count {
                                    edit_idx = Some(sel_idx);
                                    draft.copy_from(&book.notes[sel_idx]);
                                    active_field = FIELD_BODY;
                                    shift = false;
                                    sym = false;
                                    confirm_delete = false;
                                    screen = SCREEN_EDIT;
                                    motor.play(TICK);
                                    dirty = true;
                                }
                            } else if hit_rect(tx, ty, 240, 366, 134, 56) {
                                if confirm_delete {
                                    book.delete(sel_idx);
                                    let total_pages =
                                        (book.count + LIST_PAGE_SIZE - 1).max(1) / LIST_PAGE_SIZE;
                                    if list_page >= total_pages {
                                        list_page = total_pages.saturating_sub(1);
                                    }
                                    save_notebook(api, book);
                                    update_widget(api, book);
                                    confirm_delete = false;
                                    screen = SCREEN_LIST;
                                    motor.play(DOUBLE);
                                } else {
                                    confirm_delete = true;
                                    motor.play(TICK);
                                }
                                dirty = true;
                            } else if confirm_delete {
                                confirm_delete = false;
                                dirty = true;
                            }
                        }

                        _ => {
                            // SCREEN_EDIT
                            if hit_rect(tx, ty, 92, 20, 134, 46) {
                                screen = if edit_idx.is_some() {
                                    SCREEN_READ
                                } else {
                                    SCREEN_LIST
                                };
                                motor.play(TICK);
                                dirty = true;
                            } else if hit_rect(tx, ty, 240, 20, 134, 46) {
                                if !draft.is_empty() {
                                    sel_idx = book.save_note(edit_idx, draft);
                                    list_page = sel_idx / LIST_PAGE_SIZE;
                                    save_notebook(api, book);
                                    update_widget(api, book);
                                    read_scroll = 0;
                                    confirm_delete = false;
                                    screen = SCREEN_READ;
                                    motor.play(DOUBLE);
                                } else {
                                    screen = SCREEN_LIST;
                                    motor.play(TICK);
                                }
                                dirty = true;
                            } else if hit_rect(tx, ty, 78, 68, 148, 38) {
                                active_field = FIELD_TITLE;
                                motor.play(TICK);
                                dirty = true;
                            } else if hit_rect(tx, ty, 240, 68, 148, 38) {
                                active_field = FIELD_BODY;
                                motor.play(TICK);
                                dirty = true;
                            } else if hit_rect(tx, ty, ROW1_X0, ROW1_Y, 10 * (KEY_W + KEY_GAP), KEY_H) {
                                let col = ((tx - ROW1_X0) / (KEY_W + KEY_GAP)) as usize;
                                if col < 10 {
                                    let (r1, _, _) = qwerty_rows(sym, shift);
                                    if push_active(draft, active_field, r1[col]) {
                                        if !sym && shift {
                                            shift = false;
                                        }
                                        motor.play(TICK);
                                        dirty = true;
                                    }
                                }
                            } else if hit_rect(tx, ty, ROW2_X0, ROW2_Y, 9 * (KEY_W + KEY_GAP), KEY_H) {
                                let col = ((tx - ROW2_X0) / (KEY_W + KEY_GAP)) as usize;
                                if col < 9 {
                                    let (_, r2, _) = qwerty_rows(sym, shift);
                                    if push_active(draft, active_field, r2[col]) {
                                        if !sym && shift {
                                            shift = false;
                                        }
                                        motor.play(TICK);
                                        dirty = true;
                                    }
                                }
                            } else if hit_rect(tx, ty, ROW3_X0, ROW3_Y, 9 * (KEY_W + KEY_GAP), KEY_H) {
                                let col = ((tx - ROW3_X0) / (KEY_W + KEY_GAP)) as usize;
                                if col == 0 {
                                    if !sym {
                                        shift = !shift;
                                        motor.play(TICK);
                                        dirty = true;
                                    }
                                } else if col == 8 {
                                    if pop_active(draft, active_field) {
                                        motor.play(TICK);
                                        dirty = true;
                                    }
                                } else if col <= 7 {
                                    let (_, _, r3) = qwerty_rows(sym, shift);
                                    if push_active(draft, active_field, r3[col - 1]) {
                                        if !sym && shift {
                                            shift = false;
                                        }
                                        motor.play(TICK);
                                        dirty = true;
                                    }
                                }
                            } else if hit_rect(tx, ty, UTIL_SYM_X, ROW4_Y, UTIL_SYM_W, KEY_H) {
                                sym = !sym;
                                motor.play(TICK);
                                dirty = true;
                            } else if hit_rect(tx, ty, UTIL_SPC_X, ROW4_Y, UTIL_SPC_W, KEY_H) {
                                if push_active(draft, active_field, b' ') {
                                    motor.play(TICK);
                                    dirty = true;
                                }
                            } else if hit_rect(tx, ty, UTIL_DOT_X, ROW4_Y, UTIL_DOT_W, KEY_H) {
                                if push_active(draft, active_field, b'.') {
                                    motor.play(TICK);
                                    dirty = true;
                                }
                            } else if hit_rect(tx, ty, UTIL_RET_X, ROW4_Y, UTIL_RET_W, KEY_H) {
                                if active_field == FIELD_TITLE {
                                    active_field = FIELD_BODY;
                                    shift = true;
                                    motor.play(TICK);
                                    dirty = true;
                                } else if draft.push_body(b'\n') {
                                    shift = true;
                                    motor.play(TICK);
                                    dirty = true;
                                }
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
    fn title_and_body_round_trip_and_delete() {
        let mut book = Notebook::new();
        let mut n1 = Note::empty();
        for &b in b"Groceries" {
            assert!(n1.push_title(b));
        }
        for &b in b"Milk\nEggs" {
            assert!(n1.push_body(b));
        }
        book.save_note(None, &n1);

        let mut raw = [0u8; BLOB_CAP];
        let len = book.serialize(&mut raw);
        let mut loaded = Notebook::new();
        assert!(loaded.deserialize(&raw[..len]));
        assert_eq!(loaded.count, 1);
        assert_eq!(loaded.notes[0].title_bytes(), b"Groceries");
        assert_eq!(loaded.notes[0].body_bytes(), b"Milk\nEggs");
        loaded.delete(0);
        assert_eq!(loaded.count, 0);
    }

    #[test]
    fn qwerty_rows_have_expected_order() {
        let (r1, r2, r3) = qwerty_rows(false, true);
        assert_eq!(r1, b"QWERTYUIOP");
        assert_eq!(r2, b"ASDFGHJKL");
        assert_eq!(r3, b"ZXCVBNM");

        let (s1, _, _) = qwerty_rows(true, false);
        assert_eq!(s1, b"1234567890");
    }

    #[test]
    fn widget_formats_count_and_title() {
        let mut book = Notebook::new();
        let mut buf = [0u8; 39];
        assert_eq!(format_widget_value(&book, &mut buf), "0 notes\nTap + New");
    }
}
