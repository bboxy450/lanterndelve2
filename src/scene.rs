// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve's src/view.js and src/gfx.js (https://github.com/bboxy450/lanterndelve): the
// terrain, its strata and water, the props, the lamps, the foes, the motes and the fog of war, rule for rule.

//! The world in boxes, the way the original's view.js built it in three.js. The land (ground cells, the cut edge,
//! water and props) is built once per zone and kept here; everything else is drawn from WORLD each frame. Nothing
//! here touches the rules: this file is all picture.

use crate::data::*;
use crate::game::*;
use crate::models::{self, boxes, VBox, FLORA, DRIFT, FALL, RAIN, RISE};
use crate::sim::*;
use crate::zone::*;
use bboxy450_wasm::{RawInput, guest::*};

/// Terrain cells per tile edge.
const S: i32 = 4;
/// A voxel, in tiles.
const U: f32 = 1. / 16.;
const CLEAR: u32 = 0x05070d;
const HEMI_SKY: u32 = 0x7890d8;
const HEMI_GROUND: u32 = 0x1c1826;
const HEMI: f32 = 0.8;
const MOON: u32 = 0xa9bcff;
const MOON_I: f32 = 1.5;
/// Toward the moon: the original puts it at (-14, 30, 9) from what the camera looks at.
const MOON_DIR: [f32; 3] = [-14. / 34.307, 30. / 34.307, 9. / 34.307];
/// The face shading every lit box gets (top 1.1); the ground mesh had none, so its cells undo it.
const TOP: f32 = 1.1;

// --- colour, in linear light as three.js works ----------------------------------------------------------------
type C = [f32; 3];
pub fn lin(c: u32) -> C {
    let f = |s: u32| { let v = ((c >> s) & 255) as f32 / 255.; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    [f(16), f(8), f(0)]
}
pub fn srgb(c: C) -> u32 {
    let f = |v: f32| { let v = v.clamp(0., 1.); let s = if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 }; (s * 255. + 0.5) as u32 };
    f(c[0]) << 16 | f(c[1]) << 8 | f(c[2])
}
fn k3(c: C, k: f32) -> C { [c[0] * k, c[1] * k, c[2] * k] }
/// What the hemisphere and the moon give a face turned to `n`.
fn irr(n: C) -> C {
    let (s, g, m) = (lin(HEMI_SKY), lin(HEMI_GROUND), lin(MOON));
    let w = 0.5 * n[1] + 0.5;
    let d = (n[0] * MOON_DIR[0] + n[1] * MOON_DIR[1] + n[2] * MOON_DIR[2]).max(0.);
    [0, 1, 2].map(|k| (g[k] + (s[k] - g[k]) * w) * HEMI + m[k] * MOON_I * d)
}
/// Where the hero has not been is dark, keeping only a cold trace of its light (gfx.js litMaterial).
fn fogged(c: C, v: f32) -> C {
    let v2 = v * v;
    let l = c[0] * 0.3 + c[1] * 0.5 + c[2] * 0.2;
    let d = [0.10 * l, 0.15 * l, 0.30 * l];
    [0, 1, 2].map(|k| d[k] + (c[k] - d[k]) * v2)
}

// --- the ground, from the zone's types and heights --------------------------------------------------------------
fn ground(z: &Zone, x: i32, y: i32) -> f32 {
    let i = z.idx(x.clamp(0, z.w() - 1), y.clamp(0, z.h() - 1));
    let e = z.ht[i] as f32 / 255.;
    match z.ty[i] {
        WATERT => -0.46,
        ROCK => 0.16 + (e - 0.6) * 1.2,
        ROAD => ((e - 0.5) * 0.5).clamp(-0.02, 0.1),
        _ => ((e - 0.48) * 1.1).clamp(-0.06, 0.34),
    }
}
fn corner(z: &Zone, x: i32, y: i32) -> f32 { (ground(z, x - 1, y - 1) + ground(z, x, y - 1) + ground(z, x - 1, y) + ground(z, x, y)) / 4. }
/// The height of the ground at a point, as the original's heightAt (bilinear between tile corners).
pub fn height_at(z: &Zone, wx: f32, wz: f32) -> f32 {
    let x = wx.clamp(0., z.w() as f32 - 0.0001);
    let y = wz.clamp(0., z.h() as f32 - 0.0001);
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - xi as f32, y - yi as f32);
    let l = |a: f32, b: f32, k: f32| a + (b - a) * k;
    l(l(corner(z, xi, yi), corner(z, xi + 1, yi), fx), l(corner(z, xi, yi + 1), corner(z, xi + 1, yi + 1), fx), fy)
}

#[derive(Clone, Copy)]
struct Cell { top: f32, bot: f32, rgb: C }
/// A box of the land: centred on x and z, bottom at y.
#[derive(Clone, Copy)]
struct PBox { p: [f32; 3], s: [f32; 3], yaw: f32, rgb: u32, glow: f32 }
#[derive(Clone, Copy, Default)]
struct Mote { x: f32, y: f32, z: f32, ph: f32 }

struct Land {
    id: u64,
    w: i32,
    h: i32,
    look: usize,
    cells: Vec<Cell>,
    /// Per tile: its props, water and cut edge.
    props: Vec<Vec<PBox>>,
    /// The fog of war, eased toward what has been seen.
    fog: Vec<f32>,
}
struct State { land: Land, last: f64, motes: [Mote; 150], mote_rgb: C }
static mut STATE: Option<State> = None;
fn state() -> &'static mut State {
    unsafe {
        let s = &mut *core::ptr::addr_of_mut!(STATE);
        s.get_or_insert_with(|| State {
            land: Land { id: u64::MAX, w: 0, h: 0, look: 0, cells: vec![], props: vec![], fog: vec![] },
            last: 0.,
            motes: core::array::from_fn(|i| Mote { x: (hash2(i as i32, 1, 7) as f32 * 2. - 1.) * 9., y: hash2(i as i32, 2, 7) as f32 * 5., z: (hash2(i as i32, 3, 7) as f32 * 2. - 1.) * 9., ph: i as f32 * 2.4 }),
            mote_rgb: [0.; 3],
        })
    }
}

/// Which land this is: the zone's shape, its seed and its look.
fn land_id(g: &Game) -> u64 {
    let z = &g.zone;
    let mut h: u64 = 0xcbf29ce484222325 ^ g.seed as u64 ^ (z.key as u64) << 40 ^ (z.w as u64) << 48 ^ (z.h as u64) << 56;
    for i in 0..(z.w as usize * z.h as usize) { h = (h ^ (z.ty[i] as u64 | (z.ht[i] as u64) << 8)).wrapping_mul(0x100000001b3); }
    h
}

/// The original's Vox.b colour jitter: the k-th box of a model is a touch brighter or darker.
fn jit(k: u32) -> f32 { 1. + (((k as f64 * 127.1).sin() * 43758.5453) % 1.) as f32 * 0.07 }

fn build(g: &Game) -> Land {
    let z = &g.zone;
    let (w, h) = (z.w(), z.h());
    let seed = g.seed as i32;
    let li = LAND_LOOK[z.key as usize];
    let l = &LOOKS[li];
    let fl = &FLORA[li];
    let ty = |x: i32, y: i32| z.ty[z.idx(x.clamp(0, w - 1), y.clamp(0, h - 1))];
    let hat = |x: f32, y: f32| height_at(z, x, y);
    let (cw, ch) = (w * S, h * S);
    let st = 1. / S as f32;
    // the ground: one cell per quarter tile, its colour from the land's palette, lit by its slope
    let up = irr([0., 1., 0.]);
    let mut cells = Vec::with_capacity((cw * ch) as usize);
    for gy in 0..ch {
        for gx in 0..cw {
            let (tx, tyy) = (gx / S, gy / S);
            let (cx, cy) = (gx % S, gy % S);
            let t = ty(tx, tyy);
            let (mut nx, mut ny) = (tx, tyy);
            let r = hash2(gx, gy, seed);
            if cx == 0 && r < 0.4 { nx -= 1; } else if cx == S - 1 && r > 0.6 { nx += 1; } else if cy == 0 && r < 0.4 { ny -= 1; } else if cy == S - 1 && r > 0.6 { ny += 1; }
            let mut ct = ty(nx, ny);
            if ct == WATERT || t == WATERT { ct = t; }
            let base = lin(l.ground[ct as usize][(hash2(gx, gy, seed + 5) * 3.) as usize % 3]);
            let road = if ct == ROAD && hash2(gx >> 1, gy, seed + 3) < 0.16 { 0.72 } else { 1. };
            let mut c = k3(base, (0.82 + fbm(gx as f64 / 9., gy as f64 / 9., seed + 9, 2) as f32 * 0.36) * road);
            let (x0, x1, z0, z1) = (gx as f32 * st, (gx + 1) as f32 * st, gy as f32 * st, (gy + 1) as f32 * st);
            let (h00, h01, h10, h11) = (hat(x0, z0), hat(x0, z1), hat(x1, z0), hat(x1, z1));
            // the two triangles' own normals, as three.js computed them for the original's mesh
            let n = |a: [f32; 3], b: [f32; 3], c2: [f32; 3]| {
                let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c2[0] - a[0], c2[1] - a[1], c2[2] - a[2]]);
                let mut q = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                if q[1] < 0. { q = q.map(|e| -e); }
                let m = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt().max(1e-6);
                q.map(|e| e / m)
            };
            let na = n([x0, h00, z0], [x0, h01, z1], [x1, h10, z0]);
            let nb = n([x1, h10, z0], [x0, h01, z1], [x1, h11, z1]);
            let (ia, ib) = (irr(na), irr(nb));
            for k in 0..3 { c[k] *= (ia[k] + ib[k]) / 2. / up[k] / TOP; }
            let top = (h00 + h01 + h10 + h11) / 4.;
            cells.push(Cell { top, bot: top, rgb: c });
        }
    }
    // each cell reaches down to its lowest neighbour, so steps show their sides
    for gy in 0..ch {
        for gx in 0..cw {
            let i = (gy * cw + gx) as usize;
            let mut lo = cells[i].top;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = (gx + dx, gy + dy);
                if x >= 0 && y >= 0 && x < cw && y < ch { lo = lo.min(cells[(y * cw + x) as usize].top); }
            }
            cells[i].bot = lo - 0.03;
        }
    }
    let mut props: Vec<Vec<PBox>> = vec![vec![]; (w * h) as usize];
    let tile = |x: f32, y: f32| ((y.floor() as i32).clamp(0, h - 1) * w + (x.floor() as i32).clamp(0, w - 1)) as usize;
    // the cut edge of the slab, in strata
    const STRATA: [(u32, f32); 6] = [(0x7a5e40, 0.35), (0x94785a, 0.9), (0x66523f, 1.3), (0xa08a6a, 1.9), (0x574a54, 2.6), (0x3c3444, 3.6)];
    let wall = |ax: f32, az: f32, bx: f32, bz: f32, props: &mut Vec<Vec<PBox>>| {
        let (mx, mz) = ((ax + bx) / 2., (az + bz) / 2.);
        // the wall stands just inside the edge, a quarter tile thick
        let (px, pz) = (mx.clamp(st / 2., w as f32 - st / 2.), mz.clamp(st / 2., h as f32 - st / 2.));
        let top = hat(mx, mz) - 0.03;
        let mut prev = top;
        for (hx, depth) in STRATA {
            let k = 0.8 + hash2((ax * 4. + bz * 4.).round() as i32, (az * 4. + bx * 4.).round() as i32, seed) as f32 * 0.4;
            let b = -depth;
            if prev > b { props[tile(px, pz)].push(PBox { p: [px, b, pz], s: [st, prev - b, st], yaw: 0., rgb: srgb(k3(lin(hx), k)), glow: 0. }); }
            prev = b;
        }
    };
    let mut x = 0.;
    while x < w as f32 - 1e-4 { wall(x, h as f32, x + st, h as f32, &mut props); wall(x + st, 0., x, 0., &mut props); x += st; }
    let mut zz = 0.;
    while zz < h as f32 - 1e-4 { wall(w as f32, zz + st, w as f32, zz, &mut props); wall(0., zz, 0., zz + st, &mut props); zz += st; }
    // edge cells are a thin top: the strata are their sides
    for gy in 0..ch { for gx in 0..cw { if gx == 0 || gy == 0 || gx == cw - 1 || gy == ch - 1 { let c = &mut cells[(gy * cw + gx) as usize]; c.bot = c.top - 0.03; } } }
    // water (in the Cinder Marches, lava): a flat sheet just under the banks
    let mut k = 0;
    for ty_ in 0..h {
        for tx in 0..w {
            let mut near = false;
            for dy in -1..=1 { for dx in -1..=1 { if ty(tx + dx, ty_ + dy) == WATERT { near = true; } } }
            if !near { continue; }
            for q in 0..4 {
                let n = hash2(tx * 2 + (q & 1), ty_ * 2 + (q >> 1), seed + 77);
                let c = l.water[if n > 0.93 { 2 } else if n > 0.5 { 1 } else { 0 }];
                let glow = l.glow * if n > 0.93 { 1.4 } else if n > 0.5 { 1. } else { 0.7 };
                k += 1;
                let rgb = if glow > 0. { c } else { srgb(k3(lin(c), jit(k))) };
                let (px, pz) = (tx as f32 + (q & 1) as f32 * 0.5 + 0.25, ty_ as f32 + (q >> 1) as f32 * 0.5 + 0.25);
                props[tile(px, pz)].push(PBox { p: [px, -0.3, pz], s: [0.5, 0.08, 0.5], yaw: 0., rgb, glow });
            }
        }
    }
    // what grows and stands: trees, mountains, reeds, tufts and stones
    let put = |props: &mut Vec<Vec<PBox>>, m: &[VBox], at: [f32; 3], s: f32, ry: f32| {
        let (cs, sn) = (ry.cos(), ry.sin());
        let ti = tile(at[0], at[2]);
        for b in m {
            let (lx, ly, lz) = (b.p[0] * s, b.p[1] * s, b.p[2] * s);
            props[ti].push(PBox { p: [at[0] + lx * cs + lz * sn, at[1] + ly, at[2] - lx * sn + lz * cs], s: [b.s[0] * s, b.s[1] * s, b.s[2] * s], yaw: ry, rgb: b.rgb, glow: b.glow });
        }
    };
    let inside = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h;
    let rockish = |x: i32, y: i32| !inside(x, y) || z.ty[z.idx(x, y)] == ROCK;
    for y in 0..h {
        for x in 0..w {
            let i = z.idx(x, y);
            let t = z.ty[i];
            let (r, r2, r3) = (hash2(x, y, seed + 21) as f32, hash2(x, y, seed + 22) as f32, hash2(x, y, seed + 23) as f32);
            let at = |dx: f32, dz: f32| [x as f32 + 0.5 + dx, hat(x as f32 + 0.5 + dx, y as f32 + 0.5 + dz) - 0.03, y as f32 + 0.5 + dz];
            if t == TREES {
                let n = 1 + (r > 0.35) as i32 + (r > 0.8) as i32;
                for q in 0..n {
                    let a = hash2(x * 3 + q, y * 3, seed + 31) as f32;
                    let b = hash2(x * 3, y * 3 + q, seed + 32) as f32;
                    let kk = hash2(x + q * 7, y, seed + 33) as f32;
                    let m = boxes(fl.trees[(kk * fl.trees.len() as f32) as usize % fl.trees.len()][(a * 3.) as usize % 3]);
                    put(&mut props, m, at((a - 0.5) * 0.7, (b - 0.5) * 0.7), U * (0.75 + kk * 0.6), (b * 4.).floor() * 1.5708);
                }
            } else if t == ROCK {
                let mut n = 0;
                for dy in -1..=1 { for dx in -1..=1 { if rockish(x + dx, y + dy) { n += 1; } } }
                let tall = if n >= 9 { 3 + (r * 2.) as usize } else if n >= 7 { 1 + (r * 2.) as usize } else { 0 };
                put(&mut props, boxes(fl.mountain[(tall + (r2 * 3.) as usize * 5).min(14)]), at((r2 - 0.5) * 0.2, (r3 - 0.5) * 0.2), U * (1.02 + r * 0.16), (r3 * 4.).floor() * 1.5708);
            } else if t == WATERT {
                let mut shore = false;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { if inside(x + dx, y + dy) && z.ty[z.idx(x + dx, y + dy)] != WATERT { shore = true; } }
                if shore && r < 0.3 && l.glow == 0. { let mut p = at((r2 - 0.5) * 0.6, (r3 - 0.5) * 0.6); p[1] = -0.3; put(&mut props, models::model("reed"), p, U, 0.); }
            } else if z.block[i] == 0 && t != ROAD && r < 0.2 {
                let m = boxes(fl.small[(r / 0.2 * fl.small.len() as f32) as usize % fl.small.len()][(r2 * 2.) as usize % 2]);
                put(&mut props, m, at((r2 - 0.5) * 0.7, (r3 - 0.5) * 0.7), U * 0.7, 0.);
            }
        }
    }
    let fog = (0..(w * h) as usize).map(|i| z.seen[i] as f32).collect();
    Land { id: land_id(g), w, h, look: li, cells, props, fog }
}

/// The fog of war at a point: the eased seen-map, filtered as a texture is.
fn vis(l: &Land, x: f32, y: f32) -> f32 {
    let (fx, fy) = (x - 0.5, y - 0.5);
    let (x0, y0) = (fx.floor(), fy.floor());
    let (ax, ay) = (fx - x0, fy - y0);
    let at = |x: i32, y: i32| l.fog[(y.clamp(0, l.h - 1) * l.w + x.clamp(0, l.w - 1)) as usize];
    let (x0, y0) = (x0 as i32, y0 as i32);
    let a = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * ax;
    let b = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * ax;
    a + (b - a) * ay
}

/// A model's boxes, moved, scaled (per axis) and turned about y; `f` gives each its colour and glow.
fn put(m: &[VBox], at: [f32; 3], s: [f32; 3], yaw: f32, f: impl Fn(&VBox) -> (u32, f32)) {
    let (cs, sn) = (yaw.cos(), yaw.sin());
    for b in m {
        let (lx, ly, lz) = (b.p[0] * s[0], b.p[1] * s[1], b.p[2] * s[2]);
        let (rgb, glow) = f(b);
        box_yaw([at[0] + lx * cs + lz * sn, at[1] + ly, at[2] - lx * sn + lz * cs], [b.s[0] * s[0], b.s[1] * s[1], b.s[2] * s[2]], rgb, glow, yaw);
    }
}
fn plain(b: &VBox) -> (u32, f32) { (b.rgb, b.glow) }
/// A thin ring lying on the ground (the original's RingGeometry 0.9 to 1), as glowing segments.
fn ring(x: f32, y: f32, z: f32, r: f32, rgb: u32, glow: f32) {
    let n = (r * 22.).clamp(16., 64.) as usize;
    let rr = r * 0.95;
    let len = 6.2832 * rr / n as f32 * 1.08;
    for k in 0..n {
        let a = k as f32 / n as f32 * 6.2832;
        box_yaw([x + a.cos() * rr, y, z + a.sin() * rr], [len, 0.02, r * 0.1], rgb, glow, (-a.cos()).atan2(-a.sin()));
    }
}

/// A translucent disc lying on the ground: the cells under it take its colour (pools, wind-ups, swings).
struct Tint { x: f32, y: f32, r: f32, c: C, a: f32 }

fn name_of(key: &str) -> &str {
    match key { "rattler" => "skeleton", "spore" => "shroom", "spiderling" => "spider", "drakeling" => "drake", k => k }
}

pub fn draw(w: &World, i: &RawInput) {
    let st = state();
    let g = &w.g;
    let z = &g.zone;
    let dt = ((w.time - st.last) as f32).clamp(0., 0.1);
    st.last = w.time;
    if st.land.id != land_id(g) { st.land = build(g); }
    let land = &mut st.land;
    for k in 0..land.fog.len() {
        let s = z.seen[k] as f32;
        if s - land.fog[k] > 0.002 { land.fog[k] = (land.fog[k] + dt * 2.5).min(1.); } else if s < land.fog[k] { land.fog[k] = s; }
    }
    let land = &st.land;
    let t = w.time as f32;
    let fl = &FLORA[land.look];
    let c = cam(w);
    c.set();
    sky(CLEAR);
    bboxy450_wasm::guest::look(&bboxy450_wasm::Look {
        lines: 430.,
        blur: (13. / w.view_h).clamp(0.35, 1.2),
        focus: 0.024 * 199.,
        sky_rgb: HEMI_SKY as f32,
        ground_rgb: HEMI_GROUND as f32,
        hemi: HEMI,
        sun_rgb: MOON as f32,
        sun: MOON_I,
        sun_dir: MOON_DIR,
        shadow: 20.,
        ..Default::default()
    });
    let play = w.screen == PLAY;
    let h = &g.hero;
    let near_hero = |x: f32, y: f32, r: f32| play && ((x - h.x) as f64).hypot((y - h.y) as f64) < r as f64;
    let hat = |x: f32, y: f32| height_at(z, x, y);
    // what is on screen, with room for what stands tall
    let ppu = i.h / w.view_h;
    let on = |x: f32, y: f32| { let (sx, sy) = c.project([x, 0., y], i.w, i.h); sx > -ppu * 1.5 && sx < i.w + ppu * 1.5 && sy > -ppu * 1.5 && sy < i.h + ppu * 3.5 };

    // translucent discs: pools, fading discs, wind-ups
    let mut tints: Vec<Tint> = vec![];
    for p in g.pools() { tints.push(Tint { x: p.x, y: p.y, r: p.r, c: lin(el_color(p.el)), a: 0.16 + (t * 6.).sin() * 0.05 }); }
    for q in w.rings.iter().filter(|q| q.t > 0. && q.disc != 0) {
        let k = 1. - q.t.max(0.) / q.life;
        let r = q.r * (q.from + (1. - q.from) * k);
        let a = if q.from == 1. { 0.2 * (0.5 + k * 0.5) } else { 0.22 * (1. - k * 0.7) };
        tints.push(Tint { x: q.x, y: q.y, r, c: lin(q.rgb), a });
    }

    // the land
    let cw = land.w * S;
    let qs = 1. / S as f32;
    for ty in 0..land.h {
        for tx in 0..land.w {
            if !on(tx as f32 + 0.5, ty as f32 + 0.5) { continue; }
            for cy in 0..S {
                for cx in 0..S {
                    let (gx, gy) = (tx * S + cx, ty * S + cy);
                    let cell = land.cells[(gy * cw + gx) as usize];
                    let (px, pz) = ((gx as f32 + 0.5) * qs, (gy as f32 + 0.5) * qs);
                    let mut rgb = fogged(cell.rgb, vis(land, px, pz));
                    for d in &tints {
                        if (px - d.x) * (px - d.x) + (pz - d.y) * (pz - d.y) < d.r * d.r {
                            // three.js blends the lit ground with the disc's own colour; the ground here is lit after,
                            // so the disc's part is raised by what the light takes away
                            rgb = [0, 1, 2].map(|k| rgb[k] * (1. - d.a) + d.c[k] * d.a * 3.);
                        }
                    }
                    box3([px, cell.bot, pz], [qs, cell.top - cell.bot, qs], srgb(rgb), -1.);
                }
            }
            let v = vis(land, tx as f32 + 0.5, ty as f32 + 0.5);
            for b in &land.props[(ty * land.w + tx) as usize] {
                let (rgb, glow) = if v >= 0.999 { (b.rgb, b.glow) } else if b.glow > 0. { (b.rgb, b.glow * v * v) } else { (srgb(fogged(lin(b.rgb), v)), 0.) };
                if b.yaw == 0. { box3(b.p, b.s, rgb, glow); } else { box_yaw(b.p, b.s, rgb, glow, b.yaw); }
            }
        }
    }

    // things on the ground, and the lamps they carry
    struct Lamp { p: [f32; 3], rgb: u32, power: f32, seed: f32, hero: bool }
    let mut lamps: Vec<Lamp> = vec![];
    let sealed = is_sealed(g);
    for o in z.objects() {
        let big = o.big();
        let (px, pz) = (o.x as f32 + 0.5, if big { o.y as f32 } else { o.y as f32 + 0.5 });
        let gy = hat(px, pz) - 0.02;
        let mut lamp = |dx: f32, dy: f32, dz: f32, rgb: u32, power: f32| lamps.push(Lamp { p: [px + dx, gy + dy, pz + dz], rgb, power, seed: o.id as f32 * 13.7 + dx, hero: false });
        let used = o.used != 0;
        let fv = vis(land, px, pz);
        let shown = on(px, pz);
        let m1 = [U, U, U];
        let fogf = |b: &VBox| if b.glow > 0. { (b.rgb, b.glow * fv * fv) } else if fv >= 0.999 { (b.rgb, 0.) } else { (srgb(fogged(lin(b.rgb), fv)), 0.) };
        match o.kind {
            O_EXIT => {
                if shown { put(models::model("circle"), [px, gy, pz], m1, 0., fogf); }
                lamp(0., 0.7, 0., 0xc08aff, 7.);
                // the seal: a disc of light that breathes
                let (c, a) = (if sealed { 0xff3a4a } else { 0xc08aff }, 0.35 + (t * 3.).sin() * 0.15);
                if shown { for (sw, sd) in [(0.68, 0.4), (0.4, 0.68), (0.56, 0.56)] { box3([px, gy + 0.08, pz], [sw, 0.01, sd], c, a * 2. * fv * fv); } }
            }
            O_CHEST if used => {}
            _ => {
                let name = match o.kind { O_KEEP => "keep", O_MERCHANT => "merchant", O_GATE => "gate", O_SPRING => "spring", O_CHEST => "chest", O_CAMP => "camp", _ => "" };
                if o.kind == O_STONE {
                    let c = SHRINES[o.stat as usize].1;
                    if shown { put(models::model(&format!("stone:{c}")), [px, gy, pz], m1, 0., fogf); }
                    if !used { lamp(0., 0.6, 0.3, c, 5.); }
                } else if shown { put(models::model(name), [px, gy, pz], m1, 0., fogf); }
                match o.kind {
                    O_GATE => lamp(0., 0.7, 0.2, 0x7fe8ff, 6.),
                    O_SPRING if !used => lamp(0., 0.5, 0., 0x9fd8ff, 5.),
                    O_CAMP => {
                        let f = 0.85 + (t * 13.).sin() * 0.1 + (t * 7.3).sin() * 0.08;
                        if shown { put(models::model("flame"), [px, gy, pz], [U, U * f, U], 0., fogf); }
                        lamp(0., 0.5, 0., 0xff8a30, 8.);
                    }
                    O_KEEP => { lamp(0., 0.6, 1.2, 0xffb060, 10.); lamp(-1.3, 1.2, 0.5, 0xffa040, 4.); lamp(1.3, 1.2, 0.5, 0xffa040, 4.); }
                    O_MERCHANT => lamp(0.5, 0.8, 0.4, 0xffb45a, 6.),
                    O_CHEST => lamp(0., 0.5, 0.2, 0xffd060, 2.5),
                    _ => {}
                }
            }
        }
    }

    // the hero
    if play {
        let hy = hat(h.x, h.y);
        let step = if h.moving != 0 { (t * 13.).sin().abs() * 0.07 } else { 0. };
        let l = (w.lunge * core::f32::consts::PI).sin();
        let (fx, fz) = (h.face.cos(), h.face.sin());
        let s = 0.72 * U;
        let flash = w.flash > 0.25;
        let at = [h.x + fx * l * 0.25, hy + step, h.y + fz * l * 0.25];
        let name = format!("hero:{}", HEROES[h.cls as usize].key);
        // fallen, the hero lies down
        let sy = if h.dead != 0 { 0.25 } else { 1. };
        put(models::model(&name), at, [s, s * sy, s], core::f32::consts::FRAC_PI_2 - h.face, |b| if flash && b.glow == 0. { (mix(b.rgb, 0xff6a5a, 0.5), 0.) } else { (b.rgb, b.glow) });
        lamps.push(Lamp { p: [h.x, hy + 1., h.y], rgb: 0xffb060, power: 10., seed: 1., hero: true });
    }

    // foes
    for m in g.mobs[..g.nmobs as usize].iter().filter(|m| m.dead == 0) {
        let seen = seen(g, m.x, m.y) && near_hero(m.x, m.y, SIGHT + 2.);
        if !seen { continue; }
        let def = m.def();
        let s = 0.62 * (if def.size > 0. { def.size } else if def.tier >= 3 { 1.12 } else { 1. }) * if m.champ != NONE { 1.25 } else { 1. };
        let ph = m.id as f32 * 1.7;
        let y = hat(m.x, m.y);
        let lunge = w.lunges.iter().find(|q| q.0 == m.id && q.1 > 0.).map_or(0., |q| q.1);
        let ll = (lunge * core::f32::consts::PI).sin() * 0.3;
        let float = FLOATING.contains(&def.key) || FLOATING.contains(&name_of(def.key));
        let bob = if float { 0.3 + (t * 2.2 + ph).sin() * 0.08 } else if m.awake != 0 && m.st.frozen <= 0. { (t * 9. + ph).sin().abs() * 0.04 } else { 0. };
        let at = [m.x + m.face.cos() * ll, y + bob, m.y + m.face.sin() * ll];
        let flash = w.hit_flash.iter().any(|f| f.0 == m.id && f.1 > 0.);
        let frozen = m.st.frozen > 0.;
        let su = s * U;
        put(models::model(name_of(def.key)), at, [su, su, su], core::f32::consts::FRAC_PI_2 - m.face, |b| {
            if flash { return (0xffffff, 3.); }
            // ice: the original laid a pale, see-through box over a frozen foe
            if frozen && b.glow == 0. { return (srgb([0, 1, 2].map(|k| lin(b.rgb)[k] * 0.68 + [0.4, 0.85, 1.05][k] * 0.32 * 2.4)), 0.); }
            (b.rgb, b.glow)
        });
        if m.champ != NONE || m.boss != 0 {
            let (rc, rs) = if m.boss != 0 { (0xff3a4a, 1.6) } else { (0xffd24a, 1.) };
            put(models::model(&format!("ring:{rc}")), [m.x, y + 0.05, m.y], [rs * U, U, rs * U], t, plain);
        }
    }
    for d in w.dying.iter().filter(|d| d.t > 0.) {
        let k = (1. - d.t / DYING).clamp(0.001, 1.);
        let def = &FOES[d.key as usize];
        let s = 0.62 * (if def.size > 0. { def.size } else if def.tier >= 3 { 1.12 } else { 1. }) * if d.champ != NONE { 1.25 } else { 1. } * U;
        put(models::model(name_of(def.key)), [d.x, hat(d.x, d.y), d.y], [s * (1. + k * 0.3), s * (1. - k).max(0.01), s * (1. + k * 0.3)], core::f32::consts::FRAC_PI_2 - d.face, plain);
    }

    // things in flight
    for s in g.shots() {
        let sz = if s.hero != 0 { 0.16 } else { 0.2 };
        let c = if s.hero == 0 && s.el == NONE { 0xb264ff } else if s.el == NONE { 0xfff0d0 } else { el_color(s.el) };
        box3([s.x, hat(s.x, s.y) + 0.6 - sz / 2., s.y], [sz, sz, sz], c, if s.hero != 0 { 3.5 } else { 4.5 });
    }
    // what lies on the ground: sentries and drops
    for s in g.sentries() { put(models::model(&format!("sentry:{}", el_color(s.el))), [s.x, hat(s.x, s.y), s.y], [0.8 * U; 3], 0., plain); }
    for d in g.drops() {
        if !seen(g, d.x, d.y) { continue; }
        let y = hat(d.x, d.y) + 0.02;
        if d.gold > 0 { put(models::model("gold"), [d.x, y, d.y], [0.45 * U; 3], 0., plain); }
        else if d.potion != 0 { put(models::model(&format!("i:potion:{}", POTION.1)), [d.x, y, d.y], [0.5 * U; 3], 0., plain); }
        else {
            let r = d.item.rarity as usize;
            let s = 3.4 * U;
            box_yaw([d.x, y, d.y], [s, s, s], RARITY[r].1, if r == 0 { 0.9 } else { 2.4 }, t * 1.5);
        }
    }

    // rings that live a moment, and what the pointer is on
    for q in w.rings.iter().filter(|q| q.t > 0. && q.disc == 0) {
        let k = 1. - q.t / q.life;
        let r = q.r * (q.from + (1. - q.from) * k);
        ring(q.x, hat(q.x, q.y) + 0.12, q.y, r, q.rgb, 2.4 * 0.9 * (1. - k * 0.7));
    }
    if play && w.modal == M_NONE && !crate::view::over() {
        let (mob, obj, _) = under(w, i.x, i.y, i.w, i.h);
        let hover = if let Some(m) = mob { let m = &g.mobs[m]; Some((m.x, m.y, m.r + 0.25, 0xff5a4a)) }
            else if let Some(o) = obj { let o = &z.objects[o]; let big = o.big(); Some((o.x as f32 + 0.5, o.y as f32 + if big { 0. } else { 0.5 }, if big { 1.9 } else { 0.8 }, 0xffd060)) }
            else { None };
        if let Some((x, y, r, c)) = hover { ring(x, hat(x, y) + 0.09, y, r, c, 2.2); }
    }

    // sparks
    for s in w.sparks.iter().filter(|s| s.t > 0.) {
        let sz = s.size * (s.t / s.life * 2.).min(1.);
        box3([s.x, s.z - sz / 2., s.y], [sz, sz, sz], s.rgb, s.glow);
    }

    // what drifts in the air: one pool of specks that follows the camera
    let (mrgb, how) = fl.mote;
    let (sway, wander, lift, size) = match how { DRIFT => (0.25, 0.15, 0., 0.05), RISE => (0.2, 0.2, 0.7, 0.05), FALL => (0.5, 0.2, -0.9, 0.055), RAIN => (0.1, 0.05, -9., 0.03), _ => (0., 0., 0., 0.) };
    let want = lin(mrgb);
    let e = 1. - (-dt * 2.).exp();
    for k in 0..3 { st.mote_rgb[k] += (want[k] - st.mote_rgb[k]) * e; }
    let mc = srgb(st.mote_rgb);
    let tgt = c.target;
    for (n, p) in st.motes.iter_mut().enumerate() {
        let _ = n;
        p.y += lift * dt;
        p.x += (t * 0.7 + p.ph).sin() * sway * dt + if how == RAIN { -2.2 * dt } else { 0. };
        p.z += (t * 0.5 + p.ph * 1.3).cos() * wander * dt;
        if p.y > 5. { p.y -= 5.; } if p.y < 0. { p.y += 5.; } if p.x < -9. { p.x += 18.; } if p.x > 9. { p.x -= 18.; }
        let tw = if how == DRIFT { 0.4 + 0.6 * (t * 1.7 + p.ph).sin().max(0.) } else { 1. };
        let (sx, sy) = (size * tw, size * if how == RAIN { 9. } else { 1. } * tw);
        box3([tgt[0] + p.x, p.y + 0.2 - sy / 2., tgt[2] + p.z], [sx, sy, sx], mc, if how == FALL { 1.1 } else { 2.2 });
    }

    // the nine nearest lamps get real lights; a flash for lightning and blasts
    let (tx, tz) = (tgt[0], tgt[2]);
    let dist = |l: &Lamp| ((l.p[0] - tx) as f64).hypot((l.p[2] - tz) as f64) as f32;
    lamps.sort_by(|a, b| b.hero.cmp(&a.hero).then(dist(a).total_cmp(&dist(b))));
    for l in lamps.iter().take(9) {
        if !l.hero && dist(l) > 22. { continue; }
        let p = l.power * (0.86 + (t * 9. + l.seed).sin() * 0.07 + (t * 23. + l.seed * 3.).sin() * 0.05);
        light(l.p, l.rgb, p, 4.5 + l.power * 0.45, 1.6);
    }
    if w.fl[3] > 0. { light([w.fl[0], w.fl[1], w.fl[2]], w.fl_rgb, w.fl[3], 9., 1.4); }
}

fn mix(a: u32, b: u32, k: f32) -> u32 { let (a, b) = (lin(a), lin(b)); srgb([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k)) }
