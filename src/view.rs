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
use bboxy450_wasm::{RawInput, guest::*};

const PANEL: u32 = 0x16131f;
const EDGE: u32 = 0x4a4262;
const PALE: u32 = 0xe9e2d0;
const DIM: u32 = 0x9a93a8;
const GOLD: u32 = 0xffd98a;
const GREEN: u32 = 0x7de08a;
const RED: u32 = 0xff8a70;
const BLUE: u32 = 0x7fb4ff;
/// Text sizes: points per font pixel (letters are 6 wide, lines 9 high).
const SMALL: f32 = 1.5;
const BODY: f32 = 2.;

fn hash(x: i32, y: i32) -> u32 { ((x.wrapping_mul(73856093)) ^ (y.wrapping_mul(19349663))) as u32 }
fn mul(rgb: u32, k: f32) -> u32 {
    let c = |s: u32| (((rgb >> s) & 255) as f32 * k).clamp(0., 255.) as u32;
    c(16) << 16 | c(8) << 8 | c(0)
}
fn mix(a: u32, b: u32, k: f32) -> u32 {
    let c = |s: u32| { let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32); (x + (y - x) * k).clamp(0., 255.) as u32 };
    c(16) << 16 | c(8) << 8 | c(0)
}
pub fn tw(s: &str, size: f32) -> f32 { s.chars().count() as f32 * 6. * size }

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
        "hour" => "########.#....#..######...####.....##.....#..#...#.##.#.########",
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

// --- the immediate-mode windows -------------------------------------------------------------------------------
struct Ui<'a> { i: &'a RawInput, acts: Vec<Act>, over: bool, tip: Vec<(String, u32, f32)> }
impl Ui<'_> {
    fn inside(&self, x: f32, y: f32, w: f32, h: f32) -> bool { let i = self.i; i.x >= x && i.x < x + w && i.y >= y && i.y < y + h }
    fn tapped(&self, x: f32, y: f32, w: f32, h: f32) -> bool { self.i.tap != 0 && self.inside(x, y, w, h) }
    fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        rect(x - 2., y - 2., w + 4., h + 4., EDGE, 0.95);
        rect(x, y, w, h, PANEL, 0.94);
        if self.inside(x, y, w, h) { self.over = true; }
    }
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, on: bool) -> bool {
        let hot = on && self.inside(x, y, w, h);
        rect(x - 1., y - 1., w + 2., h + 2., if hot { GOLD } else { EDGE }, 1.);
        rect(x, y, w, h, if hot { 0x3a3050 } else { 0x26203a }, 1.);
        text(x + (w - tw(label, SMALL)) / 2., y + (h - 10.5) / 2., label, SMALL, if on { PALE } else { 0x5a5272 });
        if self.inside(x, y, w, h) { self.over = true; }
        on && self.tapped(x, y, w, h)
    }
    fn tip(&mut self, s: &str, rgb: u32, size: f32) { self.tip.push((s.to_string(), rgb, size)); }
}
/// Write `s` within `width`, breaking at spaces. Returns the height used.
pub fn wrap(x: f32, y: f32, width: f32, s: &str, size: f32, rgb: u32) -> f32 {
    let mut lines = 0.;
    for l in wrap_lines(s, width, size) { text(x, y + lines * 9. * size + lines * 2., &l, size, rgb); lines += 1.; }
    lines * (9. * size + 2.)
}
fn wrap_lines(s: &str, width: f32, size: f32) -> Vec<String> {
    let per = ((width / (6. * size)) as usize).max(4);
    let mut out = vec![];
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            if !line.is_empty() && line.len() + 1 + word.len() > per { out.push(core::mem::take(&mut line)); }
            if !line.is_empty() { line.push(' '); }
            line.push_str(word);
        }
        out.push(line);
    }
    out
}

pub fn draw(w: &World, i: &RawInput) -> Vec<Act> {
    let mut ui = Ui { i, acts: vec![], over: false, tip: vec![] };
    world3d(w, i);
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

// --- the land ---------------------------------------------------------------------------------------------------
fn world3d(w: &World, _i: &RawInput) {
    let g = &w.g;
    let z = &g.zone;
    let look = &LOOKS[LAND_LOOK[z.key as usize]];
    sky(look.sky);
    let mut c = cam(w);
    if w.shake > 0. { let s = w.shake * 0.5; let k = (w.time * 61.).sin() as f32 * s; c.target[0] += k; c.target[2] -= k * 0.7; }
    c.set();
    let (cx, cy) = (c.target[0], c.target[2]);
    let hero = w.screen == PLAY;
    let (hx, hy) = (g.hero.x, g.hero.y);
    let light = |x: f32, y: f32| if hero { (1.18 - ((x - hx) as f64).hypot((y - hy) as f64) as f32 / 15.).clamp(0.38, 1.1) } else { 0.95 };
    let r = (w.view_h * 1.3) as i32 + 2;
    let t = w.time as f32;
    for ty in (cy as i32 - r).max(0)..=(cy as i32 + r).min(z.h() - 1) {
        for tx in (cx as i32 - r).max(0)..=(cx as i32 + r).min(z.w() - 1) {
            let i = z.idx(tx, ty);
            if z.seen[i] == 0 { continue; }
            let (x, y) = (tx as f32 + 0.5, ty as f32 + 0.5);
            let k = light(x, y);
            let hv = z.ht[i] as f32 / 255.;
            let hs = hash(tx, ty);
            let kind = z.ty[i];
            let shade = look.ground[kind as usize][(hs % 3) as usize];
            match kind {
                WATERT => {
                    let wv = ((t * 1.3 + tx as f32 * 0.7 + ty as f32 * 0.4).sin() * 0.5 + 0.5) * 0.25;
                    box3([x, -0.5, y], [1., 0.32, 1.], mul(mix(look.water[0], look.water[1], wv), k), look.glow);
                    if hs % 11 == 0 { box3([x + 0.2, -0.18, y - 0.1], [0.25, 0.01, 0.06], mul(look.water[2], k), look.glow * 1.5 + 0.3); }
                }
                ROCK => {
                    let h = 0.5 + (hv - 0.6).max(0.) * 2.6 + (hs % 4) as f32 * 0.08;
                    box3([x, -0.3, y], [1., 0.3 + h, 1.], mul(shade, k * 0.9), 0.);
                    if hs % 5 == 0 { box3([x + 0.15, -0.3 + 0.3 + h, y + 0.1], [0.5, 0.18, 0.5], mul(look.ground[4][2], k), 0.); }
                }
                TREES => {
                    box3([x, -0.3, y], [1., 0.3, 1.], mul(look.ground[0][(hs % 3) as usize], k * 0.85), 0.);
                    let (ox, oy) = (((hs >> 4) % 5) as f32 * 0.06 - 0.12, ((hs >> 8) % 5) as f32 * 0.06 - 0.12);
                    let th = 0.35 + ((hs >> 12) % 3) as f32 * 0.12;
                    box3([x + ox, 0., y + oy], [0.16, th, 0.16], mul(look.tree[1], k), 0.);
                    let cw = 0.75 + ((hs >> 16) % 3) as f32 * 0.1;
                    box3([x + ox, th, y + oy], [cw, 0.5, cw], mul(look.tree[0], k), 0.);
                    box3([x + ox, th + 0.5, y + oy], [cw * 0.6, 0.35, cw * 0.6], mul(shade, k * 1.05), 0.);
                }
                _ => {
                    let top = (hv - 0.5) * 0.12;
                    box3([x, -0.4, y], [1., 0.4 + top, 1.], mul(shade, k), 0.);
                    if kind == GRASS && hs % 7 == 0 { box3([x + 0.2, top, y - 0.15], [0.08, 0.12 + (hs % 3) as f32 * 0.04, 0.08], mul(look.ground[5][1], k * 1.1), 0.); }
                    if kind == DIRT && hs % 13 == 0 { box3([x - 0.2, top, y + 0.2], [0.18, 0.1, 0.14], mul(look.ground[4][1], k), 0.); }
                }
            }
        }
    }
    // motes drifting in the lantern light
    for n in 0..26 {
        let h = hash(n, 7) as f32 / u32::MAX as f32;
        let h2 = hash(n, 13) as f32 / u32::MAX as f32;
        let ph = (t * 0.08 + h).fract();
        let (mx, my) = (cx - 9. + h * 18. + (t * 0.3 + n as f32).sin() * 0.5, cy - 9. + h2 * 18. + ph * 2.);
        if !seen(g, mx, my) { continue; }
        box3([mx, 0.2 + ph * 2.6, my], [0.05, 0.05, 0.05], look.mote, 2.5 * (1. - (ph - 0.5).abs() * 2.));
    }
    objects(w, look);
    for p in g.pools() { pool(p, t); }
    for s in g.sentries() {
        box3([s.x, 0., s.y], [0.3, 0.45, 0.3], 0x3a2a24, 0.);
        box3([s.x, 0.45, s.y], [0.4, 0.08, 0.4], 0x6a4a3a, 0.);
        let f = 0.18 + (t * 17. + s.x).sin() * 0.04;
        box3([s.x, 0.53, s.y], [0.22, f, 0.22], el_color(s.el), 3.);
    }
    for d in g.drops() { if seen(g, d.x, d.y) { drop_model(d, t); } }
    for m in g.mobs[..g.nmobs as usize].iter().filter(|m| m.dead == 0) {
        if !seen(g, m.x, m.y) || (hero && ((m.x - hx) as f64).hypot((m.y - hy) as f64) > (SIGHT + 2.) as f64) { continue; }
        let flash = w.hit_flash.iter().any(|f| f.0 == m.id && f.1 > 0.);
        mob_model(m, t, flash, 1.);
        if m.boss != 0 { ground_ring(m.x, m.y, m.r + 0.35, 0xff3a2a, 1.2, 24); } else if m.champ != NONE { ground_ring(m.x, m.y, m.r + 0.3, 0xffd24a, 1.2, 18); }
    }
    for d in w.dying.iter().filter(|d| d.t > 0.) {
        let m = Mob { id: 0, key: d.key, champ: d.champ, boss: 0, horde: 0, awake: 1, act: 0, dead: 0, _p: 0, lvl: 1, brood: 0, casts: 0, x: d.x, y: d.y, r: d.r, face: d.face, hp: 1., max_hp: 1., dmg: 0., spd: 0., cd: 0., wind: 0., move_at: 0., dash: 0., dash_cd: 0., dash_a: 0., reach: 0., st: Marks::default() };
        mob_model(&m, t, false, d.t / 0.6);
    }
    for s in g.shots() {
        let c = el_color(s.el);
        if s.hero != 0 {
            box3([s.x, 0.45, s.y], [0.16, 0.16, 0.16], c, 3.);
            box3([s.x - s.vx * 0.02, 0.48, s.y - s.vy * 0.02], [0.08, 0.08, 0.08], c, 2.);
        } else {
            let c = if s.el == NONE { 0xff4a6a } else { c };
            box3([s.x, 0.5, s.y], [0.2, 0.2, 0.2], c, 2.5);
            box3([s.x - s.vx * 0.025, 0.52, s.y - s.vy * 0.025], [0.1, 0.1, 0.1], c, 1.5);
        }
    }
    if hero && g.hero.dead == 0 { hero_model(w, t); }
    // what the pointer is over
    if hero && w.modal == M_NONE {
        let (mob, obj, _) = under(w, _i.x, _i.y, _i.w, _i.h);
        if let Some(m) = mob { let m = &g.mobs[m]; ground_ring(m.x, m.y, m.r + 0.25, 0xff5a4a, 1.5, 20); }
        else if let Some(o) = obj { let o = &g.zone.objects[o]; let big = o.big(); ground_ring(o.x as f32 + 0.5, o.y as f32 + if big { 0. } else { 0.5 }, if big { 1.9 } else { 0.8 }, 0xffd060, 1.5, 24); }
    }
    // sparks, rings and lightning
    for s in w.sparks.iter().filter(|s| s.t > 0.) {
        let k = (s.t / s.life).clamp(0., 1.);
        box3([s.x, s.z, s.y], [s.size, s.size, s.size], s.rgb, 1.5 + 2. * k);
    }
    for q in w.rings.iter().filter(|q| q.t > 0.) {
        let k = 1. - q.t / q.life;
        let rr = q.r * (q.from + (1. - q.from) * k);
        ground_ring(q.x, q.y, rr, q.rgb, 2.5 * (1. - k * 0.7), 28);
        if q.disc != 0 { ground_ring(q.x, q.y, rr * 0.6, q.rgb, 1.2 * (1. - k), 20); }
    }
    for a in w.arcs.iter().filter(|a| a.t > 0.) { bolt(a); }
}
/// A ring on the ground, of little glowing stones.
fn ground_ring(x: f32, y: f32, r: f32, rgb: u32, glow: f32, n: usize) {
    for k in 0..n {
        let a = k as f32 / n as f32 * 6.283;
        box3([x + a.cos() * r, 0.02, y + a.sin() * r], [0.09, 0.04, 0.09], rgb, glow);
    }
}
fn bolt(a: &Arc) {
    let (z0, z1) = (if a.sky != 0 { 4.5 } else { 0.6 }, 0.6);
    let mut s = a.seed;
    let mut rnd = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; (s & 0xffff) as f32 / 65536. - 0.5 };
    let n = 7;
    let mut prev = [a.x0, z0, a.y0];
    for k in 1..=n {
        let f = k as f32 / n as f32;
        let j = if k == n { 0. } else { 0.35 };
        let p = [a.x0 + (a.x1 - a.x0) * f + rnd() * j, z0 + (z1 - z0) * f + rnd() * j, a.y0 + (a.y1 - a.y0) * f + rnd() * j];
        for q in 0..4 {
            let g = q as f32 / 4.;
            box3([prev[0] + (p[0] - prev[0]) * g, prev[1] + (p[1] - prev[1]) * g, prev[2] + (p[2] - prev[2]) * g], [0.07, 0.07, 0.07], a.rgb, 4.);
        }
        prev = p;
    }
}
fn pool(p: &Ground, t: f32) {
    let c = el_color(p.el);
    ground_ring(p.x, p.y, p.r, c, 1.4, 30);
    for k in 0..14 {
        let h = hash(k, (p.x * 7.) as i32) as f32 / u32::MAX as f32;
        let a = h * 6.283 + t * 0.7;
        let d = p.r * ((h * 7.3).fract() * 0.9);
        let fall = ((t * 1.7 + h * 3.).fract()) * 1.6;
        box3([p.x + a.cos() * d, 1.6 - fall, p.y + a.sin() * d], [0.05, 0.14, 0.05], c, 2.);
    }
}
fn drop_model(d: &Drop, t: f32) {
    let bob = (t * 3. + d.x).sin() * 0.04;
    if d.gold > 0 { box3([d.x, 0.02 + bob, d.y], [0.2, 0.08, 0.2], 0xf2c14a, 1.4); box3([d.x + 0.08, 0.1 + bob, d.y + 0.05], [0.14, 0.06, 0.14], 0xffd060, 1.2); }
    else if d.potion != 0 { box3([d.x, 0.02 + bob, d.y], [0.14, 0.2, 0.14], POTION.1, 1.6); box3([d.x, 0.22 + bob, d.y], [0.07, 0.06, 0.07], 0xd8c7a0, 0.); }
    else {
        let c = RARITY[d.item.rarity as usize].1;
        box3([d.x, 0.02, d.y], [0.34, 0.12, 0.34], mul(c, 0.7), 1.);
        if d.item.rarity >= MAGIC { box3([d.x, 0.14, d.y], [0.05, 0.8 + bob * 4., 0.05], c, 2.5); }
    }
}
fn objects(w: &World, look: &Look) {
    let g = &w.g;
    let z = &g.zone;
    let t = w.time as f32;
    let sealed = is_sealed(g);
    for o in z.objects() {
        if z.seen[z.idx(o.x as i32, o.y as i32)] == 0 { continue; }
        let (x, y) = (o.x as f32 + 0.5, o.y as f32 + 0.5);
        let used = o.used != 0;
        match o.kind {
            O_KEEP => {
                let (x, y) = (x, y - 0.5);
                box3([x, 0., y], [2.9, 1.5, 1.9], 0x8b8a96, 0.);
                box3([x, 1.5, y], [3.1, 0.3, 2.1], 0x5f5e6c, 0.);
                box3([x, 1.8, y], [2.4, 0.5, 1.4], 0x2f5fa3, 0.);
                box3([x, 2.3, y], [1.4, 0.35, 0.8], 0x234576, 0.);
                for (dx, dy) in [(-1.35, -0.85), (1.35, -0.85), (-1.35, 0.85), (1.35, 0.85)] { box3([x + dx, 0., y + dy], [0.5, 2.1, 0.5], 0xa9a8b2, 0.); box3([x + dx, 2.1, y + dy], [0.62, 0.22, 0.62], 0x5f5e6c, 0.); }
                box3([x + 0.35, 0., y + 0.96], [0.6, 0.85, 0.06], 0xffb45a, 2.2 + (t * 3.).sin() * 0.3);
                box3([x - 0.6, 0.9, y + 0.96], [0.3, 0.3, 0.06], 0xffd060, 2.);
                box3([x + 1.35, 2.32, y + 0.85], [0.04, 0.7, 0.04], 0x4f3421, 0.);
                box3([x + 1.55, 2.75, y + 0.85], [0.4, 0.25, 0.04], 0x2f6aa8, 0.3);
            }
            O_MERCHANT => {
                box3([x, 0., y], [0.95, 0.5, 0.6], 0x7a5232, 0.);
                for (dx, dy) in [(-0.45, -0.3), (0.45, -0.3), (-0.45, 0.3), (0.45, 0.3)] { box3([x + dx, 0., y + dy], [0.07, 1.25, 0.07], 0x4f3421, 0.); }
                box3([x, 1.25, y], [1.1, 0.1, 0.85], 0x9c3b32, 0.);
                box3([x, 1.35, y], [0.8, 0.08, 0.6], 0xd8c7a0, 0.);
                box3([x - 0.2, 0.5, y - 0.1], [0.18, 0.18, 0.18], POTION.1, 1.5);
                box3([x + 0.2, 0.5, y], [0.2, 0.14, 0.2], 0xf2c14a, 1.);
                figure(x, y - 0.55, 0.85, [0x6b4428, 0x4f3421, 0x3b2a22, 0x9c7046, 0xffb45a], 0., 0.);
            }
            O_GATE => {
                for dx in [-0.38, 0.38] { box3([x + dx, 0., y], [0.22, 1.5, 0.22], 0x8b8a96, 0.); }
                box3([x, 1.5, y], [1.0, 0.22, 0.28], 0xa9a8b2, 0.);
                let p = 1.8 + (t * 2.).sin() * 0.5;
                box3([x, 0.05, y], [0.52, 1.4, 0.06], 0x7fe8ff, p);
                box3([x, 0., y], [1.1, 0.06, 0.6], 0x5f5e6c, 0.);
            }
            O_EXIT => {
                let c = if sealed { 0xff3a3a } else { 0xc08aff };
                for (dx, dy) in [(-0.5, 0.), (0.5, 0.), (0., -0.5), (0., 0.5), (-0.36, -0.36), (0.36, 0.36), (-0.36, 0.36), (0.36, -0.36)] { box3([x + dx, 0., y + dy], [0.2, 0.5 + (dx * 3. + dy).abs() * 0.15, 0.2], 0x5f5e6c, 0.); }
                box3([x, 0.02, y], [0.7, 0.04, 0.7], c, 2. + (t * 2.5).sin() * 0.6);
                for k in 0..5 { let a = t * 1.4 + k as f32 * 1.256; box3([x + a.cos() * 0.35, 0.3 + ((t + k as f32 * 0.4).fract()) * 1.2, y + a.sin() * 0.35], [0.06, 0.06, 0.06], c, 3.); }
            }
            O_CHEST => {
                box3([x, 0., y], [0.62, 0.36, 0.44], if used { 0x4f3421 } else { 0x7a5232 }, 0.);
                box3([x, 0.13, y], [0.64, 0.06, 0.46], 0xb8862b, 0.);
                if used { box3([x, 0.36, y - 0.25], [0.62, 0.3, 0.06], 0x4f3421, 0.); }
                else { box3([x, 0.36, y], [0.64, 0.14, 0.46], 0x9c7046, 0.); box3([x, 0.32, y + 0.23], [0.1, 0.1, 0.03], 0xffd060, 1.6); }
            }
            O_STONE => {
                let c = SHRINES[o.stat as usize].1;
                box3([x, 0., y], [0.6, 0.12, 0.6], 0x5f5e6c, 0.);
                box3([x, 0.12, y], [0.32, 0.8, 0.32], 0x8b8a96, 0.);
                let bob = (t * 2. + x).sin() * 0.06;
                box3([x, 1.0 + bob, y], [0.24, 0.32, 0.24], if used { mul(c, 0.35) } else { c }, if used { 0. } else { 2.4 });
            }
            O_SPRING => {
                for (dx, dy) in [(-0.42, 0.), (0.42, 0.), (0., -0.42), (0., 0.42), (-0.3, -0.3), (0.3, 0.3), (-0.3, 0.3), (0.3, -0.3)] { box3([x + dx, 0., y + dy], [0.2, 0.2, 0.2], 0xa9a8b2, 0.); }
                box3([x, 0.04, y], [0.66, 0.1, 0.66], if used { 0x2a3a4a } else { 0x9fd8ff }, if used { 0. } else { 1.8 + (t * 1.5).sin() * 0.4 });
            }
            _ => {
                for (dx, dy) in [(-0.2, 0.), (0.2, 0.), (0., -0.2), (0., 0.2)] { box3([x + dx, 0., y + dy], [0.3, 0.1, 0.1], 0x4f3421, 0.); }
                let f = 0.25 + (t * 13.).sin() * 0.05;
                box3([x, 0.08, y], [0.24, f, 0.24], look.fire, 3.);
                box3([x, 0.08 + f, y], [0.12, f * 0.6, 0.12], 0xffd060, 3.5);
            }
        }
    }
}
/// A body standing: legs, body, cloak, head and hood, and what it holds. `look` is [tunic, dark, cloak, hood, light].
fn figure(x: f32, y: f32, s: f32, look: [u32; 5], face: f32, lunge: f32) -> (f32, f32) {
    let (fx, fy) = (face.cos(), face.sin());
    let (x, y) = (x + fx * lunge * 0.12, y + fy * lunge * 0.12);
    for side in [-1., 1.] { box3([x - fy * 0.09 * side * s, 0., y + fx * 0.09 * side * s], [0.13 * s, 0.3 * s, 0.13 * s], 0x3b2a22, 0.); }
    box3([x - fx * 0.12 * s, 0.25 * s, y - fy * 0.12 * s], [0.4 * s, 0.5 * s, 0.4 * s], look[2], 0.);
    box3([x, 0.28 * s, y], [0.38 * s, 0.4 * s, 0.38 * s], look[0], 0.);
    box3([x, 0.3 * s, y], [0.4 * s, 0.06 * s, 0.4 * s], 0x6b4428, 0.);
    box3([x, 0.68 * s, y], [0.25 * s, 0.24 * s, 0.25 * s], 0xe2b48c, 0.);
    box3([x - fx * 0.03 * s, 0.84 * s, y - fy * 0.03 * s], [0.3 * s, 0.14 * s, 0.3 * s], look[3], 0.);
    let (hx, hy) = (x + fx * 0.26 * s - fy * 0.18 * s, y + fy * 0.26 * s + fx * 0.18 * s);
    box3([hx, 0.32 * s, hy], [0.1 * s, 0.13 * s, 0.1 * s], look[4], 3.);
    (hx, hy)
}
fn hero_model(w: &World, t: f32) {
    let h = &w.g.hero;
    let who = &HEROES[h.cls as usize];
    let mut look = who.look;
    if w.flash > 0.25 { look[0] = 0xff6a5a; }
    let bob = if h.moving != 0 { (t * 14.).sin().abs() * 0.04 } else { 0. };
    let (lx, ly) = figure(h.x, h.y, 1.0 + bob, look, h.face, w.lunge);
    // the weapon or the staff in the other hand
    let (fx, fy) = (h.face.cos(), h.face.sin());
    let (wx, wy) = (h.x + fx * 0.22 + fy * 0.2, h.y + fy * 0.22 - fx * 0.2);
    let wc = match h.cls as usize { EMBER => 0x7a5232, TIDE => 0x9fd8ff, RIME => 0xbff2ff, _ => 0x9aa3b5 };
    box3([wx + fx * w.lunge * 0.25, 0.25, wy + fy * w.lunge * 0.25], [0.07, 0.75, 0.07], wc, if h.cls as usize == RIME || h.cls as usize == TIDE { 1. } else { 0. });
    let _ = (lx, ly);
    if h.buffs[B_AEGIS] > 0. { ground_ring(h.x, h.y, 0.75, 0xd8f4ff, 2., 18); for k in 0..6 { let a = t * 2. + k as f32 * 1.047; box3([h.x + a.cos() * 0.6, 0.4 + (t * 3. + k as f32).sin() * 0.2, h.y + a.sin() * 0.6], [0.12, 0.18, 0.12], 0xbff2ff, 2.); } }
    if h.buffs[B_STORM] > 0. { box3([h.x, 3.6, h.y], [1.7, 0.4, 1.2], 0x3a3a52, 0.3); box3([h.x + 0.3, 3.45, h.y - 0.2], [1.0, 0.3, 0.8], 0x4a4a66, 0.4); }
    if h.buffs[B_VENOM] > 0. { for k in 0..3 { let a = t * 4. + k as f32 * 2.1; box3([h.x + a.cos() * 0.3, 0.5 + (t * 2. + k as f32).fract() * 0.5, h.y + a.sin() * 0.3], [0.06, 0.06, 0.06], 0x9be07a, 2.5); } }
    if h.buffs[B_HASTE] > 0. { box3([h.x - fx * 0.4, 0.15, h.y - fy * 0.4], [0.1, 0.05, 0.1], 0xe4ecff, 2.); }
    for (b, c) in [(B_ATK, SHRINES[0].1), (B_DEF, SHRINES[1].1), (B_LORE, SHRINES[2].1)] { if h.buffs[b] > 0. { let a = t * 1.5 + b as f32; box3([h.x + a.cos() * 0.45, 1.15, h.y + a.sin() * 0.45], [0.07, 0.07, 0.07], c, 2.5); } }
    let st = &h.st;
    if st.burn > 0. { box3([h.x, 1.0, h.y], [0.2, 0.18 + (t * 15.).sin() * 0.05, 0.2], 0xff8a2a, 3.); }
    if st.chill > 0. || st.slow > 0. { box3([h.x, 0.02, h.y], [0.6, 0.03, 0.6], 0x9fe8ff, 1.2); }
    if st.poison > 0. { box3([h.x + 0.2, 0.95, h.y], [0.07, 0.07, 0.07], 0x9be07a, 2.5); }
    if st.weak > 0. { box3([h.x - 0.2, 0.95, h.y], [0.07, 0.07, 0.07], 0x9ad0ff, 2.5); }
}
/// The shape a foe is built from.
fn shape(key: &str) -> u8 {
    match key {
        "slime" | "tarslime" => 0,
        "rattler" | "colossus" => 1,
        "bat" | "stormcrow" => 2,
        "wolf" | "frosthound" => 3,
        "spore" => 4,
        "spiderling" | "spider" | "broodmother" => 5,
        "knight" | "graveknight" | "rimeknight" | "gloomknight" | "king" => 6,
        "cultist" | "mage" | "boghag" | "tempest" => 7,
        "wraith" | "shade" => 8,
        "golem" | "magmagolem" | "thundergolem" => 9,
        "troll" => 10,
        "cinderimp" => 11,
        _ => 12, // drakes and wyrms
    }
}
fn mob_model(m: &Mob, t: f32, flash: bool, alive: f32) {
    let def = m.def();
    let s = m.r / 0.3 * if m.champ != NONE { 1.08 } else { 1. };
    let sink = (1. - alive) * 0.5 * s;
    let st = &m.st;
    let tint = |c: u32| {
        if flash { return 0xffffff; }
        let mut c = c;
        if st.frozen > 0. { c = mix(c, 0xcfefff, 0.65); } else if st.chill > 0. { c = mix(c, 0x9fe8ff, 0.3); }
        if st.oil > 0. { c = mix(c, 0x2a2418, 0.35); }
        if st.poison > 0. { c = mix(c, 0x9be07a, 0.2); }
        if st.wet > 0. { c = mix(c, 0x4aa8ff, 0.2); }
        if alive < 1. { c = mul(c, 0.4 + alive * 0.6); }
        c
    };
    let [a, b, e] = def.look;
    let (a, b) = (tint(a), tint(b));
    let eg = if st.frozen > 0. { 0. } else { 2.5 };
    let (fx, fy) = (m.face.cos(), m.face.sin());
    let lean = if m.wind > 0. && m.act == HIT { 0.15 } else if m.dash > 0. { 0.1 } else { 0. };
    let (x, y) = (m.x + fx * lean * s, m.y + fy * lean * s);
    let walk = (t * 9. + m.x * 3.).sin();
    let p = |dx: f32, dz: f32| [x + (fx * dz - fy * dx) * s, y + (fy * dz + fx * dx) * s];
    let bx = |dx: f32, dy: f32, dz: f32, w: f32, h: f32, d: f32, c: u32, glow: f32| {
        let q = p(dx, dz);
        box3([q[0], dy * s - sink, q[1]], [w * s, h * s, d * s], c, glow);
    };
    let float_h = if FLOATING.contains(&def.key) { 0.35 + (t * 2.5 + m.x).sin() * 0.06 } else { 0. };
    match shape(def.key) {
        0 => {
            let sq = 1. + walk * 0.06;
            bx(0., 0., 0., 0.62, 0.34 * sq, 0.62, a, 0.);
            bx(0., 0.34 * sq, 0., 0.4, 0.16, 0.4, b, 0.);
            bx(-0.1, 0.28, 0.28, 0.07, 0.07, 0.04, e, eg); bx(0.1, 0.28, 0.28, 0.07, 0.07, 0.04, e, eg);
        }
        1 => {
            bx(-0.08, 0., 0., 0.08, 0.32, 0.08, a, 0.); bx(0.08, 0., 0., 0.08, 0.32, 0.08, a, 0.);
            bx(0., 0.32, 0., 0.3, 0.3, 0.16, b, 0.);
            bx(-0.2, 0.36 + walk * 0.04, 0.05, 0.06, 0.26, 0.06, a, 0.); bx(0.2, 0.36 - walk * 0.04, 0.05, 0.06, 0.26, 0.06, a, 0.);
            bx(0., 0.62, 0., 0.22, 0.22, 0.22, a, 0.);
            bx(-0.05, 0.7, 0.11, 0.05, 0.05, 0.02, e, eg); bx(0.05, 0.7, 0.11, 0.05, 0.05, 0.02, e, eg);
        }
        2 => {
            let f = float_h + 0.25;
            bx(0., f, 0., 0.22, 0.2, 0.22, a, 0.);
            let flap = walk * 0.12;
            bx(-0.28, f + 0.1 + flap, 0., 0.36, 0.04, 0.2, b, 0.); bx(0.28, f + 0.1 + flap, 0., 0.36, 0.04, 0.2, b, 0.);
            bx(-0.05, f + 0.12, 0.11, 0.04, 0.04, 0.02, e, eg); bx(0.05, f + 0.12, 0.11, 0.04, 0.04, 0.02, e, eg);
        }
        3 => {
            for (dx, dz) in [(-0.12, 0.18), (0.12, 0.18), (-0.12, -0.18), (0.12, -0.18)] { bx(dx, 0., dz, 0.08, 0.22 + walk * dz * 0.1, 0.08, b, 0.); }
            bx(0., 0.2, 0., 0.3, 0.24, 0.56, a, 0.);
            bx(0., 0.32, 0.34, 0.22, 0.2, 0.24, a, 0.);
            bx(0., 0.3, 0.5, 0.12, 0.1, 0.12, b, 0.);
            bx(0., 0.32, -0.34, 0.06, 0.06, 0.22, b, 0.);
            bx(-0.06, 0.38, 0.46, 0.04, 0.04, 0.02, e, eg); bx(0.06, 0.38, 0.46, 0.04, 0.04, 0.02, e, eg);
        }
        4 => {
            bx(0., 0., 0., 0.2, 0.3, 0.2, 0xd8c7a0, 0.);
            bx(0., 0.3, 0., 0.56, 0.2, 0.56, a, 0.);
            bx(0., 0.5, 0., 0.32, 0.1, 0.32, b, 0.);
            bx(0.15, 0.42, 0.15, 0.07, 0.04, 0.07, e, 1.5);
        }
        5 => {
            for k in 0..4 { let o = k as f32 * 0.12 - 0.18; bx(o, 0.05, 0., 0.05, 0.06 + walk.abs() * 0.04, 0.85, b, 0.); }
            bx(0., 0.08, 0., 0.44, 0.22, 0.44, a, 0.);
            bx(0., 0.12, 0.3, 0.24, 0.16, 0.2, a, 0.);
            bx(-0.06, 0.22, 0.4, 0.05, 0.05, 0.02, e, eg); bx(0.06, 0.22, 0.4, 0.05, 0.05, 0.02, e, eg);
        }
        6 => {
            bx(-0.1, 0., 0., 0.12, 0.34, 0.12, b, 0.); bx(0.1, 0., 0., 0.12, 0.34, 0.12, b, 0.);
            bx(0., 0.32, -0.12, 0.44, 0.5, 0.08, if def.key == "king" { 0x4a1f5e } else { b }, 0.);
            bx(0., 0.32, 0., 0.42, 0.42, 0.3, a, 0.);
            bx(-0.27, 0.36 + walk * 0.04, 0.05, 0.12, 0.34, 0.12, b, 0.);
            bx(0.3, 0.32, 0.18, 0.06, 0.72, 0.06, 0x9aa3b5, 0.);
            bx(0., 0.74, 0., 0.26, 0.26, 0.26, a, 0.);
            bx(0., 0.8, 0.13, 0.18, 0.05, 0.02, e, eg);
            if def.key == "king" { for k in 0..4 { bx(-0.12 + k as f32 * 0.08, 1.0, 0., 0.05, 0.12, 0.05, e, 2.5); } }
        }
        7 => {
            let f = if def.key == "tempest" { float_h + 0.2 } else { 0. };
            bx(0., f, 0., 0.44, 0.62, 0.44, a, 0.);
            bx(0., f + 0.62, 0., 0.3, 0.26, 0.3, b, 0.);
            bx(0., f + 0.66, 0.14, 0.16, 0.1, 0.04, e, eg);
            bx(0.3, f, 0.12, 0.06, 0.95, 0.06, 0x4f3421, 0.);
            bx(0.3, f + 0.95, 0.12, 0.14, 0.14, 0.14, e, 2.5 + (t * 5.).sin() * 0.5);
            if def.key == "tempest" { for k in 0..4 { let a2 = t * 2. + k as f32 * 1.57; box3([m.x + a2.cos() * 0.7 * s, 1.0 * s + f, m.y + a2.sin() * 0.7 * s], [0.08, 0.08, 0.08], e, 3.); } }
        }
        8 => {
            let f = float_h;
            bx(0., f + 0.1, 0., 0.36, 0.5, 0.36, a, 0.6);
            bx(0., f, 0., 0.24, 0.12, 0.24, b, 0.4);
            bx(0., f + 0.6, 0., 0.26, 0.24, 0.26, b, 0.);
            bx(-0.06, f + 0.68, 0.13, 0.05, 0.05, 0.02, e, eg); bx(0.06, f + 0.68, 0.13, 0.05, 0.05, 0.02, e, eg);
        }
        9 => {
            bx(-0.15, 0., 0., 0.18, 0.3, 0.18, b, 0.); bx(0.15, 0., 0., 0.18, 0.3, 0.18, b, 0.);
            bx(0., 0.28, 0., 0.62, 0.52, 0.42, a, 0.);
            bx(0., 0.45, 0.22, 0.2, 0.12, 0.02, e, 2.);
            bx(-0.4, 0.2 + walk * 0.04, 0.05, 0.2, 0.52, 0.2, b, 0.); bx(0.4, 0.2 - walk * 0.04, 0.05, 0.2, 0.52, 0.2, b, 0.);
            bx(0., 0.8, 0.04, 0.26, 0.22, 0.26, a, 0.);
            bx(0., 0.86, 0.17, 0.14, 0.05, 0.02, e, eg);
        }
        10 => {
            bx(-0.13, 0., 0., 0.16, 0.32, 0.16, b, 0.); bx(0.13, 0., 0., 0.16, 0.32, 0.16, b, 0.);
            bx(0., 0.3, 0., 0.54, 0.46, 0.38, a, 0.);
            bx(-0.36, 0.06 + walk * 0.05, 0.08, 0.16, 0.62, 0.16, a, 0.); bx(0.36, 0.06 - walk * 0.05, 0.08, 0.16, 0.62, 0.16, a, 0.);
            bx(0., 0.72, 0.1, 0.24, 0.22, 0.24, b, 0.);
            bx(-0.05, 0.8, 0.22, 0.04, 0.04, 0.02, e, eg); bx(0.05, 0.8, 0.22, 0.04, 0.04, 0.02, e, eg);
        }
        11 => {
            let f = float_h;
            bx(0., f, 0., 0.24, 0.3, 0.2, a, 0.8);
            bx(0., f + 0.3, 0., 0.22, 0.2, 0.2, b, 0.);
            bx(-0.24, f + 0.25 + walk * 0.08, -0.05, 0.26, 0.04, 0.16, b, 0.); bx(0.24, f + 0.25 - walk * 0.08, -0.05, 0.26, 0.04, 0.16, b, 0.);
            bx(0., f + 0.38, 0.11, 0.12, 0.05, 0.02, e, eg);
            bx(0., f + 0.52, 0., 0.08, 0.12, 0.08, e, 3.);
        }
        _ => {
            for (dx, dz) in [(-0.16, 0.2), (0.16, 0.2), (-0.16, -0.2), (0.16, -0.2)] { bx(dx, 0., dz, 0.12, 0.26, 0.12, b, 0.); }
            bx(0., 0.24, 0., 0.42, 0.32, 0.66, a, 0.);
            bx(0., 0.42, 0.4, 0.18, 0.18, 0.3, a, 0.);
            bx(0., 0.56, 0.58, 0.24, 0.2, 0.26, a, 0.);
            bx(0., 0.52, 0.72, 0.16, 0.1, 0.14, b, 0.);
            bx(0., 0.3, -0.48, 0.1, 0.1, 0.34, b, 0.);
            bx(-0.42, 0.54 + walk * 0.1, -0.02, 0.46, 0.04, 0.34, b, 0.); bx(0.42, 0.54 - walk * 0.1, -0.02, 0.46, 0.04, 0.34, b, 0.);
            bx(-0.07, 0.64, 0.7, 0.04, 0.04, 0.02, e, eg); bx(0.07, 0.64, 0.7, 0.04, 0.04, 0.02, e, eg);
            bx(0., 0.5, 0.86, 0.1, 0.06, 0.08, e, 2.);
        }
    }
    if alive < 1. { return; }
    if st.burn > 0. { box3([m.x, (0.8 + float_h) * s, m.y], [0.18 * s, (0.16 + (t * 15. + m.x).sin() * 0.05) * s, 0.18 * s], 0xff8a2a, 3.); }
    if st.frozen > 0. { box3([m.x, 0., m.y], [0.7 * s, 0.05, 0.7 * s], 0xdff4ff, 1.5); }
    if st.weak > 0. { box3([m.x, (0.95 + float_h) * s, m.y], [0.08, 0.08, 0.08], 0x9ad0ff, 2.); }
    if m.champ == BURNING { box3([m.x, 0.02, m.y], [0.5 * s, 0.04, 0.5 * s], 0xff5a2a, 1.6); }
    if m.champ == FROSTBOUND { box3([m.x, 0.02, m.y], [0.5 * s, 0.04, 0.5 * s], 0x9fe8ff, 1.6); }
}

// --- words over the world --------------------------------------------------------------------------------------
fn overlay(w: &World, i: &RawInput) {
    let c = cam(w);
    let g = &w.g;
    if w.screen == PLAY {
        let (hx, hy) = (g.hero.x, g.hero.y);
        // names over what lies on the ground
        for d in g.drops() {
            if !d.item.is() || !seen(g, d.x, d.y) || ((d.x - hx) as f64).hypot((d.y - hy) as f64) > (SIGHT + 3.) as f64 { continue; }
            let (sx, sy) = c.project([d.x, 0.5, d.y], i.w, i.h);
            let name = d.item.name();
            let wd = tw(name, 1.);
            rect(sx - wd / 2. - 3., sy - 12., wd + 6., 11., 0x0b0a12, 0.75);
            text(sx - wd / 2., sy - 10., name, 1., RARITY[d.item.rarity as usize].1);
        }
    }
    for f in w.floats.iter().filter(|f| f.t > 0.) {
        let rise = (1. - f.t) * 0.9;
        let (sx, sy) = c.project([f.x, 1.1 + rise, f.y], i.w, i.h);
        let s = core::str::from_utf8(&f.text[..f.len as usize]).unwrap_or("");
        let size = if f.small != 0 { SMALL } else { BODY };
        text(sx - tw(s, size) / 2. + 1., sy + 1., s, size, 0x000000);
        text(sx - tw(s, size) / 2., sy, s, size, f.rgb);
    }
    if w.flash > 0. { rect(0., 0., i.w, i.h, 0xff2020, w.flash * 0.45); }
}

// --- the title ---------------------------------------------------------------------------------------------------------
fn title(w: &World, ui: &mut Ui) {
    let i = ui.i;
    rect(0., 0., i.w, i.h, 0x000000, 0.35);
    let t = "LANTERNDELVE";
    let s = 7.;
    text((i.w - tw(t, s)) / 2. + 4., 120. + 4., t, s, 0x3a1f08);
    text((i.w - tw(t, s)) / 2., 120., t, s, GOLD);
    let sub = "Carry the lantern down into the Gloom.";
    text((i.w - tw(sub, BODY)) / 2., 196., sub, BODY, PALE);
    let sub2 = "You only walk. The hero strikes and casts by itself.";
    text((i.w - tw(sub2, SMALL)) / 2., 226., sub2, SMALL, DIM);
    if w.modal == M_NONE {
        let (bw, bh) = (260., 40.);
        if ui.button((i.w - bw) / 2., 290., bw, bh, "New journey  (Enter)", true) { ui.acts.push(Act::NewGame); }
        let hint = "Wait, and the lantern carries itself.";
        text((i.w - tw(hint, SMALL)) / 2., 350., hint, SMALL, DIM);
    }
    let keys = "W A S D or click: walk   Q: draught   I: pack   K: skills   L: elements   T: home   B: built-in player";
    text((i.w - tw(keys, 1.)) / 2., i.h - 24., keys, 1., DIM);
}
fn portrait(x: f32, y: f32, s: f32, cls: usize) {
    let l = HEROES[cls].look;
    rect(x, y, 40. * s, 50. * s, 0x1a1626, 1.);
    rect(x + 8. * s, y + 14. * s, 24. * s, 28. * s, l[2], 1.);
    rect(x + 11. * s, y + 18. * s, 18. * s, 22. * s, l[0], 1.);
    rect(x + 11. * s, y + 28. * s, 18. * s, 3. * s, 0x6b4428, 1.);
    rect(x + 14. * s, y + 8. * s, 12. * s, 11. * s, 0xe2b48c, 1.);
    rect(x + 12. * s, y + 5. * s, 16. * s, 6. * s, l[3], 1.);
    rect(x + 16. * s, y + 12. * s, 2. * s, 2. * s, 0x16141c, 1.);
    rect(x + 22. * s, y + 12. * s, 2. * s, 2. * s, 0x16141c, 1.);
    rect(x + 30. * s, y + 30. * s, 6. * s, 7. * s, l[4], 1.);
    rect(x + 29. * s, y + 29. * s, 8. * s, 9. * s, l[4], 0.25);
}
fn pick_hero(_w: &World, ui: &mut Ui) {
    let i = ui.i;
    let (pw, ph) = (900., 470.);
    let (x0, y0) = ((i.w - pw) / 2., (i.h - ph) / 2.);
    ui.panel(x0, y0, pw, ph);
    text(x0 + 20., y0 + 16., "Who carries the lantern?", BODY * 1.25, GOLD);
    for (n, h) in HEROES.iter().enumerate() {
        let (x, y, cw, chh) = (x0 + 20. + n as f32 * 218., y0 + 56., 206., 350.);
        let hot = ui.inside(x, y, cw, chh);
        rect(x - 1., y - 1., cw + 2., chh + 2., if hot { GOLD } else { EDGE }, 1.);
        rect(x, y, cw, chh, if hot { 0x2a2240 } else { 0x1d1a2a }, 1.);
        portrait(x + (cw - 80.) / 2., y + 8., 2., n);
        text(x + 8., y + 116., h.name, BODY, PALE);
        let mut ex = x + 8.;
        for &e in &h.els { icon(ex, y + 140., ELEMENTS[e as usize].2, ELEMENTS[e as usize].1, 2.); text(ex + 20., y + 142., ELEMENTS[e as usize].0, SMALL, ELEMENTS[e as usize].1); ex += 90.; }
        let mut yy = y + 164.;
        yy += wrap(x + 8., yy, cw - 16., h.blurb, SMALL, PALE) + 6.;
        icon(x + 8., yy, "heart", 0xff5a4a, 1.5);
        text(x + 24., yy, &format!("{} life", h.life), SMALL, PALE);
        yy += 18.;
        yy += wrap(x + 8., yy, cw - 16., h.sig, SMALL, DIM) + 6.;
        let names: Vec<&str> = h.skills.iter().map(|&s| SKILLS[s].name).collect();
        wrap(x + 8., yy, cw - 16., &names.join(", "), SMALL, BLUE);
        text(x + cw - 20., y + 8., &format!("{}", n + 1), SMALL, DIM);
        if ui.tapped(x, y, cw, chh) { ui.acts.push(Act::Pick(n as u8)); }
    }
    if ui.button(x0 + pw - 140., y0 + ph - 50., 120., 34., "Back", true) { ui.acts.push(Act::Back); }
}

// --- the bar and the bits of the screen that are not the land ----------------------------------------------------
fn hud(w: &World, ui: &mut Ui) {
    let i = ui.i;
    let g = &w.g;
    let h = &g.hero;
    let d = &h.d;
    let who = &HEROES[h.cls as usize];
    // where you are
    ui.panel(10., 10., 300., 44.);
    icon(18., 16., "sun", 0xffd98a, 2.);
    let l = &LANDS[g.zone_key as usize];
    text(40., 15., l.name, BODY, PALE);
    let line = if g.zone.safe != 0 { "home".to_string() } else { format!("foes of level {}", g.zone.lvl) } + &if g.depth > 0 { format!(" - depth {}", g.depth + 1) } else { String::new() };
    text(40., 36., &line, SMALL, DIM);
    if ui.inside(10., 10., 300., 44.) { ui.tip("Where you are", PALE, BODY); ui.tip("Walk the road to the way on. A warden holds it.", DIM, SMALL); }
    // level, gold, pack, the book
    let mut x = 10.;
    for (k, ic, col, label) in [(0, "star", 0xc08aff, format!("Lv {}", h.level)), (1, "coin", 0xf2c14a, format!("{}", h.gold)), (2, "pouch", 0x9ad0ff, format!("{}/{}", h.ninv, INV)), (3, "book", 0xc9a0ff, String::new()), (4, "up", if w.bot != 0 { GOLD } else { 0x5a5272 }, if w.bot != 0 { "auto".into() } else { String::new() })] {
        let bw = if label.is_empty() { 32. } else { 30. + tw(&label, SMALL) };
        ui.panel(x, 62., bw, 26.);
        icon(x + 6., 67., ic, col, 2.);
        text(x + 26., 70., &label, SMALL, PALE);
        if ui.inside(x, 62., bw, 26.) {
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
        if ui.tapped(x, 62., bw, 26.) { ui.acts.push(match k { 0 => Act::Open(M_SKILLS), 1 | 2 => Act::Open(M_PACK), 3 => Act::Open(M_CODEX), _ => Act::ToggleBot }); }
        x += bw + 8.;
    }
    // buffs and marks
    let mut bx = 10.;
    let mut chip = |ui: &mut Ui, ic: &str, col: u32, n: f32, name: &str, txt: &str| {
        ui.panel(bx, 96., 46., 22.);
        icon(bx + 4., 99., ic, col, 2.);
        text(bx + 22., 101., &format!("{}", n.ceil()), SMALL, col);
        if ui.inside(bx, 96., 46., 22.) { ui.tip(name, col, BODY); ui.tip(txt, DIM, SMALL); }
        bx += 52.;
    };
    for k in 0..3 { if h.buffs[B_ATK + k] > 0. { let s = SHRINES[k]; chip(ui, s.3, s.1, h.buffs[B_ATK + k], s.0, s.2); } }
    for (b, id) in [(B_AEGIS, AEGIS), (B_VENOM, VENOM), (B_STORM, THUNDERHEAD)] { if h.buffs[b] > 0. { let s = &SKILLS[id]; chip(ui, ELEMENTS[s.el as usize].2, ELEMENTS[s.el as usize].1, h.buffs[b], s.name, s.text); } }
    if h.buffs[B_HASTE] > 0. { chip(ui, "boot", 0xe4ecff, h.buffs[B_HASTE], "Haste", "You run faster."); }
    for k in [BURN, POISON, CHILL, WET, OILED, WEAK] { let n = h.st.of(k); if n > 0. { let mk = MARKS[k as usize]; chip(ui, mk.3, mk.2, n, mk.0, mk.1); } }
    // life
    let (lx, ly, lw, lh) = (14., i.h - 112., 76., 98.);
    ui.panel(lx, ly, lw, lh);
    let f = (h.life / d.life).clamp(0., 1.);
    rect(lx + 6., ly + 6., lw - 12., lh - 30., 0x2a0e10, 1.);
    rect(lx + 6., ly + 6. + (lh - 30.) * (1. - f), lw - 12., (lh - 30.) * f, 0xc8302a, 1.);
    rect(lx + 6., ly + 6. + (lh - 30.) * (1. - f), lw - 12., 3., 0xff7a6a, 1.);
    let lt = format!("{}/{}", h.life.ceil(), d.life);
    text(lx + (lw - tw(&lt, SMALL)) / 2., ly + lh - 18., &lt, SMALL, PALE);
    if ui.inside(lx, ly, lw, lh) { ui.tip("Life", PALE, BODY); ui.tip("At nothing, you wake at the Keep. Q drinks a red draught.", DIM, SMALL); }
    // the blow, the skills (which fire by themselves), the draughts
    let n = 6.;
    let (sw, gap) = (54., 8.);
    let x0 = (i.w - (n * sw + (n - 1.) * gap)) / 2.;
    let y0 = i.h - 76.;
    let slot = |ui: &mut Ui, k: f32, ic: &str, col: u32, off: bool, cd: f32, label: &str, key_: &str| -> bool {
        let x = x0 + k * (sw + gap);
        ui.panel(x, y0, sw, sw);
        icon(x + 11., y0 + 8., ic, if off { mul(col, 0.35) } else { col }, 4.);
        if cd > 0. { rect(x, y0, sw, sw * cd.min(1.), 0x000000, 0.6); }
        text(x + 3., y0 + sw - 11., key_, 1., DIM);
        text(x + sw - tw(label, SMALL) - 4., y0 + 3., label, SMALL, PALE);
        ui.inside(x, y0, sw, sw)
    };
    let b = who.basic;
    let wi = if h.eq[0].is() { item_icon(&h.eq[0]) } else { "sword" };
    if slot(ui, 0., wi, PALE, g.zone.safe != 0, 0., "", "auto") {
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
        if slot(ui, 1. + k as f32, ELEMENTS[s.el as usize].2, ELEMENTS[s.el as usize].1, rank == 0 || g.zone.safe != 0, shade, &label, "auto") { skill_tip(ui, g, id); }
    }
    let pl = format!("{}", h.potions);
    if slot(ui, 5., "potion", POTION.1, h.potions == 0, h.pcd.max(0.) / 1.5, &pl, "Q") {
        ui.tip(POTION.0, POTION.1, BODY);
        ui.tip(POTION.2, DIM, SMALL);
        ui.tip(&format!("You carry {} of {}.", h.potions, POTION_MAX), DIM, SMALL);
    }
    if ui.tapped(x0 + 5. * (sw + gap), y0, sw, sw) { ui.acts.push(Act::Drink); }
    // experience
    let xw = n * sw + (n - 1.) * gap;
    rect(x0, y0 + sw + 8., xw, 6., 0x1d1a2a, 1.);
    rect(x0, y0 + sw + 8., xw * (h.xp as f32 / xp_to_next(h.level)).min(1.), 6., 0xc08aff, 1.);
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
const MARKC: [(u8, u32); 7] = [(O_KEEP, 0xf2c14a), (O_MERCHANT, 0xffb45a), (O_GATE, 0x7fe8ff), (O_EXIT, 0xc08aff), (O_CHEST, 0xffe9a0), (O_STONE, 0xff8a5a), (O_SPRING, 0x9fd8ff)];
fn minimap(w: &World, ui: &mut Ui) {
    let g = &w.g;
    let z = &g.zone;
    let look = &LOOKS[LAND_LOOK[z.key as usize]];
    let px = 2.;
    let (mw, mh) = (z.w as f32 * px, z.h as f32 * px);
    let (x0, y0) = (ui.i.w - mw - 14., 14.);
    ui.panel(x0 - 4., y0 - 4., mw + 8., mh + 8.);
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
            rect(x0 + x as f32 * px, y0 + y as f32 * px, (e - x) as f32 * px, px, c, 1.);
            x = e;
        }
    }
    for o in z.objects() {
        if z.seen[z.idx(o.x as i32, o.y as i32)] == 0 || o.used != 0 { continue; }
        if let Some(&(_, c)) = MARKC.iter().find(|m| m.0 == o.kind) { rect(x0 + o.x as f32 * px - 1., y0 + o.y as f32 * px - 1., px + 2., px + 2., c, 1.); }
    }
    for m in g.mobs().filter(|m| (m.boss != 0 || m.champ != NONE) && seen(g, m.x, m.y)) { rect(x0 + m.x.floor() * px, y0 + m.y.floor() * px, px, px, if m.boss != 0 { 0xff2a3a } else { 0xffd24a }, 1.); }
    let blink = (w.time * 3.) as i64 % 2 == 0;
    rect(x0 + g.hero.x.floor() * px - 1., y0 + g.hero.y.floor() * px - 1., px + 2., px + 2., if blink { 0xffffff } else { 0xffb060 }, 1.);
}
fn target_bar(w: &World, ui: &mut Ui) {
    let g = &w.g;
    let (hx, hy) = (g.hero.x, g.hero.y);
    let near = |m: &&Mob| ((m.x - hx) as f64).hypot((m.y - hy) as f64) < 13.;
    let hover = if w.modal == M_NONE && !over() && ui.i.down == 0 { under(w, ui.i.x, ui.i.y, ui.i.w, ui.i.h).0.map(|i| &g.mobs[i]) } else { None };
    let m = hover.or_else(|| g.mobs().filter(near).find(|m| m.id == w.last_hit)).or_else(|| if g.boss_id != 0 { g.mobs().filter(near).find(|m| m.id == g.boss_id && m.awake != 0) } else { None });
    let Some(m) = m else { return };
    let def = m.def();
    let (bw, x0, y0) = (360., ((ui.i.w - 360.) / 2.).max(326.), 10.);
    ui.panel(x0, y0, bw, 62.);
    let name = if m.champ != NONE { format!("{} {}", CHAMPS[m.champ as usize].0, def.name) } else { def.name.to_string() };
    let nc = if m.boss != 0 { 0xff8a70 } else if m.champ != NONE { 0xffd24a } else { PALE };
    text(x0 + 10., y0 + 7., &name, BODY, nc);
    text(x0 + 16. + tw(&name, BODY), y0 + 11., &format!("level {}", m.lvl), SMALL, DIM);
    rect(x0 + 10., y0 + 28., bw - 20., 10., 0x2a0e10, 1.);
    rect(x0 + 10., y0 + 28., (bw - 20.) * (m.hp / m.max_hp).clamp(0., 1.), 10., 0xc8302a, 1.);
    let hp = format!("{}/{}", m.hp.ceil(), m.max_hp);
    text(x0 + (bw - tw(&hp, 1.)) / 2., y0 + 29., &hp, 1., PALE);
    let mut x = x0 + 10.;
    for k in [BURN, POISON, CHILL, WET, OILED, FROZEN, WEAK] { if m.st.of(k) > 0. { let mk = MARKS[k as usize]; icon(x, y0 + 44., mk.3, mk.2, 1.5); x += 16.; } }
    let mut parts: Vec<(String, u32)> = vec![];
    if def.weak != NONE { let e = ELEMENTS[def.weak as usize]; parts.push((format!("weak to {}", e.0), e.1)); }
    if def.resist != NONE { parts.push((format!("shrugs off {}", ELEMENTS[def.resist as usize].0), DIM)); }
    if m.champ != NONE { parts.push((CHAMPS[m.champ as usize].1.to_string(), 0xffd24a)); }
    for (s, c) in parts { if x + tw(&s, 1.) > x0 + bw { break; } text(x + 2., y0 + 47., &s, 1., c); x += tw(&s, 1.) + 10.; }
}
fn toasts(w: &World, i: &RawInput) {
    let mut y = 84.;
    for t in w.toasts.iter().filter(|t| t.t > 0.) {
        let s = t.text();
        let wd = tw(s, SMALL) + 20.;
        rect((i.w - wd) / 2. - 2., y - 2., wd + 4., 26., EDGE, 0.9 * t.t.min(1.));
        rect((i.w - wd) / 2., y, wd, 22., PANEL, 0.92 * t.t.min(1.));
        text((i.w - wd) / 2. + 10., y + 6., s, SMALL, t.rgb);
        y += 30.;
    }
    if w.banner.t > 0. {
        let s = w.banner.text();
        let size = 4.;
        let k = w.banner.t.min(0.3) / 0.3;
        text((i.w - tw(s, size)) / 2. + 3., i.h * 0.3 + 3., s, size, mul(0x000000, k));
        text((i.w - tw(s, size)) / 2., i.h * 0.3, s, size, mul(w.banner.rgb, k));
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
fn draw_tip(lines: &[(String, u32, f32)], i: &RawInput) {
    let width = 300.;
    let wrapped: Vec<(String, u32, f32)> = lines.iter().flat_map(|(s, c, z)| wrap_lines(s, width, *z).into_iter().map(move |l| (l, *c, *z))).collect();
    let wd = wrapped.iter().map(|(s, _, z)| tw(s, *z)).fold(0., f32::max) + 20.;
    let ht: f32 = wrapped.iter().map(|(_, _, z)| 9. * z + 3.).sum::<f32>() + 16.;
    let x = (i.x + 18.).min(i.w - wd - 8.).max(8.);
    let y = (i.y + 18.).min(i.h - ht - 8.).max(8.);
    rect(x - 2., y - 2., wd + 4., ht + 4., EDGE, 0.98);
    rect(x, y, wd, ht, 0x100e18, 0.97);
    let mut yy = y + 8.;
    for (s, c, z) in &wrapped { text(x + 10., yy, s, *z, *c); yy += 9. * z + 3.; }
}

// --- windows: cards, pack, skills, waygate, death, the book ----------------------------------------------------------
fn window(ui: &mut Ui, pw: f32, ph: f32, title: &str, sub: &str) -> (f32, f32) {
    let i = ui.i;
    rect(0., 0., i.w, i.h, 0x000000, 0.45);
    let (x0, y0) = ((i.w - pw) / 2., (i.h - ph) / 2.);
    ui.panel(x0, y0, pw, ph);
    text(x0 + 20., y0 + 16., title, BODY * 1.25, GOLD);
    if !sub.is_empty() { wrap(x0 + 20., y0 + 46., pw - 40., sub, SMALL, DIM); }
    (x0, y0)
}
/// What an item is, in words. `worn` is what it would replace: the tip then says which is better.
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
fn item_box(_ui: &mut Ui, x: f32, y: f32, s: f32, it: &Item, better: bool) {
    let c = RARITY[it.rarity as usize].1;
    rect(x - 1., y - 1., s + 2., s + 2., if it.rarity == PLAIN { EDGE } else { c }, 1.);
    rect(x, y, s, s, 0x1d1a14, 1.);
    icon(x + (s - 32.) / 2., y + (s - 32.) / 2., item_icon(it), c, 4.);
    if better { icon(x + s - 14., y + 2., "up", GREEN, 1.5); }
    if it.plus > 0 { text(x + 3., y + s - 11., &format!("+{}", it.plus), 1., GOLD); }
}
fn offer_window(w: &World, ui: &mut Ui) {
    let g = &w.g;
    let h = &g.hero;
    if h.noffers == 0 { return; }
    let o = &h.offers[0];
    let title = if o.kind == K_LEVEL { if h.noffers > 1 { format!("Level {} - {} choices waiting", o.lvl, h.noffers) } else { format!("Level {}", o.lvl) } } else if o.from != NONE { format!("{} leaves a hoard", FOES[o.from as usize].name) } else { "A chest".into() };
    let (x0, y0) = window(ui, 720., 400., &title, "Choose one. Keys 1 to 3 choose too.");
    if o.drawn == 0 { text(x0 + 20., y0 + 80., "...", BODY, PALE); return; }
    for k in 0..o.n as usize {
        let c = &o.cards[k];
        let (x, y, cw, chh) = (x0 + 20. + k as f32 * 230., y0 + 76., 218., 300.);
        let hot = ui.inside(x, y, cw, chh);
        rect(x - 1., y - 1., cw + 2., chh + 2., if hot { GOLD } else { EDGE }, 1.);
        rect(x, y, cw, chh, if hot { 0x2a2240 } else { 0x1d1a2a }, 1.);
        text(x + cw - 18., y + 8., &format!("{}", k + 1), SMALL, DIM);
        let skills = HEROES[h.cls as usize].skills;
        let (ic, icol, name, ncol, line, small) = match c.t {
            C_LEARN | C_RANK => {
                let s = &SKILLS[skills[c.id as usize]];
                let e = ELEMENTS[s.el as usize];
                (e.2, e.1, s.name.to_string(), e.1, if c.t == C_LEARN { "New skill".to_string() } else { format!("Rank {}: 15% harder", h.ranks[c.id as usize] + 1) }, s.text.to_string())
            }
            C_PERK => { let p = &PERKS[c.id as usize]; (p.art, GOLD, p.name.to_string(), GOLD, format!("Perk {} of {}", h.perks[c.id as usize] + 1, p.max), p.text.to_string()) }
            C_ITEM => { let it = &c.item; (item_icon(it), RARITY[it.rarity as usize].1, it.name().to_string(), RARITY[it.rarity as usize].1, format!("Wear it: {}", SLOTS[it.slot as usize].0), "What it replaces goes to your pack.".to_string()) }
            _ => { let it = &h.eq[c.id as usize]; (item_icon(it), 0xff9a3a, format!("Forge your {}", it.name()), 0xff9a3a, format!("+{}", it.plus + 1), "Everything it gives, a fifth more.".to_string()) }
        };
        rect(x + (cw - 72.) / 2., y + 20., 72., 72., 0x14121c, 1.);
        icon(x + (cw - 64.) / 2., y + 24., ic, icol, 8.);
        let mut yy = y + 108.;
        yy += wrap(x + 12., yy, cw - 24., &name, BODY, ncol) + 4.;
        text(x + 12., yy, &line, SMALL, PALE);
        yy += 20.;
        wrap(x + 12., yy, cw - 24., &small, SMALL, DIM);
        if hot {
            if c.t == C_ITEM { item_tip(ui, &c.item, Some(worst_worn(h, c.item.slot)), ""); }
            if c.t == C_FORGE { item_tip(ui, &h.eq[c.id as usize], None, "Forging makes all of this a fifth more."); }
        }
        if ui.tapped(x, y, cw, chh) { ui.acts.push(Act::Choose(k)); }
    }
}
fn pack_window(w: &World, ui: &mut Ui, shop: bool) {
    let g = &w.g;
    let h = &g.hero;
    let d = &h.d;
    let (x0, y0) = window(ui, 860., 520., if shop { "Quartermaster" } else { HEROES[h.cls as usize].name }, "");
    // the face, and what is worn
    portrait(x0 + 20., y0 + 56., 2.4, h.cls as usize);
    text(x0 + 20., y0 + 184., &format!("Level {}", h.level), BODY, PALE);
    let shift = key(K_SHIFT);
    for k in slot_keys() {
        let (x, y) = (x0 + 20. + (k % 2) as f32 * 58., y0 + 210. + (k / 2) as f32 * 58.);
        let it = &h.eq[k];
        if it.is() {
            item_box(ui, x, y, 50., it, false);
            if ui.inside(x, y, 50., 50.) { item_tip(ui, it, None, if shop { "" } else { "Click to take it off." }); }
            if !shop && ui.tapped(x, y, 50., 50.) { ui.acts.push(Act::Unequip(k)); }
        } else {
            rect(x - 1., y - 1., 52., 52., EDGE, 1.);
            rect(x, y, 50., 50., 0x14121c, 1.);
            icon(x + 9., y + 9., SLOTS[WORN_SLOT[k] as usize].2, 0x3a3450, 4.);
            if ui.inside(x, y, 50., 50.) { ui.tip(SLOTS[WORN_SLOT[k] as usize].0, PALE, BODY); ui.tip("Nothing worn here.", DIM, SMALL); }
        }
    }
    // the facts
    let fx = x0 + 160.;
    let facts = [("Damage", format!("{} to {}", d.dmg[0], d.dmg[1])), ("Blows a second", format!("{:.2}", d.aps)), ("Life", format!("{}/{}", h.life.ceil(), d.life)), ("Skills sooner", format!("{}%", d.s[CDPCT].round())),
        ("Armour", format!("{}", d.s[ARMOR].round())), ("Double blows", format!("{}%", d.s[CRIT].round())), ("Gold", format!("{}", h.gold)), ("Foes slain", format!("{}", h.kills))];
    for (n, (k, v)) in facts.iter().enumerate() {
        let (x, y) = (fx + (n % 2) as f32 * 340., y0 + 56. + (n / 2) as f32 * 22.);
        text(x, y, k, SMALL, DIM);
        text(x + 170., y, v, SMALL, PALE);
    }
    let mut gy = y0 + 150.;
    if shop {
        let pp = potion_price(g);
        let gp = gamble_price(g);
        if ui.button(fx, gy, 330., 32., &format!("{} - {pp} gold ({}/{})", POTION.0, h.potions, POTION_MAX), h.gold >= pp && h.potions < POTION_MAX) { ui.acts.push(Act::Buy); }
        if ui.button(fx + 340., gy, 320., 32., &format!("Something from the crate - {gp} gold"), h.gold >= gp && (h.ninv as usize) < INV) { ui.acts.push(Act::Gamble); }
        gy += 42.;
        text(fx, gy, "Click something in your pack to sell it.", SMALL, DIM);
    } else {
        text(fx, gy, "Click to wear or take off. Shift and click to drop.", SMALL, DIM);
    }
    gy += 22.;
    // the pack
    for n in 0..INV {
        let (x, y) = (fx + (n % 10) as f32 * 66., gy + (n / 10) as f32 * 66.);
        if n >= h.ninv as usize { rect(x - 1., y - 1., 60., 60., 0x2a2440, 1.); rect(x, y, 58., 58., 0x14121c, 1.); continue; }
        let it = &h.inv[n];
        let worn = worst_worn(h, it.slot);
        let better = item_score(it) > worn.map_or(0., item_score);
        item_box(ui, x, y, 58., it, better);
        if ui.inside(x, y, 58., 58.) { let note = if shop { format!("Sell for {} gold.", sell_price(it)) } else { "Click to wear it.".into() }; item_tip(ui, it, Some(worn), &note); }
        if ui.tapped(x, y, 58., 58.) { ui.acts.push(if shop { Act::Sell(n) } else if shift { Act::Drop(n) } else { Act::Equip(n) }); }
    }
    if ui.button(x0 + 860. - 140., y0 + 520. - 50., 120., 34., "Close", true) { ui.acts.push(Act::Close); }
}
fn skill_window(w: &World, ui: &mut Ui) {
    let g = &w.g;
    let h = &g.hero;
    let (x0, y0) = window(ui, 720., 500., "Skills and perks", "");
    let mut y = y0 + 56.;
    for &id in HEROES[h.cls as usize].skills.iter() {
        let s = &SKILLS[id];
        let rank = rank_of(g, id);
        let e = ELEMENTS[s.el as usize];
        rect(x0 + 20., y, 680., 68., if rank > 0 { 0x1d1a2a } else { 0x15131c }, 1.);
        icon(x0 + 30., y + 10., e.2, if rank > 0 { e.1 } else { mul(e.1, 0.4) }, 5.);
        text(x0 + 82., y + 8., s.name, BODY, if rank > 0 { e.1 } else { DIM });
        text(x0 + 90. + tw(s.name, BODY), y + 12., &if rank > 0 { format!("rank {rank} of {MAX_RANK}") } else { format!("offered from level {}", s.at) }, SMALL, DIM);
        wrap(x0 + 82., y + 30., 600., s.text, 1., PALE);
        text(x0 + 82., y + 54., &format!("casts itself every {}s", s.cd), 1., DIM);
        y += 74.;
    }
    y += 6.;
    let mut any = false;
    for (k, p) in PERKS.iter().enumerate() {
        if h.perks[k] == 0 { continue; }
        any = true;
        text(x0 + 24., y, p.name, SMALL, GOLD);
        text(x0 + 180., y, &format!("{}/{}", h.perks[k], p.max), SMALL, PALE);
        text(x0 + 240., y, p.text, SMALL, DIM);
        y += 18.;
    }
    if !any { text(x0 + 24., y, "No perks yet. Every level offers three cards.", SMALL, DIM); }
    if ui.button(x0 + 720. - 140., y0 + 500. - 50., 120., 34., "Close", true) { ui.acts.push(Act::Close); }
}
fn gate_window(w: &World, ui: &mut Ui) {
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
    if ui.button(x0 + 560. - 140., y0 + ph - 50., 120., 34., "Stay", true) { ui.acts.push(Act::Close); }
}
fn dead_window(ui: &mut Ui) {
    let (x0, y0) = window(ui, 560., 200., "Your lantern goes dark", "The Keep finds you by morning and carries you home. A tenth of your gold stays where you fell. The land is as you left it.");
    if ui.button(x0 + 560. - 140., y0 + 200. - 50., 120., 34., "Rise", true) { ui.acts.push(Act::Rise); }
}
fn king_window(ui: &mut Ui) {
    let (x0, y0) = window(ui, 600., 220., "The Gloom lifts", "The Gloom King is broken and the vale sees a dawn. But the root of it goes deeper. Step onto the circle behind his throne and every land will be darker, and richer.");
    if ui.button(x0 + 600. - 140., y0 + 220. - 50., 120., 34., "Onward", true) { ui.acts.push(Act::Close); }
}
fn codex(ui: &mut Ui) {
    let (x0, y0) = window(ui, 760., 490., "Elements", "Skills of an element leave its mark: Fire leaves Burn, Water leaves Wet, Oil leaves Oil, Frost leaves Chill. Storm leaves nothing and sets things off. When an element touches a mark, they react. Foes are weak to some elements and shrug off others.");
    let mut y = y0 + 140.;
    for (a, b, name, txt) in REACTIONS {
        for (n, e) in [a, b].into_iter().enumerate() {
            if e == NONE { continue; }
            let x = x0 + 24. + n as f32 * 26.;
            rect(x, y, 22., 22., ELEMENTS[e as usize].1, 1.);
            icon(x + 3., y + 3., ELEMENTS[e as usize].2, 0x14121c, 2.);
        }
        text(x0 + 90., y + 4., name, SMALL, PALE);
        wrap(x0 + 200., y + 4., 530., txt, 1., DIM);
        y += 40.;
    }
    if ui.button(x0 + 760. - 140., y0 + 490. - 50., 120., 34., "Close", true) { ui.acts.push(Act::Close); }
}
