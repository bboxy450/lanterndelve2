// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.

//! What the world looks like: boxes in the lantern's light, and the cards and bars on top.

use crate::data::*;
use crate::game::*;
use bboxy450_wasm::{RawInput, guest::*};

const GOLD: u32 = 0xffe08a;
const PALE: u32 = 0xe9e2d0;
const DIM: u32 = 0x9a927e;
/// Points per font pixel: letters are 6 of them wide, lines 9 high.
const S: f32 = 2.;

pub fn draw(w: &World, i: &RawInput) {
    match w.screen {
        TITLE => title(w, i),
        _ => {
            world3d(w);
            hud(w, i);
            if w.screen == CARDS { cards(w, i); }
            if w.screen == FALLEN { fallen(w, i); }
        }
    }
}

fn world3d(w: &World) {
    let land = &LANDS[w.land as usize % LANDS.len()];
    sky(land.sky);
    camera([w.x, 0., w.z], 0., 0.95, 18., 40.);
    let (cx, cz) = (w.x.round() as i32, w.z.round() as i32);
    for gx in cx - 19..=cx + 19 {
        for gz in cz - 11..=cz + 11 {
            let h = gx.wrapping_mul(73856093) ^ gz.wrapping_mul(19349663);
            let rock = h & 63 == 0;
            box3([gx as f32, -0.3, gz as f32], [1., 0.3, 1.], if rock { land.rock } else { land.ground[((gx + gz) & 1) as usize] }, 0.);
            if rock { box3([gx as f32, 0., gz as f32], [0.6, 0.35 + (h >> 8 & 3) as f32 * 0.15, 0.6], land.rock, 0.); }
        }
    }
    // Zones on the ground.
    for z in w.zones.iter().filter(|z| z.t > 0.) { ring(z.x, z.z, z.r, 0.05, EL_COLOR[z.el as usize % 7], 0.6, 20); }
    // Sentries.
    for s in w.sentries.iter().filter(|s| s.t > 0.) {
        box3([s.x, 0., s.z], [0.35, 0.7, 0.35], 0x4a3a2a, 0.);
        box3([s.x, 0.7, s.z], [0.45, 0.2, 0.45], 0xff8a3a, 2.);
    }
    // The hero.
    let h = &HEROES[w.hero as usize];
    let c = if w.hurt > 0. { 0xff6a5a } else { h.body };
    box3([w.x, 0., w.z], [0.55, 0.8, 0.4], c, 0.);
    box3([w.x, 0.8, w.z], [0.4, 0.4, 0.4], 0xe0c0a0, 0.);
    box3([w.x + w.fx_dir * 0.4, 0.5, w.z + w.fz_dir * 0.4], [0.16, 0.5, 0.16], h.trim, 0.8);
    box3([w.x - w.fx_dir * 0.1 + 0.35, 0.45, w.z], [0.16, 0.2, 0.16], 0xffd060, 3.);
    if w.ward > 0. { ring(w.x, w.z, 1.0, 0.3, 0xd8f4ff, 1.2, 14); }
    if w.cloud > 0. { box3([w.x, 3.2, w.z], [1.6, 0.4, 1.0], 0x3a3a50, 0.); }
    if w.venom > 0. { box3([w.x, 1.3, w.z], [0.12, 0.12, 0.12], 0x9be07a, 2.); }
    // Foes.
    for f in w.foes.iter().filter(|f| f.alive != 0) {
        let k = &FOES[f.kind as usize];
        let y = if k.fly { 0.6 + (w.t * 4. + f.x).sin() * 0.1 } else { 0. };
        let body = if f.hit > 0. { 0xffffff } else if f.marks[FROZEN] > 0. { 0xd8f4ff } else { k.color };
        let s = k.size;
        box3([f.x, y, f.z], [s, s * 1.1, s], body, if f.hit > 0. { 1.2 } else { 0. });
        box3([f.x, y + s * 0.75, f.z + s * 0.45], [s * 0.5, 0.08, 0.06], 0xff3030, 1.5);
        // The strongest mark it carries floats above it.
        if let Some(m) = (0..MARKS).filter(|&m| f.marks[m] > 0. && m != FROZEN).max_by(|a, b| f.marks[*a].total_cmp(&f.marks[*b])) {
            box3([f.x, y + s * 1.1 + 0.15, f.z], [0.16, 0.16, 0.16], MARK_COLOR[m], 1.5);
        }
        if k.ai == Ai::Warden { box3([f.x, y + s * 1.1, f.z], [s * 0.8, 0.25, s * 0.3], 0xffd060, 1.); }
    }
    // Things that fly.
    for s in w.shots.iter().filter(|s| s.alive != 0) {
        let c = if s.foe != 0 { if s.el == NONE { 0xff5050 } else { EL_COLOR[s.el as usize % 7] } } else if s.el == NONE { PALE } else { EL_COLOR[s.el as usize % 7] };
        box3([s.x, 0.6, s.z], [0.22, 0.22, 0.22], c, 2.);
    }
    for o in w.orbs.iter().filter(|o| o.alive != 0) {
        box3([o.x, 0.15 + (w.t * 3. + o.x).sin() * 0.06, o.z], [0.18, 0.18, 0.18], 0x7ae0ff, 2.);
    }
    // Moments: rings, blasts, lightning.
    for f in w.fx.iter().filter(|f| f.t > 0.) {
        let fade = (f.t / f.max).clamp(0., 1.);
        match f.kind {
            RING => ring(f.x, f.z, f.r * (1.1 - 0.2 * fade), 0.1, f.rgb, 1.5 * fade, 24),
            DISC => { ring(f.x, f.z, f.r, 0.1, f.rgb, 1.8 * fade, 24); ring(f.x, f.z, f.r * 0.55, 0.15, f.rgb, 2. * fade, 14); box3([f.x, 0.1, f.z], [0.5, 0.3, 0.5], f.rgb, 2. * fade); }
            LINE => for s in 0..=10 {
                let t = s as f32 / 10.;
                box3([f.x + (f.x2 - f.x) * t, 0.7, f.z + (f.z2 - f.z) * t], [0.14, 0.14, 0.14], f.rgb, 2.5);
            },
            WIND => { ring(f.x, f.z, f.r, 0.05, 0xff3030, 1.2, 28); ring(f.x, f.z, f.r * (1. - fade), 0.08, 0xff8060, 1.5, 20); }
            _ => {}
        }
    }
}

fn ring(x: f32, z: f32, r: f32, y: f32, rgb: u32, glow: f32, n: u32) {
    for k in 0..n {
        let a = k as f32 / n as f32 * core::f32::consts::TAU;
        box3([x + a.cos() * r, y, z + a.sin() * r], [0.22, 0.08, 0.22], rgb, glow);
    }
}

fn bar(x: f32, y: f32, w: f32, h: f32, frac: f32, rgb: u32) {
    rect(x, y, w, h, 0x000000, 0.55);
    rect(x + 2., y + 2., (w - 4.) * frac.clamp(0., 1.), h - 4., rgb, 1.);
}

fn hud(w: &World, i: &RawInput) {
    let land = &LANDS[w.land as usize % LANDS.len()];
    bar(16., 16., 240., 18., w.life / w.max_life, 0xd04040);
    text(22., 20., &format!("{} / {}", w.life.ceil() as u32, w.max_life as u32), 1.5, PALE);
    text(16., 42., &format!("level {}   kills {}   {}:{:02}", w.level, w.kills, w.t as u32 / 60, w.t as u32 % 60), S, GOLD);
    text(16., 64., land.name, S, DIM);
    bar(0., i.h - 10., i.w, 10., w.xp / xp_to_next(w.level), 0x7ae0ff);
    // The four skills, their cooldowns filling back.
    let h = w.hero as usize;
    for n in 0..4 {
        let (x, y) = (16. + n as f32 * 64., i.h - 74.);
        rect(x, y, 56., 56., 0x000000, 0.55);
        if w.ranks[n] == 0 { text(x + 22., y + 20., "-", S, DIM); continue; }
        let sk = &SKILLS[h][n];
        let ready = (w.cds[n] / (sk.cd)).clamp(0., 1.);
        rect(x + 3., y + 3., 50., 50., EL_COLOR[sk.el as usize], 0.35 + 0.5 * (1. - ready));
        rect(x + 3., y + 3., 50., 50. * ready, 0x000000, 0.5);
        text(x + 6., y + 8., &sk.name[..2], S, PALE);
        text(x + 6., y + 34., &format!("{}", w.ranks[n]), S, GOLD);
    }
    // A warden's life, across the top.
    if w.warden >= 0 {
        let f = &w.foes[w.warden as usize];
        if f.alive != 0 {
            let name = FOES[f.kind as usize].name;
            bar(i.w / 2. - 200., 16., 400., 16., f.hp / f.max, 0xff9a3a);
            text(i.w / 2. - name.len() as f32 * 6., 38., name, S, 0xffb08a);
        }
    } else {
        let left = (WARDEN_AFTER - w.land_t).max(0.);
        text(i.w - 230., 20., &format!("warden in {}:{:02}", left as u32 / 60, left as u32 % 60), S, DIM);
    }
    if w.banner > 0. {
        let msg = land.name;
        text(i.w / 2. - msg.len() as f32 * 12., i.h * 0.28, msg, 4., GOLD);
    }
    if w.bot != 0 {
        let msg = "watching - tap or press a key to play";
        text(i.w / 2. - msg.len() as f32 * 6., i.h - 34., msg, S, DIM);
    }
}

/// The three cards, centred: where each one is, in points.
fn card_rects(i: &RawInput, n: usize, cw: f32, ch: f32, y0: f32) -> impl Iterator<Item = (f32, f32, f32, f32)> {
    let gap = 20.;
    let total = n as f32 * cw + (n - 1) as f32 * gap;
    let x0 = i.w / 2. - total / 2.;
    (0..n).map(move |k| (x0 + k as f32 * (cw + gap), y0, cw, ch))
}
fn hit(i: &RawInput, r: (f32, f32, f32, f32)) -> bool { i.x >= r.0 && i.x <= r.0 + r.2 && i.y >= r.1 && i.y <= r.1 + r.3 }

pub fn card_at(i: &RawInput) -> Option<u32> { card_rects(i, 3, 240., 170., i.h / 2. - 85.).position(|r| hit(i, r)).map(|k| k as u32) }
pub fn hero_at(i: &RawInput) -> Option<u32> { card_rects(i, 4, 200., 190., i.h - 210.).position(|r| hit(i, r)).map(|k| k as u32) }

fn cards(w: &World, i: &RawInput) {
    rect(0., 0., i.w, i.h, 0x000000, 0.45);
    let msg = if w.level > 1 { format!("level {} - choose one", w.level) } else { "choose one".into() };
    text(i.w / 2. - msg.len() as f32 * 9., i.h / 2. - 130., &msg, 3., GOLD);
    for (k, r) in card_rects(i, 3, 240., 170., i.h / 2. - 85.).enumerate() {
        let c = w.cards[k];
        let hover = hit(i, r);
        rect(r.0, r.1, r.2, r.3, if hover { 0x3a3020 } else { 0x1a1612 }, 0.95);
        rect(r.0, r.1, r.2, 4., GOLD, 1.);
        text(r.0 + 10., r.1 + 12., &format!("{}", k + 1), S, DIM);
        let (name, line, rgb) = if c.kind == SKILL_CARD {
            let sk = &SKILLS[w.hero as usize][c.idx as usize];
            let r = w.ranks[c.idx as usize];
            (sk.name, if r == 0 { format!("NEW. {}", sk.text) } else { format!("rank {} > {}. {}", r, r + 1, sk.text) }, EL_COLOR[sk.el as usize])
        } else {
            let p = &PERKS[c.idx as usize];
            (p.name, format!("{} ({}/{})", p.text, w.perks[c.idx as usize] + 1, p.max), PALE)
        };
        text(r.0 + 14., r.1 + 40., name, S, rgb);
        wrap(r.0 + 14., r.1 + 72., &line, 18, 1.8, PALE);
    }
}

fn wrap(x: f32, y: f32, s: &str, cols: usize, size: f32, rgb: u32) {
    let mut line = String::new();
    let mut row = 0.;
    for word in s.split(' ') {
        if !line.is_empty() && line.len() + 1 + word.len() > cols {
            text(x, y + row, &line, size, rgb);
            row += size * 10.;
            line.clear();
        }
        if !line.is_empty() { line.push(' '); }
        line.push_str(word);
    }
    if !line.is_empty() { text(x, y + row, &line, size, rgb); }
}

fn title(w: &World, i: &RawInput) {
    sky(0x0d0b16);
    camera([0., 0., 0.], (w.idle * 0.2).sin() * 0.3, 0.6, 12., 40.);
    for gx in -10..=10 {
        for gz in -6..=6 { box3([gx as f32, -0.3, gz as f32], [1., 0.3, 1.], if (gx + gz) & 1 == 0 { 0x2a3a2c } else { 0x243326 }, 0.); }
    }
    for (k, h) in HEROES.iter().enumerate() {
        let x = (k as f32 - 1.5) * 2.2;
        box3([x, 0., 1.], [0.7, 1.0, 0.5], h.body, 0.);
        box3([x, 1.0, 1.], [0.5, 0.5, 0.5], 0xe0c0a0, 0.);
        box3([x + 0.5, 0.6, 1.], [0.2, 0.25, 0.2], h.trim, 2.);
    }
    let t = "LANTERNDELVE 2";
    text(i.w / 2. - t.len() as f32 * 15., 40., t, 5., GOLD);
    let sub = "you move; the hero fights by itself";
    text(i.w / 2. - sub.len() as f32 * 6., 90., sub, S, DIM);
    for (k, r) in card_rects(i, 4, 200., 190., i.h - 210.).enumerate() {
        let h = &HEROES[k];
        let y = r.1;
        let hover = hit(i, r);
        rect(r.0, y, r.2, 190., if hover { 0x3a3020 } else { 0x1a1612 }, 0.85);
        rect(r.0, y, r.2, 4., h.trim, 1.);
        text(r.0 + 10., y + 12., &format!("{}", k + 1), S, DIM);
        text(r.0 + 12., y + 40., h.name, S, h.trim);
        wrap(r.0 + 12., y + 70., h.blurb, 15, 1.8, PALE);
        wrap(r.0 + 12., y + 120., SKILLS[k][0].name, 15, 1.6, DIM);
    }
    let hint = "press 1-4 or tap a hero";
    text(i.w / 2. - hint.len() as f32 * 6., i.h - 14. - 8., hint, S, DIM);
}

fn fallen(w: &World, i: &RawInput) {
    rect(0., i.h / 2. - 60., i.w, 120., 0x000000, 0.65);
    let msg = "FALLEN";
    text(i.w / 2. - msg.len() as f32 * 15., i.h / 2. - 44., msg, 5., 0xff8a70);
    let s = format!("level {} - {} kills - {}", w.level, w.kills, LANDS[w.land as usize % LANDS.len()].name);
    text(i.w / 2. - s.len() as f32 * 6., i.h / 2. + 10., &s, S, PALE);
}
