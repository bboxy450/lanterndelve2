// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve's src/view.js, src/ui.js, src/models.js and the windows of src/main.js
// (https://github.com/bboxy450/lanterndelve): the lantern-lit diorama, the bar, the pack, the cards and the book.

//! What the world looks like: boxes in the lantern's light, and the windows on top. Reads WORLD, draws it, and hands
//! back what the pointer asked for (`Act`s) for game.rs to carry out.

use crate::data::*;
use crate::game::*;
use crate::sim::*;
use crate::zone::*;
use crate::font::{self, Font, PIX13, PIX15, PIX17, SILK_BOLD};
use bboxy450_wasm::{RawInput, guest::*};

const PANEL: u32 = 0x17141f;
const EDGE: u32 = 0x3a3350;
const INK: u32 = 0x0b0a12;
const PALE: u32 = 0xe9e2d0;
const DIM: u32 = 0x9a93a8;
const GOLD: u32 = 0xffd98a;
const GREEN: u32 = 0x7de08a;
const RED: u32 = 0xff8a70;
const BLUE: u32 = 0x7fb4ff;
/// Text sizes: points per font pixel (letters are 6 wide, lines 9 high).
const SMALL: f32 = 1.5;
const BODY: f32 = 2.;

fn mul(rgb: u32, k: f32) -> u32 {
    let c = |s: u32| (((rgb >> s) & 255) as f32 * k).clamp(0., 255.) as u32;
    c(16) << 16 | c(8) << 8 | c(0)
}
/// The old engine sizes onto the original's fonts: 1 is Pixelify 13, 1.5 is 15, 2 is 17, larger is Silkscreen bold.
fn face(size: f32) -> (&'static Font, f32) {
    if size <= 1. { (&PIX13, 13.) } else if size <= 1.5 { (&PIX15, 15.) } else if size <= 2. { (&PIX17, 17.) } else { (&SILK_BOLD, (size * 10.4).round()) }
}
/// One line of text at `size`.
fn line_h(size: f32) -> f32 { let (f, px) = face(size); (f.line * px / f.em).round() }
pub fn tw(s: &str, size: f32) -> f32 { let (f, px) = face(size); font::width(f, s, px) }
pub fn text(x: f32, y: f32, s: &str, size: f32, rgb: u32) { let (f, px) = face(size); font::draw(f, x, y - 3., s, px, rgb, 1.) }
/// A label in Silkscreen bold at `px`, as the original's chips, buttons and headings.
pub fn silk(x: f32, y: f32, s: &str, px: f32, rgb: u32) { font::draw(&SILK_BOLD, x, y, s, px, rgb, 1.) }
pub fn silk_w(s: &str, px: f32) -> f32 { font::width(&SILK_BOLD, s, px) }

// --- 8x8 pixel icons (the same bits as the original's ui.js) ------------------------------------------------------
fn bits(name: &str) -> &'static str {
    match name {
        "sword" | "fan" | "daggers" | "scythe" => ".......#......##.....##.#...##..##.##....###.....###....#..##...",
        "shield" | "shieldspike" => "################################.######..######...####.....##...",
        "heart" => ".##..##.########################.######...####.....##...........",
        "coin" => "..####...######.###..######.#######.#######..###.######...####..",
        "flame" | "fire" | "burst" | "totem" => "...#......##......###.#..####.#..######.#######.#######..#####..",
        "skull" => ".######.#########..##..##..##..#########.##..##..######..#.##.#.",
        "bolt" | "chain" => "....###....###....###....######....###....###....###.....#......",
        "boot" => "..###.....###.....###.....###.....####....######.#######.#######",
        "sun" | "lantern" => "#..##..#.#....#...####..#.####.##.####.#..####...#....#.#..##..#",
        "gem" | "rings" | "orb" => "...##.....####...######.################.######...####.....##...",
        "weak" => "##....##.##..##...####.....##...##....##.##..##...####.....##...",
        "hour" | "hourglass" => "########.#....#..######...####.....##.....#..#...#.##.#.########",
        "thorns" | "thorn" => "#..##..#.#.##.#...####..################..####...#.##.#.#..##..#",
        "star" => "...##......##...########.######...####...######..##..##.##....##",
        "drop" | "cloud" => "...#.......##.....###....#####...######..######..######...####..",
        "oil" | "barrel" => "..####.....##......##.....####...######..######..######...####..",
        "flake" | "crack" => "...##...#..##..#.#.##.#.################.#.##.#.#..##..#...##...",
        "stone" => "..####...######.########################.######..##..##.........",
        "wind" => ".....##.......########.........#################.......##.....##",
        "helm" | "hood" | "crown" => "..####...######.##################.##.####....####....##........",
        "pouch" | "wall" | "feather" => "..#..#.....##.....####...######.################.######...####..",
        "book" => ".######.##....####.##.####....####.##.####....##########.######.",
        "axe" => ".####....######..######..##.###....#.###......###......###.....##",
        "mace" | "hammer" => "..###....#####...#####....###......##......##......##......##...",
        "potion" => "...##.....##.....####...######..##..##..######..######...####...",
        "vine" => "...##.....#..#...#..#.....##....#.##.#.#..##..#...##.....##.....",
        "up" => "...##.....####...######.########..####....####....####....####..",
        _ => "...##.....####...######.################.######...####.....##...",
    }
}
pub fn icon(x: f32, y: f32, name: &str, rgb: u32, px: f32) {
    for (i, c) in bits(name).bytes().enumerate() { if c == b'#' { rect(x + (i % 8) as f32 * px, y + (i / 8) as f32 * px, px, px, rgb, 1.); } }
}
/// The icon an item is drawn with.
fn item_icon(it: &Item) -> &'static str { if it.u != NONE { UNIQUES[it.u as usize].art } else if it.kind != NONE { BASES[it.slot as usize][it.kind as usize].art } else { SLOTS[it.slot as usize].2 } }

/// `.panel`: background #17141f, a 3px #3a3350 border, a 3px ink ring, an inset dark line and a 6px drop shadow.
fn frame(x: f32, y: f32, w: f32, h: f32) { frame_c(x, y, w, h, EDGE) }
fn frame_c(x: f32, y: f32, w: f32, h: f32, edge: u32) {
    rect(x + 3., y + 3., w + 12., h + 12., 0x000000, 0.45);
    rect(x - 6., y - 6., w + 12., h + 12., INK, 1.);
    rect(x - 3., y - 3., w + 6., h + 6., edge, 1.);
    rect(x, y, w, h, 0x100e17, 1.);
    rect(x + 2., y + 2., w - 4., h - 4., PANEL, 1.);
}
/// `.btn`: gold with a light lip above and a dark one below; `.btn.stone` the same in grey-violet. Greyed when off.
#[allow(clippy::too_many_arguments)]
fn btn(x: f32, y: f32, w: f32, h: f32, label: &str, px: f32, on: bool, hot: bool, stone: bool) {
    let k = |c: u32| if !on { mul(gray(c), 0.6) } else if hot { mul(c, 1.12) } else { c };
    let (face, top, lip, ink) = if stone { (0x4a4460, 0x6a6286, 0x322d44, PALE) } else { (0xf2c14a, 0xffe39a, 0xb8862b, 0x2a1a06) };
    rect(x - 3., y - 3., w + 6., h + 6., INK, 1.);
    rect(x, y, w, h, k(face), 1.);
    rect(x, y, w, 3., k(top), 1.);
    rect(x, y + h - 4., w, 4., k(lip), 1.);
    let t = label.to_uppercase();
    silk(x + ((w - silk_w(&t, px)) / 2.).round(), y + ((h - 1. - px * 5. / 8.) / 2. - px * 3. / 8.).round(), &t, px, k(ink));
}
fn gray(c: u32) -> u32 { let l = (((c >> 16) & 255) * 3 + ((c >> 8) & 255) * 6 + (c & 255)) / 10; l << 16 | l << 8 | l }
/// Silkscreen with the original's hard text-shadow.
fn silk_s(x: f32, y: f32, s: &str, px: f32, rgb: u32, d: f32) { font::shadowed(&SILK_BOLD, x, y, s, px, rgb, d) }

// --- the immediate-mode windows -------------------------------------------------------------------------------
struct Ui<'a> { i: &'a RawInput, acts: Vec<Act>, over: bool, tip: Vec<(String, u32, f32)> }
impl Ui<'_> {
    fn inside(&self, x: f32, y: f32, w: f32, h: f32) -> bool { let i = self.i; i.x >= x && i.x < x + w && i.y >= y && i.y < y + h }
    fn tapped(&self, x: f32, y: f32, w: f32, h: f32) -> bool { self.i.tap != 0 && self.inside(x, y, w, h) }
    /// The original's `.panel` around the padding box (x, y, w, h): a 3-pixel edge, an ink ring, a stepped shadow.
    fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        frame(x, y, w, h);
        if self.inside(x - 3., y - 3., w + 6., h + 6.) { self.over = true; }
    }
    /// The original's `.btn`: gold, a dark lip below and a light one above, an ink ring; greyed when off.
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, on: bool) -> bool {
        let hot = on && self.inside(x, y, w, h);
        btn(x, y + if hot { -1. } else { 0. }, w, h, label, (15f32).min((w - 20.) / silk_w(&label.to_uppercase(), 1.)), on, hot, false);
        if self.inside(x, y, w, h) { self.over = true; }
        on && self.tapped(x, y, w, h)
    }
    fn tip(&mut self, s: &str, rgb: u32, size: f32) { self.tip.push((s.to_string(), rgb, size)); }
}
/// Write `s` within `width`, breaking at spaces. Returns the height used.
fn wrap_lines(s: &str, width: f32, size: f32) -> Vec<String> {
    let mut out = vec![];
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            if !line.is_empty() && tw(&line, size) + tw(" ", size) + tw(word, size) > width { out.push(core::mem::take(&mut line)); }
            if !line.is_empty() { line.push(' '); }
            line.push_str(word);
        }
        out.push(line);
    }
    out
}

pub fn draw(w: &World, i: &RawInput) -> Vec<Act> {
    let mut ui = Ui { i, acts: vec![], over: false, tip: vec![] };
    crate::scene::draw(w, i);
    if w.bare != 0 { return ui.acts; }
    overlay(w, i);
    if w.screen == TITLE { title(w, &mut ui); } else { hud(w, &mut ui); }
    match w.modal {
        M_PICK => pick_hero(w, &mut ui),
        M_OFFER => offer_window(w, &mut ui),
        M_PACK | M_SHOP => pack_window(w, &mut ui, w.modal == M_SHOP),
        M_SKILLS => skill_window(w, &mut ui),
        M_GATE => gate_window(w, &mut ui),
        M_DEAD => dead_window(&mut ui),
        M_CODEX => codex(&mut ui),
        M_KING => king_window(&mut ui),
        _ => if w.screen == PLAY { world_tip(w, &mut ui) },
    }
    toasts(w, i);
    if !ui.tip.is_empty() { draw_tip(&ui.tip, i); }
    if w.fade < 1. { rect(0., 0., i.w, i.h, 0x000000, 1. - w.fade); }
    // the world is under the pointer only where no window is
    unsafe { (*core::ptr::addr_of_mut!(UI_OVER)) = ui.over || w.modal != M_NONE; }
    ui.acts
}
static mut UI_OVER: bool = false;
/// Was the pointer over a window or the bar last frame?
pub fn over() -> bool { unsafe { *core::ptr::addr_of!(UI_OVER) } }

// --- words over the world --------------------------------------------------------------------------------------
fn overlay(w: &World, i: &RawInput) {
    let c = cam(w);
    let g = &w.g;
    if w.screen == PLAY {
        let (hx, hy) = (g.hero.x, g.hero.y);
        // names over what lies on the ground
        for d in g.drops() {
            if !d.item.is() || !seen(g, d.x, d.y) || ((d.x - hx) as f64).hypot((d.y - hy) as f64) > (SIGHT + 3.) as f64 { continue; }
            let (sx, sy) = c.project([d.x, crate::scene::height_at(&g.zone, d.x, d.y) + 0.55, d.y], i.w, i.h);
            // .droplabel: Silkscreen 12 on a dark plate, standing on the spot
            let name = d.item.name();
            let wd = silk_w(name, 12.) + 14.;
            let (x, y) = ((sx - wd / 2.).round(), (sy - 18.).round());
            rect(x - 2., y - 2., wd + 4., 22., INK, 1.);
            rect(x, y, wd, 18., 0x080810, 0.82);
            silk(x + 7., y + 2., name, 12., RARITY[d.item.rarity as usize].1);
        }
    }
    for f in w.floats.iter().filter(|f| f.t > 0.) {
        let rise = (1. - f.t) * 0.9;
        let (sx, sy) = c.project([f.x, crate::scene::height_at(&g.zone, f.x, f.y) + 1.1 + rise, f.y], i.w, i.h);
        let s = core::str::from_utf8(&f.text[..f.len as usize]).unwrap_or("");
        // .float: Silkscreen 24 (15 when small) with a thick black outline
        let px = if f.small != 0 { 15. } else { 24. };
        let d = if f.small != 0 { 2. } else { 3. };
        let (x, y) = ((sx - silk_w(s, px) / 2.).round(), (sy - px * 0.6).round());
        for (dx, dy) in [(d, d), (-2., 0.), (0., -2.), (2., 0.)] { silk(x + dx, y + dy, s, px, 0x000000); }
        silk(x, y, s, px, f.rgb);
    }
    if w.flash > 0. { rect(0., 0., i.w, i.h, 0x990d0d, w.flash); } // the original mixed the picture toward this red
}

// --- the title ---------------------------------------------------------------------------------------------------------
const SUB: &str = "The Gloom did not end at the throne. Take the lantern down through seven lands, break what holds each road, and wear what the dark drops.";
/// The title (#title): the land behind a dark vignette, the name in purple, a line, the gold button, a footer;
/// a flex column centred on the screen, laid out with the original's sizes.
fn title(w: &World, ui: &mut Ui) {
    let i = ui.i;
    // radial-gradient(ellipse at 50% 55%, 0.15 at the centre to 0.82 at 72%), in 16-pixel cells
    let (cx, cy, rx, ry) = (i.w * 0.5, i.h * 0.55, i.w * 0.5 * core::f32::consts::SQRT_2, i.h * 0.55 * core::f32::consts::SQRT_2);
    let cell = 16.;
    let mut y = 0.;
    while y < i.h {
        let mut x = 0.;
        while x < i.w {
            let t = (((x + cell / 2. - cx) / rx).powi(2) + ((y + cell / 2. - cy) / ry).powi(2)).sqrt();
            rect(x, y, cell, cell, 0x05070d, 0.15 + 0.67 * (t / 0.72).min(1.));
            x += cell;
        }
        y += cell;
    }
    let big = (i.w * 0.095).clamp(48., 132.);
    let sub_px = (i.w * 0.017).clamp(15., 22.);
    let sub = wrap_lines(SUB, (36.5 * sub_px).min(i.w - 40.), 2.);
    let sub_line = PIX17.line * sub_px / 17.;
    let (bpx, bh) = (22., 22. * SILK_BOLD.line / 8. + 34.);
    let total = 2. * big * 0.95 + 12. + 14. + sub.len() as f32 * sub_line + 18. + 12. + bh + 12. + 18. + 17.5;
    let mut y = ((i.h - total) / 2.).max(0.);
    // h1: two lines at line-height 0.95, the glyphs centred in each line box
    for word in ["LANTERN", "DELVE"] {
        let gy = y + (big * 0.95 - SILK_BOLD.line * big / 8.) / 2.;
        let x = (i.w - silk_w(word, big) - 0.02 * big * (word.len() as f32 - 1.)) / 2.;
        let spaced = |dx: f32, dy: f32, c: u32| { let mut px = x + dx; for ch in word.chars() { let s = ch.to_string(); silk(px, gy + dy, &s, big, c); px += silk_w(&s, big) + 0.02 * big; } };
        for (dx, dy, c) in [(0., -4., 0), (4., 0., 0), (-4., 0., 0), (8., 20., 0), (0., 12., 0x3a2266), (0., 6., 0x7a4ac0), (0., 0., 0xc9a0ff)] { spaced(dx, dy, c); }
        y += big * 0.95;
    }
    y += 12. + 14.;
    for l in &sub { font::shadowed(&PIX17, (i.w - tw(l, 2.)) / 2., y + (sub_line - PIX17.line) / 2., l, 17., PALE, 2.); y += sub_line; }
    y += 18. + 12.;
    if w.modal == M_NONE {
        let bw = (silk_w("NEW JOURNEY", bpx) + 68.).max(300.);
        let bx = ((i.w - bw) / 2.).round();
        let hot = ui.inside(bx, y, bw, bh);
        btn(bx, y + if hot { -1. } else { 0. }, bw, bh, "New Journey", bpx, true, hot, false);
        if hot { ui.over = true; }
        if ui.tapped(bx, y, bw, bh) { ui.acts.push(Act::NewGame); }
    }
    y += bh + 12. + 18.;
    let keys = "An autobattler action RPG · sister to Lanternmarch";
    font::shadowed(&PIX13, (i.w - tw(keys, 1.)) / 2., y + 1., keys, 13., DIM, 2.);
}
/// The hero's face: its model, drawn `w` by 5/4 of that and shown `s` times bigger (the original: 120, at 1.25).
fn portrait(x: f32, y: f32, w: u16, s: f32, cls: usize) {
    let p = crate::icon::pic(&format!("hero:{}", HEROES[cls].key), w, w / 4 * 5, 0x1a1626, 1.15, false);
    crate::icon::draw(p, x, y, s, 0, w, 1.);
}
/// Who goes down (.heroes): a card a hero, its face, name, elements, what it does, its life and its skills.
fn pick_hero(_w: &World, ui: &mut Ui) {
    let i = ui.i;
    let n = HEROES.len() as f32;
    let cw = ((i.w - 52. - 40. - (n - 1.) * 14.) / n).min(232.).floor();
    let pw = n * cw + (n - 1.) * 14. + 52.;
    let ph = (i.h - 16.).min(560.);
    let (x0, y0) = window(ui, pw, ph, "Who carries the lantern?", "");
    for (k, h) in HEROES.iter().enumerate() {
        let (x, y, chh) = (x0 + 26. + k as f32 * (cw + 14.), y0 + 64., ph - 64. - 24. - 38. - 14. - 6.);
        let hot = ui.inside(x, y, cw, chh);
        let y = y - if hot { 6. } else { 0. };
        frame_c(x + 3., y + 3., cw - 6., chh - 6., if hot { GOLD } else { EDGE });
        let mut yy = y + 3. + 10.;
        rect(x + (cw - 96.) / 2. - 3., yy - 3., 102., 126., INK, 1.);
        portrait(x + (cw - 96.) / 2., yy, 96, 1., k);
        yy += 120. + 10.;
        let name = h.name.to_uppercase();
        let px = (19f32).min((cw - 16.) / silk_w(&name, 1.));
        silk(x + (cw - silk_w(&name, px)) / 2., yy + 4., &name, px, GOLD);
        yy += 28.;
        let gems: Vec<(String, u32, &str)> = h.els.iter().map(|&e| { let el = ELEMENTS[e as usize]; (el.0.to_uppercase(), el.1, el.2) }).collect();
        let ew: f32 = gems.iter().map(|g| 30. + silk_w(&g.0, 13.) + 10.).sum::<f32>() - 10.;
        let mut ex = x + (cw - ew) / 2.;
        for (k2, (nm, c, _)) in gems.iter().enumerate() {
            elgem(ex, yy, h.els[k2]);
            silk(ex + 30., yy + 7., nm, 13., *c);
            ex += 30. + silk_w(nm, 13.) + 10.;
        }
        yy += 31.;
        let centre = |yy: &mut f32, s: &str, size: f32, rgb: u32| { for l in wrap_lines(s, cw - 20., size) { text(x + (cw - tw(&l, size)) / 2., *yy, &l, size, rgb); *yy += line_h(size); } };
        centre(&mut yy, h.blurb, SMALL, PALE);
        yy += 3.;
        let life = format!("{} life", h.life);
        let lw = 18. + tw(&life, 1.);
        icon(x + (cw - lw) / 2., yy + 1., "heart", 0xff5a4a, 2.);
        text(x + (cw - lw) / 2. + 18., yy, &life, 1., PALE);
        yy += line_h(1.) + 2.;
        centre(&mut yy, h.sig, 1., DIM);
        yy += 2.;
        let names: Vec<&str> = h.skills.iter().map(|&s| SKILLS[s].name).collect();
        centre(&mut yy, &names.join(", "), 1., 0xfff3cf);
        if ui.tapped(x, y, cw, chh) { ui.acts.push(Act::Pick(k as u8)); }
    }
    if foot(ui, x0, y0, pw, ph, "Back", true) { ui.acts.push(Act::Back); }
}

// --- the bar and the bits of the screen that are not the land ----------------------------------------------------
fn hud(w: &World, ui: &mut Ui) {
    let i = ui.i;
    let g = &w.g;
    let h = &g.hero;
    let d = &h.d;
    let who = &HEROES[h.cls as usize];
    // the top row (#hud): where you are, level, gold ... the buffs ... the pack, the book, the built-in player
    let chip_h = 36.;
    let mut x = 17.;
    let y = 15.;
    let l = &LANDS[g.zone_key as usize];
    let line = if g.zone.safe != 0 { "home".to_string() } else { format!("foes of level {}", g.zone.lvl) } + &if g.depth > 0 { format!(" · depth {}", g.depth + 1) } else { String::new() };
    let name = l.name.to_uppercase();
    let zw = 22. + 24. + 7. + silk_w(&name, 16.) + 7. + tw(&line, 1.);
    ui.panel(x, y, zw, chip_h);
    icon(x + 11., y + 6., "sun", 0xffd98a, 3.);
    silk(x + 42., y + 10., &name, 16., PALE);
    font::draw(&PIX13, x + 49. + silk_w(&name, 16.), y + 10., &line, 13., DIM, 1.);
    if ui.inside(x, y, zw, chip_h) { ui.tip("Where you are", PALE, BODY); ui.tip("Walk the road to the way on. A warden holds it.", DIM, SMALL); }
    x += zw + 16.;
    let chip = |ui: &mut Ui, x: f32, k: usize, ic: &str, col: u32, label: &str| -> f32 {
        let cw = 22. + 24. + if label.is_empty() { 0. } else { 7. + silk_w(label, 16.) };
        ui.panel(x, y, cw, chip_h);
        icon(x + 11., y + 6., ic, col, 3.);
        silk(x + 42., y + 10., label, 16., PALE);
        if ui.inside(x - 3., y - 3., cw + 6., chip_h + 6.) {
            let (a, b) = match k {
                0 => ("Level", "Kills teach you. Every level offers three cards: a skill, a rank or a perk. K shows what you have."),
                1 => ("Gold", "The quartermaster at the Keep takes it."),
                2 => ("Pack", "What you carry and wear. Click, or press I."),
                3 => ("Elements", "How Fire, Water, Oil, Frost and Storm react. L."),
                _ => ("The built-in player", "It walks for you, as a person would: B."),
            };
            ui.tip(a, PALE, BODY);
            ui.tip(b, DIM, SMALL);
        }
        if ui.tapped(x - 3., y - 3., cw + 6., chip_h + 6.) { ui.acts.push(match k { 0 => Act::Open(M_SKILLS), 1 | 2 => Act::Open(M_PACK), 3 => Act::Open(M_CODEX), _ => Act::ToggleBot }); }
        cw
    };
    x += chip(ui, x, 0, "star", 0xc08aff, &format!("LV {}", h.level)) + 16.;
    x += chip(ui, x, 1, "coin", 0xf2c14a, &format!("{}", h.gold)) + 16.;
    // the right end, laid out from the edge in
    let mut rx = i.w - 17.;
    for (k, ic, col, label) in [(4, "up", if w.bot != 0 { GOLD } else { 0x7a7488 }, if w.bot != 0 { "AUTO".to_string() } else { String::new() }), (3, "book", 0xc9a0ff, String::new()), (2, "pouch", 0x9ad0ff, format!("{}/{}", h.ninv, INV))] {
        let cw = 22. + 24. + if label.is_empty() { 0. } else { 7. + silk_w(&label, 16.) };
        rx -= cw;
        chip(ui, rx, k, ic, col, &label);
        rx -= 16.;
    }
    // buffs and marks (.st), between the two ends
    let mut bx = x + 2.;
    let mut st = |ui: &mut Ui, ic: &str, col: u32, n: f32, name: &str, txt: &str| {
        let s = format!("{}", n.ceil());
        let sw = 3. + 16. + 2. + silk_w(&s, 13.) + 5.;
        rect(bx - 2., y + 8., sw + 4., 24., INK, 1.);
        rect(bx, y + 10., sw, 20., 0x14121c, 1.);
        icon(bx + 3., y + 12., ic, col, 2.);
        silk(bx + 21., y + 14., &s, 13., col);
        if ui.inside(bx, y + 10., sw, 20.) { ui.tip(name, col, BODY); ui.tip(txt, DIM, SMALL); }
        bx += sw + 10.;
    };
    for k in 0..3 { if h.buffs[B_ATK + k] > 0. { let s = SHRINES[k]; st(ui, s.3, s.1, h.buffs[B_ATK + k], s.0, s.2); } }
    for (b, id) in [(B_AEGIS, AEGIS), (B_VENOM, VENOM), (B_STORM, THUNDERHEAD)] { if h.buffs[b] > 0. { let s = &SKILLS[id]; st(ui, ELEMENTS[s.el as usize].2, ELEMENTS[s.el as usize].1, h.buffs[b], s.name, s.text); } }
    if h.buffs[B_HASTE] > 0. { st(ui, "boot", 0xe4ecff, h.buffs[B_HASTE], "Haste", "You run faster."); }
    for k in [BURN, POISON, CHILL, WET, OILED, WEAK] { let n = h.st.of(k); if n > 0. { let mk = MARKS[k as usize]; st(ui, mk.3, mk.2, n, mk.0, mk.1); } }
    // how to play (#hint), bottom left, where there is room
    if i.w > 900. {
        let mut yy = i.h - 10.;
        let lines = wrap_lines(HINT, 30. * tw("0", 1.), 1.);
        yy -= lines.len() as f32 * 16.;
        for l in &lines { font::shadowed(&PIX13, 16., yy, l, 13., DIM, 2.); yy += 16.; }
    }
    // the bar along the bottom (#bar): the life orb, then the experience over six slots
    let n = 6.;
    let (sw, gap) = (64., 10.);
    let mid = n * sw + (n - 1.) * gap + 32.;
    let lx = ((i.w - (96. + 18. + mid)) / 2.).round();
    let bottom = i.h - 14.;
    let (ly, lw) = (bottom - 96., 96.);
    rect(lx - 10., ly - 10., lw + 20., lw + 20., INK, 1.);
    rect(lx - 7., ly - 7., lw + 14., lw + 14., EDGE, 1.);
    rect(lx - 4., ly - 4., lw + 8., lw + 8., INK, 1.);
    rect(lx, ly, lw, lw, 0x0d0b14, 1.);
    let f = (h.life / d.life).clamp(0., 1.);
    let fh = (lw * f).round();
    if fh > 0. {
        rect(lx, ly + lw - fh, lw, fh, 0xc8382e, 1.);
        rect(lx + lw - 10., ly + lw - fh, 10., fh, 0x8a2420, 1.);
        rect(lx, ly + lw - fh, lw, fh.min(6.), 0xf07a66, 1.);
    }
    let lt = format!("{}/{}", h.life.ceil(), d.life);
    let tx = lx + (lw - silk_w(&lt, 13.)) / 2.;
    for (dx, dy) in [(-1., 0.), (1., 0.), (2., 2.)] { silk(tx + dx, ly + 38. + dy, &lt, 13., 0x000000); }
    silk(tx, ly + 38., &lt, 13., PALE);
    if ui.inside(lx, ly, lw, lw) { ui.over = true; ui.tip("Life", PALE, BODY); ui.tip("At nothing, you wake at the Keep. Q drinks a red draught.", DIM, SMALL); }
    let x0 = lx + 96. + 18.;
    let y0 = bottom - sw;
    let sx = |k: f32| x0 + k * (sw + gap) + if k >= 1. { 16. } else { 0. } + if k >= 5. { 16. } else { 0. };
    let slot = |ui: &mut Ui, k: f32, ic: &str, col: u32, bg: u32, off: bool, cd: f32, label: &str, key_: &str| -> bool {
        let x = sx(k);
        ui.panel(x + 3., y0 + 3., sw - 6., sw - 6.);
        rect(x + 3., y0 + 3., sw - 6., sw - 6., 0x14121c, 1.);
        let (name, _) = art_of(ic, col);
        if !crate::icon::cover(&name, x + 3., y0 + 3., sw - 6., bg, off) { icon(x + 16., y0 + 18., ic, if off { mul(col, 0.35) } else { col }, 4.); }
        if cd > 0. { let ch = ((sw - 6.) * cd.min(1.)).round(); rect(x + 3., y0 + sw - 3. - ch, sw - 6., ch, 0x080810, 0.78); }
        for (dx, dy) in [(-1., 0.), (1., 1.)] { silk(x + 6. + dx, y0 + 4. + dy, key_, 11., 0x000000); }
        silk(x + 6., y0 + 4., key_, 11., 0xf2c14a);
        let lx = x + sw - 7. - silk_w(label, 15.);
        for (dx, dy) in [(-1., 0.), (2., 2.)] { silk(lx + dx, y0 + sw - 22. + dy, label, 15., 0x000000); }
        silk(lx, y0 + sw - 22., label, 15., PALE);
        ui.inside(x, y0, sw, sw)
    };
    let b = who.basic;
    let wi = if h.eq[0].is() { item_icon(&h.eq[0]) } else { "sword" };
    if slot(ui, 0., wi, PALE, 0x1d1a14, false, 0., "", "AUTO") {
        ui.tip("Strike", PALE, BODY);
        ui.tip(who.sig, DIM, SMALL);
        let reach = if b.shot > 0. { format!("Strikes the nearest foe by itself, {} tiles off.", b.range) } else { "Strikes the nearest foe by itself, and everything around you.".into() };
        ui.tip(&reach, DIM, SMALL);
    }
    for (k, &id) in who.skills.iter().enumerate() {
        let s = &SKILLS[id];
        let rank = rank_of(g, id);
        let cd = h.cds[k].max(0.);
        let label = if rank > 0 { if cd > 0.95 { format!("{}", cd.ceil()) } else { String::new() } } else { format!("L{}", s.at) };
        let shade = if rank > 0 { (cd / s.cd).min(1.) } else { 1. };
        if slot(ui, 1. + k as f32, s.art, ELEMENTS[s.el as usize].1, 0x14121c, rank == 0 || g.zone.safe != 0, shade, &label, "AUTO") { skill_tip(ui, g, id); }
    }
    let pl = format!("{}", h.potions);
    if slot(ui, 5., "potion", POTION.1, 0x14121c, h.potions == 0, h.pcd.max(0.) / 1.5, &pl, "Q") {
        ui.tip(POTION.0, POTION.1, BODY);
        ui.tip(POTION.2, DIM, SMALL);
        ui.tip(&format!("You carry {} of {}.", h.potions, POTION_MAX), DIM, SMALL);
    }
    if ui.tapped(sx(5.), y0, sw, sw) { ui.acts.push(Act::Drink); }
    // experience (#xp), nine pixels over the slots
    let xy = y0 - 9. - 8.;
    rect(x0 - 3., xy - 3., mid + 6., 14., INK, 1.);
    rect(x0, xy, mid, 8., 0x0d0b14, 1.);
    rect(x0, xy, (mid * (h.xp as f32 / xp_to_next(h.level)).min(1.)).round(), 8., 0xc08aff, 1.);
    // the minimap and the foe being fought
    minimap(w, ui);
    target_bar(w, ui);
}
fn skill_tip(ui: &mut Ui, g: &Game, id: usize) {
    let s = &SKILLS[id];
    let rank = rank_of(g, id);
    let e = ELEMENTS[s.el as usize];
    ui.tip(s.name, e.1, BODY);
    ui.tip(&format!("{} - {} - casts itself", e.0, if rank > 0 { format!("rank {rank}") } else { format!("learned at level {}", s.at) }), DIM, SMALL);
    ui.tip(s.text, PALE, SMALL);
    let pct = if s.dmg > 0. { format!(" - {}% of your weapon", (s.dmg * (1. + 0.15 * (rank.max(1) as f32 - 1.)) * 100.).round()) } else { String::new() };
    ui.tip(&format!("every {}s{pct}", s.cd), DIM, SMALL);
}
const HINT: &str = "You fight by yourself: just move and dodge. Hold the left button or W A S D to walk. 1 to 3: take a card. Q: a draught. I: pack. K: skills. T: the lantern's road home and back.";
const MARKC: [(u8, u32); 7] = [(O_KEEP, 0xf2c14a), (O_MERCHANT, 0xffb45a), (O_GATE, 0x7fe8ff), (O_EXIT, 0xc08aff), (O_CHEST, 0xffe9a0), (O_STONE, 0xff8a5a), (O_SPRING, 0x9fd8ff)];
fn minimap(w: &World, ui: &mut Ui) {
    let g = &w.g;
    let z = &g.zone;
    let look = &LOOKS[LAND_LOOK[z.key as usize]];
    let (mw, mh) = (174., 174.);
    let (px, py) = (mw / z.w as f32, mh / z.h as f32);
    let (x0, y0) = (ui.i.w - 14. - 3. - 5. - mw, 64. + 3. + 5.);
    ui.panel(x0 - 5., y0 - 5., mw + 10., mh + 10.);
    rect(x0, y0, mw, mh, 0x0b0a12, 1.);
    let col = |t: u8| match t { WATERT => look.water[1], ROCK => look.ground[4][2], ROAD => look.ground[1][1], TREES => mul(look.map, 0.7), _ => look.map };
    for y in 0..z.h() {
        let mut x = 0;
        while x < z.w() {
            let i = z.idx(x, y);
            if z.seen[i] == 0 { x += 1; continue; }
            let c = col(z.ty[i]);
            let mut e = x + 1;
            while e < z.w() && z.seen[z.idx(e, y)] != 0 && col(z.ty[z.idx(e, y)]) == c { e += 1; }
            rect((x0 + x as f32 * px).round(), (y0 + y as f32 * py).round(), (x0 + e as f32 * px).round() - (x0 + x as f32 * px).round(), (y0 + (y + 1) as f32 * py).round() - (y0 + y as f32 * py).round(), c, 1.);
            x = e;
        }
    }
    for o in z.objects() {
        if z.seen[z.idx(o.x as i32, o.y as i32)] == 0 || o.used != 0 { continue; }
        if let Some(&(_, c)) = MARKC.iter().find(|m| m.0 == o.kind) { rect(x0 + o.x as f32 * px, y0 + o.y as f32 * py, px.ceil(), py.ceil(), c, 1.); }
    }
    for m in g.mobs().filter(|m| (m.boss != 0 || m.champ != NONE) && seen(g, m.x, m.y)) { rect(x0 + m.x.floor() * px, y0 + m.y.floor() * py, px.ceil(), py.ceil(), if m.boss != 0 { 0xff2a3a } else { 0xffd24a }, 1.); }
    let blink = (w.time * 3.) as i64 % 2 == 0;
    rect(x0 + g.hero.x.floor() * px, y0 + g.hero.y.floor() * py, px.ceil(), py.ceil(), if blink { 0xffffff } else { 0xffb060 }, 1.);
}
fn target_bar(w: &World, ui: &mut Ui) {
    let g = &w.g;
    let (hx, hy) = (g.hero.x, g.hero.y);
    let near = |m: &&Mob| ((m.x - hx) as f64).hypot((m.y - hy) as f64) < 13.;
    let hover = if w.modal == M_NONE && !over() && ui.i.down == 0 { under(w, ui.i.x, ui.i.y, ui.i.w, ui.i.h).0.map(|i| &g.mobs[i]) } else { None };
    let m = hover.or_else(|| g.mobs().filter(near).find(|m| m.id == w.last_hit)).or_else(|| if g.boss_id != 0 { g.mobs().filter(near).find(|m| m.id == g.boss_id && m.awake != 0) } else { None });
    let Some(m) = m else { return };
    let def = m.def();
    // #target: the name in Silkscreen, its level, a 16-pixel bar of life, then its marks and what it is weak to
    let name = if m.champ != NONE { format!("{} {}", CHAMPS[m.champ as usize].0, def.name) } else { def.name.to_string() }.to_uppercase();
    let lvl = format!("level {}", m.lvl);
    let nc = if m.boss != 0 { 0xff8a70 } else if m.champ != NONE { 0xffd24a } else { PALE };
    let mut parts: Vec<(String, u32)> = vec![];
    if def.weak != NONE { let e = ELEMENTS[def.weak as usize]; parts.push((format!("weak to {}", e.0), e.1)); }
    if def.resist != NONE { parts.push((format!("shrugs off {}", ELEMENTS[def.resist as usize].0), DIM)); }
    if m.champ != NONE { parts.push((CHAMPS[m.champ as usize].1.to_string(), 0xffd24a)); }
    let marks: Vec<u8> = [BURN, POISON, CHILL, WET, OILED, FROZEN, WEAK].into_iter().filter(|&k| m.st.of(k) > 0.).collect();
    let aff: Vec<(String, u32)> = parts.iter().enumerate().flat_map(|(k, p)| { let mut v = vec![]; if k > 0 { v.push((" · ".to_string(), DIM)); } v.push(p.clone()); v }).collect();
    let aw = marks.len() as f32 * 26. + aff.iter().map(|a| tw(&a.0, 1.)).sum::<f32>();
    let nw = silk_w(&name, 15.) + 6. + tw(&lvl, 1.);
    let bw = (300f32).max(nw.max(aw)) + 24.;
    let x0 = ((ui.i.w - bw) / 2.).round();
    let y0 = 62. + 3.;
    let bh = if aff.is_empty() && marks.is_empty() { 50. } else { 68. };
    ui.panel(x0, y0, bw, bh);
    let nx = x0 + (bw - nw) / 2.;
    silk(nx, y0 + 7., &name, 15., nc);
    font::draw(&PIX13, nx + silk_w(&name, 15.) + 6., y0 + 5., &lvl, 13., DIM, 1.);
    let (hx, hy, hw) = (x0 + 12., y0 + 27., bw - 24.);
    rect(hx - 2., hy - 2., hw + 4., 20., INK, 1.);
    rect(hx, hy, hw, 16., 0x0d0b14, 1.);
    let fw = (hw * (m.hp / m.max_hp).clamp(0., 1.)).round();
    if fw > 0. {
        rect(hx, hy, fw, 16., 0xc8382e, 1.);
        rect(hx, hy + 11., fw, 5., 0x8a2420, 1.);
        rect(hx, hy, fw, 3., 0xf07a66, 1.);
    }
    let hp = format!("{}/{}", m.hp.ceil(), m.max_hp);
    let tx = (hx + (hw - silk_w(&hp, 11.)) / 2.).round();
    silk(tx + 1., hy + 4., &hp, 11., 0x000000);
    silk(tx, hy + 3., &hp, 11., PALE);
    let mut x = x0 + (bw - aw) / 2.;
    let ay = y0 + 49.;
    for k in marks {
        let mk = MARKS[k as usize];
        rect(x - 2., ay - 2., 24., 20., INK, 1.);
        rect(x, ay, 20., 16., 0x14121c, 1.);
        icon(x + 2., ay, mk.3, mk.2, 2.);
        x += 26.;
    }
    for (s, c) in aff { text(x, ay + 2., &s, 1., c); x += tw(&s, 1.); }
}
/// The toasts (.toast: a panel, Silkscreen 15, 150 pixels down) and the banner (Silkscreen 50 in gold, 28% down).
fn toasts(w: &World, i: &RawInput) {
    let mut y = 150.;
    for t in w.toasts.iter().filter(|t| t.t > 0.) {
        let s = t.text().to_uppercase();
        let a = t.t.min(1.);
        let (wd, h) = (silk_w(&s, 15.) + 32., 35.);
        let x = ((i.w - wd) / 2.).round();
        rect(x - 6., y - 6., wd + 12., h + 12., INK, a);
        rect(x - 3., y - 3., wd + 6., h + 6., EDGE, a);
        rect(x, y, wd, h, PANEL, a);
        font::draw(&SILK_BOLD, x + 16., y + 8., &s, 15., t.rgb, a);
        y += h + 6. + 8.;
    }
    if w.banner.t > 0. {
        let s = w.banner.text().to_uppercase();
        let px = (50f32).min((i.w - 40.) / silk_w(&s, 1.));
        let a = w.banner.t.min(0.3) / 0.3;
        let (x, y) = (((i.w - silk_w(&s, px)) / 2.).round(), (i.h * 0.28).round());
        for (dx, dy) in [(5., 5.), (-3., 0.), (3., 0.), (0., -3.)] { font::draw(&SILK_BOLD, x + dx, y + dy, &s, px, 0x000000, a); }
        font::draw(&SILK_BOLD, x, y, &s, px, w.banner.rgb, a);
    }
}
fn world_tip(w: &World, ui: &mut Ui) {
    if over() || ui.i.down != 0 { return; }
    let (_, obj, _) = under(w, ui.i.x, ui.i.y, ui.i.w, ui.i.h);
    let Some(oi) = obj else { return };
    let g = &w.g;
    let o = &g.zone.objects[oi];
    let sealed = is_sealed(g);
    let title = match o.kind { O_STONE => SHRINES[o.stat as usize].0.to_string(), O_EXIT => if sealed { "The way on, sealed".into() } else { format!("To {}", LANDS[o.to as usize].name) }, _ => KINDS[o.kind as usize].0.to_string() };
    let body = if o.used != 0 { "Spent.".to_string() } else if o.kind == O_STONE { SHRINES[o.stat as usize].2.to_string() } else if o.kind == O_EXIT && sealed { format!("{} holds it.", FOES[g.zone.boss_key as usize].name) } else { KINDS[o.kind as usize].1.to_string() };
    ui.tip(&title, PALE, BODY);
    ui.tip(&body, DIM, SMALL);
}
/// The tooltip (#tip): a panel at most 300 wide; a heading line (BODY) in Silkscreen 14, the rest in Pixelify.
fn draw_tip(lines: &[(String, u32, f32)], i: &RawInput) {
    let width = 300. - 22. - 6.;
    let mut rows: Vec<(String, u32, bool, f32)> = vec![];
    for (s, c, z) in lines {
        let head = *z >= BODY;
        if head { rows.push((s.to_uppercase(), *c, true, 17.)); } else { for l in wrap_lines(s, width, SMALL) { rows.push((l, *c, false, line_h(SMALL))); } }
    }
    let wd = rows.iter().map(|(s, _, h, _)| if *h { silk_w(s, 14.) } else { tw(s, SMALL) }).fold(0., f32::max).min(width) + 22.;
    let ht: f32 = rows.iter().map(|r| r.3).sum::<f32>() + 14.;
    let x = (i.x + 18.).min(i.w - wd - 8.).max(8.);
    let y = (i.y + 18.).min(i.h - ht - 8.).max(8.);
    frame(x, y, wd, ht);
    let mut yy = y + 7.;
    for (s, c, head, lh) in &rows {
        if *head { silk(x + 11., yy + 3., s, 14., *c); } else { text(x + 11., yy, s, SMALL, *c); }
        yy += lh;
    }
}

// --- windows: cards, pack, skills, waygate, death, the book ----------------------------------------------------------
/// A window (#modal): the world dimmed behind, a panel in the middle, the title in gold over a line of words.
fn window(ui: &mut Ui, pw: f32, ph: f32, title: &str, sub: &str) -> (f32, f32) {
    let i = ui.i;
    rect(0., 0., i.w, i.h, 0x04040a, 0.72);
    let (x0, y0) = (((i.w - pw) / 2.).round(), ((i.h - ph) / 2.).round());
    ui.panel(x0, y0, pw, ph);
    let t = title.to_uppercase();
    silk_s(x0 + (pw - silk_w(&t, 26.)) / 2., y0 + 20., &t, 26., GOLD, 3.);
    if !sub.is_empty() {
        let lines = wrap_lines(sub, (pw - 60.).min(58. * tw("0", 2.)), 2.);
        for (k, l) in lines.iter().enumerate() { font::draw(&PIX17, x0 + (pw - tw(l, 2.)) / 2., y0 + 54. + k as f32 * 21., l, 17., PALE, 1.); }
    }
    (x0, y0)
}
/// The window's row of one button (#modal .row), centred at the bottom of the panel.
fn foot(ui: &mut Ui, x0: f32, y0: f32, pw: f32, ph: f32, label: &str, stone: bool) -> bool {
    let (w, h) = (silk_w(&label.to_uppercase(), 15.) + 32., 38.);
    let (x, y) = ((x0 + (pw - w) / 2.).round(), y0 + ph - 24. - h);
    let hot = ui.inside(x, y, w, h);
    btn(x, y + if hot { -1. } else { 0. }, w, h, label, 15., true, hot, stone);
    hot && ui.i.tap != 0
}
fn item_tip(ui: &mut Ui, it: &Item, worn: Option<Option<&Item>>, note: &str) {
    let (rname, color) = RARITY[it.rarity as usize];
    ui.tip(it.name(), color, BODY);
    ui.tip(&format!("{}{} - level {}", if rname.is_empty() { String::new() } else { format!("{rname} ") }, it.kind_name(), it.ilvl), DIM, SMALL);
    if it.weapon() { ui.tip(&format!("{} to {} damage - {} blows a second", it.dmg[0], it.dmg[1], it.aps), PALE, SMALL); }
    for (k, v) in it.base() { ui.tip(&STAT_TEXT[k].replace("{n}", &fmt_n(v)), PALE, SMALL); }
    if it.el != NONE { let e = ELEMENTS[it.el as usize]; ui.tip(&format!("{} - +15% {} damage. {}", e.0, e.0, WEAPON_EL[it.el as usize].1), e.1, SMALL); }
    for (k, v) in it.stats() { ui.tip(&STAT_TEXT[k].replace("{n}", &fmt_n(v)), BLUE, SMALL); }
    if it.u != NONE { ui.tip(UNIQUES[it.u as usize].text, 0xff9a3a, SMALL); }
    if let Some(worn) = worn {
        match worn {
            Some(o) => { let d = item_score(it) - item_score(o); ui.tip(&format!("{} than your {}", if d > 0. { "Better" } else { "No better" }, o.name()), if d > 0. { GREEN } else { RED }, SMALL); }
            None => ui.tip("Nothing worn there yet", GREEN, SMALL),
        }
    }
    if !note.is_empty() { ui.tip(note, DIM, SMALL); }
}
fn fmt_n(v: f32) -> String { if (v - v.round()).abs() < 1e-4 { format!("{}", v.round()) } else { format!("{:.1}", v) } }
/// The worst worn in a slot, when every place of it is taken.
fn worst_worn(h: &HeroS, slot: u8) -> Option<&Item> {
    let keys = keys_for(slot);
    if keys.iter().all(|&k| h.eq[k].is()) { keys.iter().map(|&k| &h.eq[k]).min_by(|a, b| item_score(a).partial_cmp(&item_score(b)).unwrap()) } else { None }
}
/// The model a picture is drawn from (`i:<art>`, the draught by its colour), and the backdrop it sits on.
fn art_of(ic: &str, col: u32) -> (String, u32) {
    if ic == "potion" { (format!("i:potion:{col}"), 0x14121c) } else { (format!("i:{ic}"), 0x1d1a14) }
}
/// `.panel.item`, 54 square with its border: the edge in the rarity's colour, a green notch when it is better.
fn item_box(_ui: &mut Ui, x: f32, y: f32, it: &Item, better: bool) {
    let c = RARITY[it.rarity as usize].1;
    frame_c(x + 3., y + 3., 48., 48., if it.rarity == PLAIN { EDGE } else { c });
    if !crate::icon::cover(&format!("i:{}", item_icon(it)), x + 3., y + 3., 48., 0x1d1a14, false) { icon(x + 11., y + 11., item_icon(it), c, 4.); }
    if better { for r in 0..6 { rect(x + 49. - 6. - r as f32, y + 2. + 3. + r as f32, 2. * r as f32 + 1., 1., GREEN, 1.); } }
    if it.plus > 0 { silk(x + 6., y + 40., &format!("+{}", it.plus), 11., GOLD); }
}
/// An empty `.panel.item` (at 0.6 opacity), with what goes there drawn faint.
fn empty_box(x: f32, y: f32, ic: Option<&str>) {
    frame(x + 3., y + 3., 48., 48.);
    if let Some(ic) = ic { icon(x + 11., y + 11., ic, 0x5a5272, 4.); }
    rect(x - 3., y - 3., 60., 60., INK, 0.4);
}
fn offer_window(w: &World, ui: &mut Ui) {
    let g = &w.g;
    let h = &g.hero;
    if h.noffers == 0 { return; }
    let o = &h.offers[0];
    let title = if o.kind == K_LEVEL { if h.noffers > 1 { format!("Level {} · {} choices waiting", h.level, h.noffers) } else { format!("Level {}", h.level) } } else if o.from != NONE { format!("{} leaves a hoard", FOES[o.from as usize].name) } else { "A chest".into() };
    let skills = HEROES[h.cls as usize].skills;
    let cards: Vec<(&str, u32, String, u32, String, String)> = (0..o.n as usize).map(|k| {
        let c = &o.cards[k];
        match c.t {
            C_LEARN | C_RANK => {
                let s = &SKILLS[skills[c.id as usize]];
                let e = ELEMENTS[s.el as usize];
                (s.art, e.1, s.name.to_string(), e.1, if c.t == C_LEARN { "New skill".to_string() } else { format!("Rank {}: 15% harder", h.ranks[c.id as usize] + 1) }, s.text.to_string())
            }
            C_PERK => { let p = &PERKS[c.id as usize]; (p.art, GOLD, p.name.to_string(), GOLD, format!("Perk {} of {}", h.perks[c.id as usize] + 1, p.max), p.text.to_string()) }
            C_ITEM => { let it = &c.item; (item_icon(it), RARITY[it.rarity as usize].1, it.name().to_string(), RARITY[it.rarity as usize].1, format!("Wear it: {}", SLOTS[it.slot as usize].0), "What it replaces goes to your pack.".to_string()) }
            _ => { let it = &h.eq[c.id as usize]; (item_icon(it), 0xff9a3a, format!("Forge your {}", it.name()), 0xff9a3a, format!("+{}", it.plus + 1), "Everything it gives, a fifth more.".to_string()) }
        }
    }).collect();
    // .cards: one row (.opt) a card, its picture on the left, its name, what it is and what it does on the right; the
    // window grows with the longest line up to 94% of the screen, and longer words wrap
    let widest = cards.iter().map(|c| silk_w(&c.2.to_uppercase(), 14.).max(tw(&c.4, SMALL)).max(tw(&c.5, 1.))).fold(0., f32::max);
    let rw = (silk_w(&title.to_uppercase(), 26.)).max(508.).max(64. + widest + 30.).min(ui.i.w * 0.94 - 58.).round();
    let smalls: Vec<Vec<String>> = cards.iter().map(|c| wrap_lines(&c.5, rw - 64. - 30., 1.)).collect();
    let rows: Vec<f32> = smalls.iter().map(|l| 70. + (l.len().max(1) as f32 - 1.) * line_h(1.)).collect();
    let gap = 12.;
    let ph = 96. + rows.iter().sum::<f32>() + (rows.len().max(1) as f32 - 1.) * gap + 24.;
    let (x0, y0) = window(ui, rw + 52., ph, &title, "Choose one.");
    if o.drawn == 0 { return; }
    let mut y = y0 + 96.;
    for (k, ((ic, icol, name, ncol, line, _), small)) in cards.iter().zip(&smalls).enumerate() {
        let c = &o.cards[k];
        let rh = rows[k];
        let hot = ui.inside(x0 + 26., y, rw, rh);
        let x = x0 + 26. + if hot { 4. } else { 0. };
        rect(x - 3., y - 3., rw + 6., rh + 6., INK, 1.);
        rect(x, y, rw, rh, if hot { GOLD } else { EDGE }, 1.);
        rect(x + 2., y + 2., rw - 4., rh - 4., if hot { 0x2c2740 } else { 0x221e2e }, 1.);
        let iy = y + (rh - 40.) / 2.;
        rect(x + 12., iy, 40., 40., INK, 1.);
        let (an, abg) = art_of(ic, *icol);
        if !crate::icon::cover(&an, x + 12., iy, 40., if c.t == C_ITEM || c.t == C_FORGE { abg } else { 0x14121c }, false) { icon(x + 16., iy + 4., ic, *icol, 4.); }
        silk(x + rw - 9. - silk_w(&format!("{}", k + 1), 12.), y + 7., &format!("{}", k + 1), 12., 0xf2c14a);
        silk(x + 64., y + 10., &name.to_uppercase(), 14., *ncol);
        font::draw(&PIX15, x + 64., y + 27., line, 15., PALE, 1.);
        for (j, l) in small.iter().enumerate() { font::draw(&PIX13, x + 64., y + 46. + j as f32 * line_h(1.), l, 13., DIM, 1.); }
        if hot {
            if c.t == C_ITEM { item_tip(ui, &c.item, Some(worst_worn(h, c.item.slot)), ""); }
            if c.t == C_FORGE { item_tip(ui, &h.eq[c.id as usize], None, "Forging makes all of this a fifth more."); }
        }
        if ui.tapped(x0 + 26., y, rw, rh) { ui.acts.push(Act::Choose(k)); }
        y += rh + gap;
    }
}
/// The pack (.sheet2): the face, its level and what is worn on the left; the facts, the hint and the 8 by 3 grid.
fn pack_window(w: &World, ui: &mut Ui, shop: bool) {
    let g = &w.g;
    let h = &g.hero;
    let d = &h.d;
    let (pw, ph) = (774. + 52., if shop { 506. } else { 464. });
    let (x0, y0) = window(ui, pw, ph, if shop { "Quartermaster" } else { HEROES[h.cls as usize].name }, "");
    let top = y0 + 61.;
    // the face, and what is worn
    let (fx0, fw) = (x0 + 26., 246.);
    rect(fx0 + 48. - 3., top - 3., 156., 194., INK, 1.);
    portrait(fx0 + 48., top, 120, 1.25, h.cls as usize);
    let lv = format!("LEVEL {}", h.level);
    silk(fx0 + (fw - silk_w(&lv, 17.)) / 2., top + 188. + 8. + 4., &lv, 17., GOLD);
    let shift = key(K_SHIFT);
    for k in slot_keys() {
        let (x, y) = (fx0 + (k % 4) as f32 * 64., top + 233. + (k / 4) as f32 * 64.);
        let it = &h.eq[k];
        if it.is() {
            item_box(ui, x, y, it, false);
            if ui.inside(x, y, 54., 54.) { item_tip(ui, it, None, if shop { "" } else { "Click to take it off." }); }
            if !shop && ui.tapped(x, y, 54., 54.) { ui.acts.push(Act::Unequip(k)); }
        } else {
            empty_box(x, y, Some(SLOTS[WORN_SLOT[k] as usize].2));
            if ui.inside(x, y, 54., 54.) { ui.tip(SLOTS[WORN_SLOT[k] as usize].0, PALE, BODY); ui.tip("Nothing worn here.", DIM, SMALL); }
        }
    }
    // the facts (.facts: label, value, label, value)
    let bx = fx0 + fw + 26.;
    let facts = [("Damage", format!("{} to {}", d.dmg[0], d.dmg[1])), ("Blows a second", format!("{:.2}", d.aps)), ("Life", format!("{}/{}", h.life.ceil(), d.life)), ("Skills sooner", format!("{}%", d.s[CDPCT].round())),
        ("Armour", format!("{}", d.s[ARMOR].round())), ("Double blows", format!("{}%", d.s[CRIT].round())), ("Gold", format!("{}", h.gold)), ("Foes slain", format!("{}", h.kills))];
    let c1 = facts.iter().step_by(2).map(|f| tw(f.0, SMALL)).fold(0., f32::max);
    let c3 = facts.iter().skip(1).step_by(2).map(|f| tw(f.0, SMALL)).fold(0., f32::max);
    let fr = (502. - c1 - c3 - 3. * 14.) / 2.;
    for (n, (k, v)) in facts.iter().enumerate() {
        let x = bx + if n % 2 == 1 { c1 + fr + 28. } else { 0. };
        let y = top + (n / 2) as f32 * 23.75;
        text(x, y + 3., k, SMALL, PALE);
        silk(x + if n % 2 == 1 { c3 } else { c1 } + 14., y + 1., &v.to_uppercase(), 13., 0xfff3cf);
    }
    let mut gy = top + 4. * 23.75 + 6.;
    if shop {
        let pp = potion_price(g);
        let gp = gamble_price(g);
        let b1 = format!("{} · {pp} gold ({}/{})", POTION.0, h.potions, POTION_MAX);
        let b2 = format!("Something from the crate · {gp} gold");
        let w1 = silk_w(&b1.to_uppercase(), 12.) + 20.;
        if ui.button(bx, gy + 3., w1, 32., &b1, h.gold >= pp && h.potions < POTION_MAX) { ui.acts.push(Act::Buy); }
        if ui.button(bx + w1 + 14., gy + 3., silk_w(&b2.to_uppercase(), 12.) + 20., 32., &b2, h.gold >= gp && (h.ninv as usize) < INV) { ui.acts.push(Act::Gamble); }
        gy += 44.;
    }
    let hint = if shop { "Click something in your pack to sell it." } else { "Click to wear or take off. Shift and click to drop." };
    font::draw(&PIX13, bx + 13., gy, hint, 13., DIM, 1.);
    gy += 27.;
    // the pack (.grid: 8 across)
    for n in 0..INV {
        let (x, y) = (bx + (n % 8) as f32 * 64., gy + (n / 8) as f32 * 64.);
        if n >= h.ninv as usize { empty_box(x, y, None); continue; }
        let it = &h.inv[n];
        let worn = worst_worn(h, it.slot);
        let better = item_score(it) > worn.map_or(0., item_score);
        item_box(ui, x, y, it, better);
        if ui.inside(x, y, 54., 54.) { let note = if shop { format!("Sell for {} gold.", sell_price(it)) } else { "Click to wear it.".into() }; item_tip(ui, it, Some(worn), &note); }
        if ui.tapped(x, y, 54., 54.) { ui.acts.push(if shop { Act::Sell(n) } else if shift { Act::Drop(n) } else { Act::Equip(n) }); }
    }
    if foot(ui, x0, y0, pw, ph, "Close", true) { ui.acts.push(Act::Close); }
}/// What the hero has become (.skilllist): a panel row a skill, then the perks; nothing to spend here.
fn skill_window(w: &World, ui: &mut Ui) {
    let g = &w.g;
    let h = &g.hero;
    let skills = HEROES[h.cls as usize].skills;
    let perks: Vec<usize> = (0..PERKS.len()).filter(|&k| h.perks[k] > 0).collect();
    let (rw, pw) = (620., 620. + 52.);
    let tail = 6. + perks.len().max(1) as f32 * 21. + 14. + 14. + 38. + 24.;
    let pitch = ((ui.i.h - 24. - 61. - tail) / skills.len() as f32).clamp(76., 100.);
    let ph = 61. + skills.len() as f32 * pitch + tail;
    let (x0, y0) = window(ui, pw, ph, "Skills and perks", "");
    let mut y = y0 + 61.;
    for &id in skills.iter() {
        let s = &SKILLS[id];
        let rank = rank_of(g, id);
        let e = ELEMENTS[s.el as usize];
        let rh = pitch - 12.;
        let x = x0 + 26.;
        frame(x + 3., y + 3., rw - 6., rh - 6.);
        rect(x + 15. - 3., y + (rh - 48.) / 2. - 3., 78., 54., INK, 1.);
        rect(x + 15., y + (rh - 48.) / 2., 72., 48., 0x14121c, 1.);
        let p = crate::icon::pic(&format!("i:{}", s.art), 72, 48, 0x14121c, 1., false);
        crate::icon::draw(p, x + 15., y + (rh - 48.) / 2., 1., 0, 72, 1.);
        let tx = x + 15. + 72. + 14.;
        let name = s.name.to_uppercase();
        let ty = y + (rh - 62.) / 2.;
        silk(tx, ty + 4., &name, 15., e.1);
        let sub = if rank > 0 { format!("rank {rank} of {MAX_RANK}") } else { format!("offered from level {}", s.at) };
        font::draw(&PIX13, tx + silk_w(&name, 15.) + 8., ty + 2., &sub, 13., DIM, 1.);
        text(tx, ty + 24., s.text, SMALL, PALE);
        font::draw(&PIX13, tx, ty + 45., &format!("casts itself every {}s", s.cd), 13., DIM, 1.);
        if rank == 0 { rect(x - 6., y - 6., rw + 12., rh + 12., PANEL, 0.45); }
        y += pitch;
    }
    y += 6.;
    if perks.is_empty() { let t = "No perks yet. Every level offers three cards."; text(x0 + (pw - tw(t, 2.)) / 2., y, t, 2., PALE); }
    for &k in &perks {
        let p = &PERKS[k];
        let (a, b, c) = (p.name, format!(" {}/{} ", h.perks[k], p.max), p.text);
        let wd = tw(a, 2.) + tw(&b, 2.) + tw(c, 1.);
        let x = x0 + (pw - wd) / 2.;
        text(x, y, a, 2., 0xfff3cf);
        text(x + tw(a, 2.), y, &b, 2., PALE);
        text(x + tw(a, 2.) + tw(&b, 2.), y + 3., c, 1., DIM);
        y += 21.;
    }
    if foot(ui, x0, y0, pw, ph, "Close", true) { ui.acts.push(Act::Close); }
}fn gate_window(w: &World, ui: &mut Ui) {
    let g = &w.g;
    let lands: Vec<u8> = (0..LANDS.len() as u8).filter(|&k| g.found(k) && k != g.zone_key).collect();
    let n = lands.len() + (g.zone.safe != 0 && g.has_back != 0) as usize;
    let ph = 140. + n as f32 * 50.;
    let (x0, y0) = window(ui, 560., ph, "Waygate", "The arch hums. It opens on every land you have set foot in.");
    let mut y = y0 + 76.;
    let mut opt = |ui: &mut Ui, label: &str, detail: &str, col: u32| -> bool {
        let hot = ui.inside(x0 + 20., y, 520., 42.);
        rect(x0 + 19., y - 1., 522., 44., if hot { GOLD } else { EDGE }, 1.);
        rect(x0 + 20., y, 520., 42., if hot { 0x2a2240 } else { 0x1d1a2a }, 1.);
        icon(x0 + 30., y + 9., "star", col, 3.);
        text(x0 + 66., y + 6., label, SMALL, PALE);
        text(x0 + 66., y + 24., detail, 1., DIM);
        let t = ui.tapped(x0 + 20., y, 520., 42.);
        y += 50.;
        t
    };
    if g.zone.safe != 0 && g.has_back != 0 && opt(ui, "Back to where you were", LANDS[g.back_key as usize].name, 0xffd060) { ui.acts.push(Act::GateBack); }
    for k in lands {
        let l = &LANDS[k as usize];
        let detail = if l.safe { "Home: rest, trade, stock up".to_string() } else { format!("Foes of level {}{}", l.lvl + g.depth * DEPTH_LEVELS, if g.opened(k) { " - its warden has fallen" } else { "" }) };
        if opt(ui, l.name, &detail, 0x7fe8ff) { ui.acts.push(Act::Gate(k)); }
    }
    if foot(ui, x0, y0, 560., ph, "Stay", true) { ui.acts.push(Act::Close); }
}
fn dead_window(ui: &mut Ui) {
    let (x0, y0) = window(ui, 560., 200., "Your lantern goes dark", "The Keep finds you by morning and carries you home. A tenth of your gold stays where you fell. The land is as you left it.");
    if foot(ui, x0, y0, 560., 200., "Rise", false) { ui.acts.push(Act::Rise); }
}
fn king_window(ui: &mut Ui) {
    let (x0, y0) = window(ui, 600., 220., "The Gloom lifts", "The Gloom King is broken and the vale sees a dawn. But the root of it goes deeper. Step onto the circle behind his throne and every land will be darker, and richer.");
    if foot(ui, x0, y0, 600., 220., "Onward", false) { ui.acts.push(Act::Close); }
}
const CODEX: &str = "Skills of an element leave its mark: Fire leaves Burn, Water leaves Wet, Oil leaves Oil, Frost leaves Chill. Storm leaves nothing and sets things off. When an element touches a mark, they react. Foes are weak to some elements and shrug off others.";
/// `.elgem`: an element's colour in a 24-pixel square, its sign in ink, lit above and shaded below.
fn elgem(x: f32, y: f32, e: u8) {
    let el = ELEMENTS[e as usize];
    rect(x - 2., y - 2., 28., 28., INK, 1.);
    rect(x, y, 24., 24., el.1, 1.);
    rect(x, y + 21., 24., 3., 0x000000, 0.3);
    rect(x, y, 24., 2., 0xffffff, 0.45);
    icon(x + 4., y + 4., el.2, 0x14121c, 2.);
}
/// How the elements react (.codex: the pair, the name, what happens).
fn codex(ui: &mut Ui) {
    let pw: f32 = 760. + 52.;
    let subs = wrap_lines(CODEX, (pw - 60.).min(58. * tw("0", 2.)), 2.).len() as f32;
    let (c1, c2) = (64., REACTIONS.iter().map(|r| silk_w(&r.2.to_uppercase(), 14.)).fold(0., f32::max));
    let tx = 26. + c1 + 14. + c2 + 14.;
    let rows: Vec<f32> = REACTIONS.iter().map(|r| (wrap_lines(r.3, pw - 26. - tx, SMALL).len() as f32 * line_h(SMALL)).max(28.)).collect();
    let top = 54. + subs * 21. + 14.;
    let ph = top + rows.iter().sum::<f32>() + 9. * (rows.len() as f32 - 1.) + 14. + 38. + 24.;
    let (x0, y0) = window(ui, pw, ph, "Elements", CODEX);
    let mut y = y0 + top;
    for ((a, b, name, txt), rh) in REACTIONS.iter().zip(&rows) {
        let mid = y + rh / 2.;
        for (n, e) in [*a, *b].into_iter().enumerate() { if e != NONE { elgem(x0 + 26. + 3. + n as f32 * 30., mid - 12., e); } }
        silk(x0 + 26. + c1 + 14., mid - 10., &name.to_uppercase(), 14., GOLD);
        let lines = wrap_lines(txt, pw - 26. - tx, SMALL);
        let mut ly = mid - lines.len() as f32 * line_h(SMALL) / 2.;
        for l in &lines { text(x0 + tx, ly + 3., l, SMALL, PALE); ly += line_h(SMALL); }
        y += rh + 9.;
    }
    if foot(ui, x0, y0, pw, ph, "Close", true) { ui.acts.push(Act::Close); }
}
