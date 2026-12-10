// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve's src/zone.js and src/util.js (https://github.com/bboxy450/lanterndelve), themselves
// adapted from Lanternmarch's world.js (https://github.com/bboxy450/lanternmarch): terrain, roads and the path search.

//! A land as plain data: terrain, the things standing on it, where its foes wait, and how to walk across it.
//! No drawing here (view.rs draws it), so the tests can generate and walk lands natively.

use crate::data::*;

/// Seeded random numbers (mulberry32), bit for bit the original's. Every system takes this so a seed replays a run.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rng { pub s: u32 }
impl Rng {
    pub fn new(seed: u32) -> Rng { Rng { s: if seed == 0 { 1 } else { seed } } }
    pub fn next(&mut self) -> f64 {
        self.s = self.s.wrapping_add(0x6d2b79f5);
        let mut t = self.s;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.
    }
    pub fn int(&mut self, n: usize) -> usize { (self.next() * n as f64) as usize }
    pub fn range(&mut self, a: i32, b: i32) -> i32 { a + self.int((b - a + 1) as usize) as i32 }
    pub fn chance(&mut self, p: f64) -> bool { self.next() < p }
    pub fn f(&mut self) -> f32 { self.next() as f32 }
}

pub fn hash2(x: i32, y: i32, seed: i32) -> f64 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ (seed as u32).wrapping_mul(1274126177);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f64 / 4294967296.
}
fn smooth(t: f64) -> f64 { t * t * (3. - 2. * t) }
fn lerp(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
pub fn noise2(x: f64, y: f64, seed: i32) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(x - xi), smooth(y - yi));
    let (xi, yi) = (xi as i32, yi as i32);
    lerp(lerp(hash2(xi, yi, seed), hash2(xi + 1, yi, seed), fx), lerp(hash2(xi, yi + 1, seed), hash2(xi + 1, yi + 1, seed), fx), fy)
}
pub fn fbm(mut x: f64, mut y: f64, seed: i32, oct: i32) -> f64 {
    let (mut v, mut a, mut n) = (0., 0.5, 0.);
    for i in 0..oct { v += a * noise2(x, y, seed + i * 17); n += a; x *= 2.03; y *= 2.03; a *= 0.5; }
    v / n
}

pub const GRASS: u8 = 0;
pub const ROAD: u8 = 1;
pub const DIRT: u8 = 2;
pub const WATERT: u8 = 3;
pub const ROCK: u8 = 4;
pub const TREES: u8 = 5;
pub fn passable(t: u8) -> bool { t < 3 }
const DIRS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

// What stands on the ground. Every kind fills its tile; the keep fills three by two.
pub const O_KEEP: u8 = 0;
pub const O_MERCHANT: u8 = 1;
pub const O_GATE: u8 = 2;
pub const O_EXIT: u8 = 3;
pub const O_CHEST: u8 = 4;
pub const O_STONE: u8 = 5;
pub const O_SPRING: u8 = 6;
pub const O_CAMP: u8 = 7;
/// [name, tip, big]
pub const KINDS: [(&str, &str, bool); 8] = [
    ("Wardens' Keep", "Home. Rest here and your wounds close.", true),
    ("Quartermaster", "Sells draughts, buys what you do not want, and keeps a crate of things unseen.", false),
    ("Waygate", "Step through to any land you have reached.", false),
    ("The way on", "The road to the next land.", false),
    ("Chest", "Something is in it.", false),
    ("Shrine", "It lends its strength for a minute.", false),
    ("Moonwell", "Drink: your life is made whole.", false),
    ("Campfire", "Warm, and nothing more.", false),
];

/// The largest land: every map is held in arrays of this size.
pub const MW: usize = 58;
pub const MT: usize = MW * MW;
pub const MAX_OBJ: usize = 16;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obj { pub kind: u8, pub x: u8, pub y: u8, pub to: u8, pub stat: u8, pub used: u8, pub id: u8, pub _p: u8, pub far: f32 }
impl Obj { pub fn big(&self) -> bool { KINDS[self.kind as usize].2 } }

/// One land: its tiles, what stands on them, and where you come in.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Zone {
    pub key: u8, pub safe: u8, pub w: u8, pub h: u8, pub lvl: u32,
    pub spawn: [f32; 2],
    /// The warden's spot and key (`NONE` when the land has none).
    pub boss: [f32; 2], pub boss_key: u8, pub nobj: u8, pub _p: [u8; 2],
    pub objects: [Obj; MAX_OBJ],
    pub ty: [u8; MT],
    /// Height of the ground, 0 to 255.
    pub ht: [u8; MT],
    pub block: [u8; MT],
    /// What the hero has seen: the fog lifts as the lantern passes.
    pub seen: [u8; MT],
}
impl Zone {
    pub fn w(&self) -> i32 { self.w as i32 }
    pub fn h(&self) -> i32 { self.h as i32 }
    pub fn inside(&self, x: i32, y: i32) -> bool { x >= 0 && y >= 0 && x < self.w() && y < self.h() }
    pub fn idx(&self, x: i32, y: i32) -> usize { (y * self.w() + x) as usize }
    pub fn blocked(&self, x: i32, y: i32) -> bool { !self.inside(x, y) || self.block[self.idx(x, y)] == 1 }
    /// Can a body of radius r stand with its middle at (x, y)?
    pub fn fits(&self, x: f32, y: f32, r: f32) -> bool {
        !self.blocked((x - r).floor() as i32, (y - r).floor() as i32) && !self.blocked((x + r).floor() as i32, (y - r).floor() as i32)
            && !self.blocked((x - r).floor() as i32, (y + r).floor() as i32) && !self.blocked((x + r).floor() as i32, (y + r).floor() as i32)
    }
    /// Does a thing in flight get from a to b? Rock and trees stop it; water does not.
    pub fn clear_shot(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        let n = (((x1 - x0) as f64).hypot((y1 - y0) as f64) * 3.).ceil() as i32;
        for i in 1..n {
            let x = (x0 + (x1 - x0) * i as f32 / n as f32).floor() as i32;
            let y = (y0 + (y1 - y0) * i as f32 / n as f32).floor() as i32;
            if !self.inside(x, y) || self.ty[self.idx(x, y)] > WATERT { return false; }
        }
        true
    }
    pub fn objects(&self) -> &[Obj] { &self.objects[..self.nobj as usize] }
}

/// A min-heap of (distance, tile), pushed and popped exactly as the original's.
struct Heap { d: Vec<f32>, i: Vec<i32> }
impl Heap {
    fn push(&mut self, d: f32, i: i32) {
        let mut k = self.d.len();
        self.d.push(d); self.i.push(i);
        while k > 0 { let p = (k - 1) >> 1; if self.d[p] <= d { break; } self.d[k] = self.d[p]; self.i[k] = self.i[p]; k = p; }
        self.d[k] = d; self.i[k] = i;
    }
    fn pop(&mut self) -> (f32, i32) {
        let top = (self.d[0], self.i[0]);
        let (d, i) = (self.d.pop().unwrap(), self.i.pop().unwrap());
        let n = self.d.len();
        if n > 0 {
            let mut k = 0;
            loop {
                let mut c = 2 * k + 1;
                if c >= n { break; }
                if c + 1 < n && self.d[c + 1] < self.d[c] { c += 1; }
                if self.d[c] >= d { break; }
                self.d[k] = self.d[c]; self.i[k] = self.i[c]; k = c;
            }
            self.d[k] = d; self.i[k] = i;
        }
        top
    }
}
/// Cheapest walks from one tile over `open(x, y)` tiles, eight ways, never cutting a corner. Stops past `far`.
pub fn walks(w: i32, h: i32, sx: i32, sy: i32, open: &dyn Fn(i32, i32) -> bool, far: f32, cost: Option<&dyn Fn(i32, i32) -> f64>) -> (Vec<f32>, Vec<i32>) {
    let n = (w * h) as usize;
    let (mut dist, mut prev) = (vec![f32::INFINITY; n], vec![-1i32; n]);
    let mut heap = Heap { d: Vec::with_capacity(256), i: Vec::with_capacity(256) };
    dist[(sy * w + sx) as usize] = 0.;
    heap.push(0., sy * w + sx);
    while !heap.d.is_empty() {
        let (d, i) = heap.pop();
        if d > dist[i as usize] || d > far { continue; }
        let (x, y) = (i % w, i / w);
        for (dx, dy) in DIRS {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w || ny >= h || !open(nx, ny) { continue; }
            if dx != 0 && dy != 0 && (!open(x + dx, y) || !open(x, y + dy)) { continue; }
            let step = cost.map_or(1., |c| c(nx, ny)) * if dx != 0 && dy != 0 { 1.41 } else { 1. };
            let nd = (d as f64 + step) as f32;
            let ni = ny * w + nx;
            if nd < dist[ni as usize] { dist[ni as usize] = nd; prev[ni as usize] = i; heap.push(nd, ni); }
        }
    }
    (dist, prev)
}

/// The way from (sx, sy) to (tx, ty) as tiles. A blocked goal is swapped for the open tile nearest it.
pub fn find_path(z: &Zone, sx: f32, sy: f32, tx: f32, ty: f32) -> Option<Vec<u16>> {
    let (w, h) = (z.w(), z.h());
    let (sx, sy) = (sx.floor() as i32, sy.floor() as i32);
    let (tx, ty) = ((tx.floor() as i32).clamp(0, w - 1), (ty.floor() as i32).clamp(0, h - 1));
    if !z.inside(sx, sy) { return None; }
    let (dist, prev) = walks(w, h, sx, sy, &|x, y| z.block[(y * w + x) as usize] == 0, f32::INFINITY, None);
    let mut goal = ty * w + tx;
    if dist[goal as usize] == f32::INFINITY { // nearest reachable tile to the goal
        let (mut best, mut bd) = (-1, f64::INFINITY);
        for y in (ty - 6).max(0)..=(ty + 6).min(h - 1) {
            for x in (tx - 6).max(0)..=(tx + 6).min(w - 1) {
                let i = (y * w + x) as usize;
                let d = ((x - tx) as f64).hypot((y - ty) as f64) + dist[i] as f64 * 0.01;
                if dist[i] < f32::INFINITY && d < bd { bd = d; best = i as i32; }
            }
        }
        if best < 0 { return None; }
        goal = best;
    }
    let mut out = vec![];
    let mut i = goal;
    while i >= 0 && i != sy * w + sx { out.push(i as u16); i = prev[i as usize]; }
    out.reverse();
    Some(out)
}
/// How far every tile near (x, y) is from it on foot: what foes follow to reach the hero.
pub fn flow_from(z: &Zone, x: f32, y: f32, far: f32, out: &mut [f32; MT]) {
    let w = z.w();
    let (dist, _) = walks(w, z.h(), x.floor() as i32, y.floor() as i32, &|a, b| z.block[(b * w + a) as usize] == 0, far, None);
    out.fill(f32::INFINITY);
    out[..dist.len()].copy_from_slice(&dist);
}

pub fn footprint(o: &Obj) -> Vec<(i32, i32)> {
    if !o.big() { return vec![(o.x as i32, o.y as i32)]; }
    let mut out = vec![];
    for dy in -1..=0 { for dx in -1..=1 { out.push((o.x as i32 + dx, o.y as i32 + dy)); } }
    out
}

/// Where a pack waits: its middle, its foes, and whether its first is a champion.
#[derive(Clone, Debug, PartialEq)]
pub struct Pack { pub x: f32, pub y: f32, pub keys: Vec<u8>, pub champ: bool }

/// Build a land. One seed always gives one land.
pub fn gen_zone(key: u8, seed: u32, depth: u32) -> (Box<Zone>, Vec<Pack>) {
    let def = &LANDS[key as usize];
    let home = def.safe;
    let (w, h): (i32, i32) = if home { (28, 24) } else { (58, 58) };
    // ORDER.indexOf(key) in the original is key - 1 (the keep is not on the road: -1).
    let order = key as i32 - 1;
    let mut rng = Rng::new(seed ^ ((order + 2) as u32).wrapping_mul(0x9e3779b1));
    let mut z: Box<Zone> = unsafe { Box::new(core::mem::zeroed()) };
    z.key = key; z.safe = home as u8; z.w = w as u8; z.h = h as u8; z.boss_key = NONE;
    z.lvl = def.lvl + depth * DEPTH_LEVELS;
    let idx = |x: i32, y: i32| (y * w + x) as usize;
    let s1 = rng.int(1_000_000) as i32;
    let s2 = rng.int(1_000_000) as i32;
    let [water, rock, trees, dirt] = def.land;
    let mut height = vec![0f64; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let edge = x.min(y).min(w - 1 - x).min(h - 1 - y);
            let e = fbm(x as f64 / 9., y as f64 / 9., s1, 4);
            let m = fbm(x as f64 / 6. + 40., y as f64 / 6. + 40., s2, 3);
            let mut t = GRASS;
            if e < water { t = WATERT } else if e > rock { t = ROCK } else if m > trees { t = TREES } else if m < dirt { t = DIRT }
            if edge < 2 { t = if edge == 0 || hash2(x, y, s1) < 0.7 { if home { TREES } else { ROCK } } else { t }; } // a rim, so nothing walks off the slab
            if home && edge >= 2 && t != DIRT { t = if edge < 4 && hash2(x, y, s2) < 0.5 { TREES } else { GRASS }; }
            z.ty[idx(x, y)] = t;
            height[idx(x, y)] = if t == ROCK { e.max(0.72) } else { e };
        }
    }
    let clear = |z: &mut Zone, height: &mut Vec<f64>, cx: i32, cy: i32, r: i32| {
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                if x > 1 && y > 1 && x < w - 2 && y < h - 2 && ((x - cx) as f64).hypot((y - cy) as f64) <= r as f64 + 0.5 { z.ty[idx(x, y)] = GRASS; height[idx(x, y)] = 0.5; }
            }
        }
    };
    let flip = order >= 0 && order % 2 == 1;
    let start = if home { (14, 12) } else { (if flip { w - 8 } else { 7 }, h - 8) };
    let end = if home { (14, 20) } else { (if flip { 8 } else { w - 9 }, 8) };
    clear(&mut z, &mut height, start.0, start.1, if home { 8 } else { 4 });
    clear(&mut z, &mut height, end.0, end.1, if home { 2 } else { 6 });
    // the road: cheapest over the raw land through two bends, so it winds
    let stops: Vec<(i32, i32)> = if home { vec![start, end] } else {
        let a = (rng.range(14, w - 15), rng.range(h >> 1, h - 14));
        let b = (rng.range(14, w - 15), rng.range(12, h >> 1));
        vec![start, a, b, end]
    };
    for k in 0..stops.len() - 1 {
        let ty = z.ty;
        let road_cost = |x: i32, y: i32| -> f64 {
            let t = ty[idx(x, y)];
            (if x < 2 || y < 2 || x > w - 3 || y > h - 3 { 30. } else { 0. })
                + match t { ROAD => 0.35, WATERT => 9., ROCK => 8., TREES => 3., _ => 1. }
                + hash2(x, y, s1) * 1.5
        };
        let (_, prev) = walks(w, h, stops[k].0, stops[k].1, &|_, _| true, f32::INFINITY, Some(&road_cost));
        let mut i = idx(stops[k + 1].0, stops[k + 1].1) as i32;
        while i >= 0 {
            for (dx, dy) in [(0, 0), (1, 0), (0, 1)] {
                let j = (i + dx + dy * w) as usize;
                if j < (w * h) as usize && z.ty[j] != ROAD {
                    z.ty[j] = if dx != 0 || dy != 0 { if passable(z.ty[j]) { z.ty[j] } else { DIRT } } else { ROAD };
                    height[j] = height[j].max(0.42).min(0.58);
                }
            }
            i = prev[i as usize];
        }
    }
    for i in 0..(w * h) as usize { z.block[i] = if passable(z.ty[i]) { 0 } else { 1 }; }
    z.spawn = [start.0 as f32 + 0.5, start.1 as f32 + 0.5];

    let reach_of = |z: &Zone| walks(w, h, start.0, start.1, &|x, y| z.block[idx(x, y)] == 0, f32::INFINITY, None).0;
    let mut reach = reach_of(&z);
    fn add(z: &mut Zone, mut o: Obj) {
        let w = z.w();
        o.id = z.nobj;
        for (x, y) in footprint(&o) {
            let i = (y * w + x) as usize;
            z.block[i] = 1;
            if !passable(z.ty[i]) { z.ty[i] = GRASS; }
        }
        z.objects[z.nobj as usize] = o;
        z.nobj += 1;
    }
    let obj = |kind: u8, x: i32, y: i32| Obj { kind, x: x as u8, y: y as u8, to: NONE, stat: NONE, used: 0, id: 0, _p: 0, far: 0. };
    let free = |z: &Zone, reach: &Vec<f32>, x: i32, y: i32, gap: i32| {
        x > 2 && y > 2 && x < w - 3 && y < h - 3 && reach[idx(x, y)] < f32::INFINITY && z.block[idx(x, y)] == 0
            && ((x - start.0) as f64).hypot((y - start.1) as f64) > 1.5
            && !z.objects().iter().any(|o| (o.x as i32 - x).abs().max((o.y as i32 - y).abs()) < gap)
    };
    let near = |rng: &mut Rng, z: &Zone, reach: &Vec<f32>, cx: i32, cy: i32, r: i32, gap: i32| {
        for _ in 0..400 {
            let x = cx + rng.range(-r, r);
            let y = cy + rng.range(-r, r);
            if free(z, reach, x, y, gap) && z.ty[idx(x, y)] != ROAD { return Some((x, y)); }
        }
        None
    };
    let anywhere = |rng: &mut Rng, z: &Zone, reach: &Vec<f32>, gap: i32, far: f32| {
        for _ in 0..3000 {
            let x = rng.int(w as usize) as i32;
            let y = rng.int(h as usize) as i32;
            if free(z, reach, x, y, gap) && reach[idx(x, y)] > far && z.ty[idx(x, y)] != ROAD { return Some((x, y)); }
        }
        None
    };

    if home {
        add(&mut z, obj(O_KEEP, 14, 8));
        add(&mut z, obj(O_MERCHANT, 8, 12));
        add(&mut z, obj(O_GATE, 20, 12));
        add(&mut z, obj(O_CAMP, 11, 15));
        add(&mut z, Obj { to: VALE, ..obj(O_EXIT, end.0, end.1) });
        for i in 0..(w * h) as usize { z.ht[i] = (height[i].clamp(0., 1.) * 255.) as u8; }
        return (z, vec![]);
    }
    if let Some((x, y)) = near(&mut rng, &z, &reach, start.0, start.1, 3, 2) { add(&mut z, obj(O_GATE, x, y)); }
    let next = if (key as usize) + 1 < LANDS.len() { key + 1 } else { KEEP };
    add(&mut z, Obj { to: next, ..obj(O_EXIT, end.0, end.1 - 2) });
    if !def.boss.is_empty() { z.boss = [end.0 as f32 + 0.5, end.1 as f32 + 1.5]; z.boss_key = foe(def.boss); }
    for _ in 0..6 { if let Some((x, y)) = anywhere(&mut rng, &z, &reach, 4, 10.) { add(&mut z, obj(O_CHEST, x, y)); } }
    for _ in 0..3 { if let Some((x, y)) = anywhere(&mut rng, &z, &reach, 5, 12.) { let stat = rng.int(3) as u8; add(&mut z, Obj { stat, ..obj(O_STONE, x, y) }); } }
    for _ in 0..2 { if let Some((x, y)) = anywhere(&mut rng, &z, &reach, 5, 14.) { add(&mut z, obj(O_SPRING, x, y)); } }
    reach = reach_of(&z); // the things just placed are walls now
    // packs: on the road every so often, so the way on is always contested, and scattered over the rest
    let mut packs: Vec<Pack> = vec![];
    let far = |packs: &Vec<Pack>, x: i32, y: i32, d: f64| {
        ((x - start.0) as f64).hypot((y - start.1) as f64) > d && ((x - end.0) as f64).hypot((y - end.1) as f64) > 7.
            && !packs.iter().any(|p| (p.x as f64 - x as f64).hypot(p.y as f64 - y as f64) < 6.)
    };
    let pack = |rng: &mut Rng, packs: &mut Vec<Pack>, x: i32, y: i32| {
        let grp = def.groups[rng.int(def.groups.len())];
        let mut keys = vec![];
        for k in grp.iter() { let n = rng.range(1, 2); for _ in 0..n { keys.push(foe(k)); } }
        let champ = rng.chance(0.14 + 0.05 * depth as f64);
        packs.push(Pack { x: x as f32 + 0.5, y: y as f32 + 0.5, keys, champ });
    };
    let mut road: Vec<(i32, i32)> = vec![];
    for y in 0..h { for x in 0..w { if z.ty[idx(x, y)] == ROAD && reach[idx(x, y)] < f32::INFINITY { road.push((x, y)); } } }
    road.sort_by(|a, b| reach[idx(a.0, a.1)].partial_cmp(&reach[idx(b.0, b.1)]).unwrap());
    for (x, y) in road { if far(&packs, x, y, 9.) && z.block[idx(x, y)] == 0 { pack(&mut rng, &mut packs, x, y); } }
    let mut n = 0;
    while n < 4000 && packs.len() < 26 {
        let x = rng.int(w as usize) as i32;
        let y = rng.int(h as usize) as i32;
        if reach[idx(x, y)] < f32::INFINITY && z.block[idx(x, y)] == 0 && far(&packs, x, y, 10.) { pack(&mut rng, &mut packs, x, y); }
        n += 1;
    }
    for i in 0..(w * h) as usize { z.ht[i] = (height[i].clamp(0., 1.) * 255.) as u8; }
    (z, packs)
}
