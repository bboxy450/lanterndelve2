// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve (https://github.com/bboxy450/lanterndelve), src/sim.js: auto-cast, ring melee,
// element reactions and hordes, retold as a bboxy450-wasm cartridge.

//! The rules: one frame of play, striking, reactions, skills, cards and the built-in player.

use crate::data::*;
use crate::view;
use bboxy450_wasm::guest::*;

pub const MAX_FOES: usize = 240;
pub const MAX_SHOTS: usize = 160;
pub const MAX_ZONES: usize = 12;
pub const MAX_ORBS: usize = 200;
pub const MAX_FX: usize = 96;
pub const MAX_SENTRIES: usize = 4;

/// The screens: choosing a hero, playing, choosing a card, fallen.
pub const TITLE: u32 = 0;
pub const PLAY: u32 = 1;
pub const CARDS: u32 = 2;
pub const FALLEN: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foe { pub x: f32, pub z: f32, pub hp: f32, pub max: f32, pub kind: u32, pub alive: u32, pub hit: f32, pub atk: f32, pub marks: [f32; MARKS], pub burn: f32, pub poison: f32, pub power: f32, pub move_t: f32, pub tick: f32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Shot { pub x: f32, pub z: f32, pub vx: f32, pub vz: f32, pub t: f32, pub dmg: f32, pub el: u8, pub mark: u8, pub foe: u8, pub pierce: u8, pub amt: f32, pub splash: f32, pub alive: u32, pub last: i32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Zone { pub x: f32, pub z: f32, pub r: f32, pub t: f32, pub tick: f32, pub dmg: f32, pub el: u32, pub mark: u32, pub amt: f32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Orb { pub x: f32, pub z: f32, pub xp: f32, pub alive: u32 }

/// Something seen for a moment: a ring, a flash, a line.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fx { pub x: f32, pub z: f32, pub x2: f32, pub z2: f32, pub r: f32, pub t: f32, pub max: f32, pub rgb: u32, pub kind: u32 }
pub const RING: u32 = 1;
pub const LINE: u32 = 2;
pub const DISC: u32 = 3;
/// A warden winding up: a red ring that hurts when it closes.
pub const WIND: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sentry { pub x: f32, pub z: f32, pub t: f32, pub cd: f32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Card { pub kind: u32, pub idx: u32 }
pub const SKILL_CARD: u32 = 0;
pub const PERK_CARD: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct World {
    pub seed: u32,
    pub screen: u32,
    pub bot: u32,
    pub idle: f32,
    pub t: f32,
    pub land_t: f32,
    pub land: u32,
    pub hero: u32,
    pub x: f32,
    pub z: f32,
    pub fx_dir: f32,
    pub fz_dir: f32,
    pub life: f32,
    pub max_life: f32,
    pub level: u32,
    pub xp: f32,
    pub kills: u32,
    pub hurt: f32,
    pub swing: f32,
    pub spawn: f32,
    pub wave: u32,
    pub warden: i32,
    pub ranks: [u32; 4],
    pub cds: [f32; 4],
    pub perks: [u32; 10],
    pub ward: f32,
    pub cloud: f32,
    pub cloud_tick: f32,
    pub venom: f32,
    pub haste: f32,
    pub cards: [Card; 3],
    pub pending: u32,
    pub banner: f32,
    pub foes: [Foe; MAX_FOES],
    pub shots: [Shot; MAX_SHOTS],
    pub zones: [Zone; MAX_ZONES],
    pub orbs: [Orb; MAX_ORBS],
    pub fx: [Fx; MAX_FX],
    pub sentries: [Sentry; MAX_SENTRIES],
}

static mut WORLD: World = unsafe { core::mem::zeroed() };
bboxy450_wasm::state!(WORLD);

#[unsafe(link_section = "bboxy")]
#[used]
static META: [u8; 47] = *br#"{"title": "Lanterndelve 2", "w": 960, "h": 600}"#;

pub fn world() -> &'static mut World { unsafe { &mut *core::ptr::addr_of_mut!(WORLD) } }

pub fn rand(w: &mut World) -> f32 {
    w.seed ^= w.seed << 13;
    w.seed ^= w.seed >> 17;
    w.seed ^= w.seed << 5;
    (w.seed & 0xffffff) as f32 / 16777216.
}

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    let w = world();
    let seed = if w.seed == 0 { 0x9e3779b9 } else { w.seed };
    *w = unsafe { core::mem::zeroed() };
    w.seed = seed;
    w.screen = TITLE;
}

/// Start a run with hero `h`.
pub fn begin(w: &mut World, h: u32, bot: bool) {
    let seed = w.seed;
    *w = unsafe { core::mem::zeroed() };
    w.seed = seed;
    w.hero = h;
    w.bot = bot as u32;
    w.screen = PLAY;
    w.level = 1;
    w.ranks[0] = 1;
    w.max_life = HEROES[h as usize].life;
    w.life = w.max_life;
    w.warden = -1;
    w.fz_dir = 1.;
    w.banner = 3.;
    log(&format!("begin {}", HEROES[h as usize].name));
}

#[unsafe(no_mangle)]
pub extern "C" fn frame(dt: f32) {
    let w = world();
    let i = input();
    let dt = dt.clamp(0., 0.05);
    let touched = i.tap != 0 || any_key();
    match w.screen {
        TITLE => {
            w.idle += dt;
            let pick = (0..4).find(|&k| key(b'1' as u32 + k)).or_else(|| if i.tap != 0 { view::hero_at(&i) } else { None });
            if let Some(h) = pick { begin(w, h, false); } else if w.idle > 3. { let h = (rand(w) * 4.) as u32 % 4; begin(w, h, true); }
        }
        PLAY => {
            if w.bot != 0 && touched { init(); } else { step(w, dt, &i); }
        }
        CARDS => {
            if w.bot != 0 && touched && !(1..=3).any(|k| key(b'0' as u32 + k)) { init(); } else {
                w.idle += dt;
                let pick = (0..3).find(|&k| key(b'1' as u32 + k)).or_else(|| if i.tap != 0 { view::card_at(&i) } else { None });
                let pick = pick.or_else(|| if w.bot != 0 && w.idle > 0.6 { Some(bot_card(w)) } else { None });
                if let Some(k) = pick { take(w, k as usize); }
            }
        }
        _ => {
            w.idle += dt;
            if (w.bot == 0 && touched && w.idle > 1.) || (w.bot != 0 && w.idle > 4.) { init(); }
        }
    }
    view::draw(w, &i);
}

fn any_key() -> bool {
    [key::SPACE, key::ENTER, key::LEFT, key::RIGHT, key::UP, key::DOWN].iter().any(|&k| key(k)) || b"wasd".iter().any(|&c| key(c as u32))
}

// --- the hero's numbers --------------------------------------------------------------------------------------
fn perk(w: &World, p: usize) -> f32 { w.perks[p] as f32 }
pub fn power(w: &World) -> f32 {
    POWER * HEROES[w.hero as usize].dmg * (1. + 0.08 * (w.level - 1) as f32) * (1. + 0.12 * perk(w, EDGE))
}
fn area(w: &World) -> f32 { 1. + 0.15 * perk(w, REACH) }
fn cd_mult(w: &World) -> f32 { (1. - 0.07 * perk(w, FOCUS)).max(0.4) }
fn guard(w: &World) -> f32 {
    let mut g = 1. - 0.06 * perk(w, GUARD);
    if w.hero == 2 && w.ranks[1] > 0 { g *= 1. - (0.1 + 0.02 * (w.ranks[1] - 1) as f32); }
    if w.ward > 0. { g *= 0.4; }
    g.max(0.15)
}
fn speed(w: &World) -> f32 { 5.0 * (1. + 0.08 * perk(w, STRIDE)) * if w.haste > 0. { 1.4 } else { 1. } }
fn rank_mult(r: u32) -> f32 { 1. + 0.15 * (r.max(1) - 1) as f32 }

// --- one frame of play ---------------------------------------------------------------------------------------
fn step(w: &mut World, dt: f32, i: &bboxy450_wasm::RawInput) {
    w.t += dt;
    w.land_t += dt;
    w.banner = (w.banner - dt).max(0.);
    w.hurt = (w.hurt - dt).max(0.);
    for t in [&mut w.ward, &mut w.cloud, &mut w.venom, &mut w.haste] { *t = (*t - dt).max(0.); }

    // Where to go: keys, the pointer, or the bot.
    let (mut dx, mut dz) = (0f32, 0f32);
    if w.bot != 0 {
        (dx, dz) = bot_move(w);
    } else {
        if key(b'a' as u32) || key(key::LEFT) { dx -= 1.; }
        if key(b'd' as u32) || key(key::RIGHT) { dx += 1.; }
        if key(b'w' as u32) || key(key::UP) { dz -= 1.; }
        if key(b's' as u32) || key(key::DOWN) { dz += 1.; }
        if i.down != 0 && dx == 0. && dz == 0. {
            let (px, pz) = (i.x - i.w / 2., (i.y - i.h * 0.55) * 1.5);
            if px.hypot(pz) > 12. { dx = px; dz = pz; }
        }
    }
    let len = dx.hypot(dz);
    if len > 0. {
        let v = speed(w) * dt / len;
        w.x += dx * v;
        w.z += dz * v;
        w.fx_dir = dx / len;
        w.fz_dir = dz / len;
    }
    w.life = (w.life + perk(w, MEND) * dt).min(w.max_life);

    spawn(w, dt);
    foes(w, dt);
    shots(w, dt);
    zones(w, dt);
    plain_attack(w, dt);
    cast(w, dt);
    sentries(w, dt);
    orbs(w, dt);
    for f in w.fx.iter_mut().filter(|f| f.t > 0.) { f.t -= dt; }

    if w.life <= 0. {
        w.life = 0.;
        w.screen = FALLEN;
        w.idle = 0.;
        log(&format!("fallen level {} t {} kills {} land {}", w.level, w.t as u32, w.kills, w.land));
    } else if w.pending > 0 {
        deal(w);
    }
}

fn spawn(w: &mut World, dt: f32) {
    let land = &LANDS[w.land as usize % LANDS.len()];
    if w.warden < 0 && w.land_t > WARDEN_AFTER {
        let a = rand(w) * core::f32::consts::TAU;
        let (x, z) = (w.x + a.cos() * 12., w.z + a.sin() * 12.);
        w.warden = add_foe(w, land.warden, x, z, 1. + 0.25 * land.level).map_or(-2, |k| k as i32);
        w.banner = 3.;
        log(&format!("warden {} t {}", FOES[land.warden].name, w.t as u32));
    }
    w.spawn -= dt;
    if w.spawn > 0. { return; }
    w.wave += 1;
    let alive = w.foes.iter().filter(|f| f.alive != 0).count();
    w.spawn = (2.4 - w.land_t * 0.006).max(1.0);
    if alive > 60 { return; }
    let n = 2 + (w.land_t / 30.) as usize;
    let lvl = land.level + (w.wave / 8) as f32;
    let a0 = rand(w) * core::f32::consts::TAU;
    for k in 0..n {
        let a = a0 + (k as f32 / n as f32) * 1.6 + rand(w) * 0.3;
        let r = 14. + rand(w) * 3.;
        let kind = land.foes[(rand(w) * land.foes.len() as f32) as usize % land.foes.len()];
        add_foe(w, kind, w.x + a.cos() * r, w.z + a.sin() * r, 1. + 0.12 * (lvl - 1.));
    }
}

fn add_foe(w: &mut World, kind: usize, x: f32, z: f32, power: f32) -> Option<usize> {
    let k = w.foes.iter().position(|f| f.alive == 0)?;
    let hp = FOES[kind].hp * power * if FOES[kind].ai == Ai::Warden { 2.2 } else { 1. };
    w.foes[k] = Foe { x, z, hp, max: hp, kind: kind as u32, alive: 1, hit: 0., atk: 1., marks: [0.; MARKS], burn: 0., poison: 0., power, move_t: 0., tick: 0.5 };
    Some(k)
}

fn foes(w: &mut World, dt: f32) {
    let (hx, hz) = (w.x, w.z);
    for k in 0..MAX_FOES {
        if w.foes[k].alive == 0 { continue; }
        let kind = &FOES[w.foes[k].kind as usize];
        // Marks run down; Burn and Poison bite every half second.
        {
            let f = &mut w.foes[k];
            f.hit = (f.hit - dt).max(0.);
            for m in f.marks.iter_mut() { *m = (*m - dt).max(0.); }
            f.tick -= dt;
        }
        if w.foes[k].tick <= 0. {
            w.foes[k].tick = 0.5;
            let dot = if w.foes[k].marks[BURN] > 0. { w.foes[k].burn * 0.5 } else { 0. } + if w.foes[k].marks[POISON] > 0. { w.foes[k].poison * 0.5 } else { 0. };
            if dot > 0. { hurt(w, k, dot); }
            if w.foes[k].alive == 0 { continue; }
        }
        let f = &mut w.foes[k];
        if f.marks[FROZEN] > 0. { continue; }
        let (dx, dz) = (hx - f.x, hz - f.z);
        let d = dx.hypot(dz).max(0.01);
        let mut spd = kind.spd * if f.marks[CHILL] > 0. { 0.55 } else { 1. };
        let reach = 0.55 + kind.size * 0.5;
        f.atk -= dt;
        f.move_t += dt;
        let mut fire_shot = false;
        let mut bite = false;
        match kind.ai {
            Ai::Ranged => {
                if d > 7. { f.x += dx / d * spd * dt; f.z += dz / d * spd * dt; } else if d < 5. { f.x -= dx / d * spd * 0.6 * dt; f.z -= dz / d * spd * 0.6 * dt; }
                if d < 9. && f.atk <= 0. { f.atk = 2.2; fire_shot = true; }
            }
            _ => {
                if kind.ai == Ai::Charge && d < 6. { spd *= 1.8; }
                if d > reach { f.x += dx / d * spd * dt; f.z += dz / d * spd * dt; } else if f.atk <= 0. { f.atk = 1.; bite = true; }
            }
        }
        let weak = if f.marks[WEAK] > 0. { 0.75 } else { 1. };
        let dmg = kind.dmg * f.power * weak;
        let (fx, fz) = (f.x, f.z);
        if bite { hero_hurt(w, dmg); }
        if fire_shot { foe_shot(w, fx, fz, (dx / d, dz / d), dmg, kind.el); }
        if kind.ai == Ai::Warden && w.foes[k].move_t > 5. {
            w.foes[k].move_t = 0.;
            if rand(w) < 0.5 {
                fx_add(w, Fx { x: fx, z: fz, x2: 0., z2: 0., r: 3.8, t: 1.2, max: 1.2, rgb: 0xff3030, kind: WIND });
            } else {
                for n in 0..7 {
                    let a = dz.atan2(dx) + (n as f32 - 3.) * 0.22;
                    foe_shot(w, fx, fz, (a.cos(), a.sin()), dmg * 0.8, kind.el);
                }
            }
        }
    }
    // A warden's ring closes: whoever is inside when it does is hurt.
    for n in 0..MAX_FX {
        let f = w.fx[n];
        if f.kind == WIND && f.t > 0. && f.t <= dt + 1e-4 {
            if (w.x - f.x).hypot(w.z - f.z) < f.r { hero_hurt(w, 22. * (1. + 0.25 * LANDS[w.land as usize % 7].level)); }
            fx_add(w, Fx { x: f.x, z: f.z, x2: 0., z2: 0., r: f.r, t: 0.3, max: 0.3, rgb: 0xff6040, kind: DISC });
        }
    }
    // Foes do not stand inside each other.
    for a in 0..MAX_FOES {
        if w.foes[a].alive == 0 { continue; }
        for b in a + 1..MAX_FOES {
            if w.foes[b].alive == 0 { continue; }
            let (dx, dz) = (w.foes[b].x - w.foes[a].x, w.foes[b].z - w.foes[a].z);
            let min = (FOES[w.foes[a].kind as usize].size + FOES[w.foes[b].kind as usize].size) * 0.5;
            let d2 = dx * dx + dz * dz;
            if d2 < min * min && d2 > 1e-6 {
                let d = d2.sqrt();
                let push = (min - d) / d * 0.5;
                w.foes[a].x -= dx * push; w.foes[a].z -= dz * push;
                w.foes[b].x += dx * push; w.foes[b].z += dz * push;
            }
        }
    }
}

fn foe_shot(w: &mut World, x: f32, z: f32, dir: (f32, f32), dmg: f32, el: u8) {
    if let Some(s) = w.shots.iter_mut().find(|s| s.alive == 0) {
        *s = Shot { x, z, vx: dir.0 * 7., vz: dir.1 * 7., t: 2.5, dmg, el, mark: NO_MARK, foe: 1, pierce: 0, amt: 0., splash: 0., alive: 1, last: -1 };
    }
}

fn hero_hurt(w: &mut World, dmg: f32) {
    w.life -= dmg * guard(w);
    w.hurt = 0.2;
}

fn shots(w: &mut World, dt: f32) {
    for n in 0..MAX_SHOTS {
        if w.shots[n].alive == 0 { continue; }
        let s = &mut w.shots[n];
        s.x += s.vx * dt;
        s.z += s.vz * dt;
        s.t -= dt;
        if s.t <= 0. { s.alive = 0; continue; }
        let s = w.shots[n];
        if s.foe != 0 {
            if (s.x - w.x).hypot(s.z - w.z) < 0.6 { hero_hurt(w, s.dmg); w.shots[n].alive = 0; }
            continue;
        }
        let hit = (0..MAX_FOES).find(|&k| {
            let f = &w.foes[k];
            f.alive != 0 && k as i32 != s.last && (f.x - s.x).hypot(f.z - s.z) < 0.45 + FOES[f.kind as usize].size * 0.5
        });
        let Some(k) = hit else { continue };
        strike(w, k, s.dmg, s.el, (s.mark, s.amt));
        if s.splash > 0. {
            for j in 0..MAX_FOES {
                if j != k && w.foes[j].alive != 0 && (w.foes[j].x - s.x).hypot(w.foes[j].z - s.z) < s.splash { strike(w, j, s.dmg * 0.5, s.el, (s.mark, s.amt)); }
            }
            fx_add(w, Fx { x: s.x, z: s.z, x2: 0., z2: 0., r: s.splash, t: 0.25, max: 0.25, rgb: EL_COLOR[s.el as usize % 7], kind: RING });
        }
        let s = &mut w.shots[n];
        if s.pierce > 0 { s.pierce -= 1; s.last = k as i32; } else { s.alive = 0; }
    }
}

fn zones(w: &mut World, dt: f32) {
    for n in 0..MAX_ZONES {
        if w.zones[n].t <= 0. { continue; }
        w.zones[n].t -= dt;
        w.zones[n].tick -= dt;
        if w.zones[n].tick > 0. { continue; }
        w.zones[n].tick = 0.5;
        let z = w.zones[n];
        for k in 0..MAX_FOES {
            if w.foes[k].alive != 0 && (w.foes[k].x - z.x).hypot(w.foes[k].z - z.z) < z.r { strike(w, k, z.dmg, z.el as u8, (z.mark as u8, z.amt)); }
        }
    }
}

// --- striking: elements, reactions, death ---------------------------------------------------------------------
/// The hero's blow `dmg` of element `el` lands on foe `k`, leaving `mark`.
pub fn strike(w: &mut World, k: usize, dmg: f32, el: u8, mark: (u8, f32)) {
    if w.foes[k].alive == 0 { return; }
    let kind = &FOES[w.foes[k].kind as usize];
    let (fx, fz) = (w.foes[k].x, w.foes[k].z);
    let mut d = dmg;
    if el != NONE {
        if kind.weak == el { d *= 1.5; }
        if kind.resist == el { d *= 0.5; }
    }
    d *= 1. - kind.armor;
    if rand(w) < 0.06 * perk(w, LUCK) { d *= 2.; }
    let m = w.foes[k].marks;
    // Shatter: the next blow on a Frozen foe deals double.
    if m[FROZEN] > 0. && el != FIRE {
        d *= 2.;
        w.foes[k].marks[FROZEN] = 0.;
        fx_add(w, Fx { x: fx, z: fz, x2: 0., z2: 0., r: 1.2, t: 0.3, max: 0.3, rgb: 0xffffff, kind: RING });
    }
    match el {
        FIRE | STORM if m[OILED] > 0. => {
            // Explosion: everything near is caught in the blast; Oiled neighbours go up next frame.
            w.foes[k].marks[OILED] = 0.;
            let r = 2.6 * area(w);
            let blast = power(w) * 1.6;
            fx_add(w, Fx { x: fx, z: fz, x2: 0., z2: 0., r, t: 0.35, max: 0.35, rgb: 0xffa040, kind: DISC });
            for j in 0..MAX_FOES {
                if j != k && w.foes[j].alive != 0 && (w.foes[j].x - fx).hypot(w.foes[j].z - fz) < r { hurt(w, j, blast); w.foes[j].marks[BURN] = w.foes[j].marks[BURN].max(2.); w.foes[j].burn = w.foes[j].burn.max(power(w) * 0.3); }
            }
            d += blast;
        }
        _ => {}
    }
    match el {
        STORM if m[WET] > 0. => {
            // Conduct: double, and it arcs to the foes around.
            d *= 2.;
            for j in 0..MAX_FOES {
                if j != k && w.foes[j].alive != 0 && (w.foes[j].x - fx).hypot(w.foes[j].z - fz) < 3. {
                    let (jx, jz) = (w.foes[j].x, w.foes[j].z);
                    hurt(w, j, d * 0.5);
                    fx_add(w, Fx { x: fx, z: fz, x2: jx, z2: jz, r: 0., t: 0.2, max: 0.2, rgb: 0xc9a0ff, kind: LINE });
                }
            }
        }
        FROST if m[WET] > 0. => { w.foes[k].marks[WET] = 0.; w.foes[k].marks[FROZEN] = 2.2; }
        WATER if m[CHILL] > 0. => { w.foes[k].marks[CHILL] = 0.; w.foes[k].marks[FROZEN] = 2.2; }
        FIRE if m[WET] > 0. => {
            // Steam weakens every foe near.
            w.foes[k].marks[WET] = 0.;
            for j in 0..MAX_FOES {
                if w.foes[j].alive != 0 && (w.foes[j].x - fx).hypot(w.foes[j].z - fz) < 2.5 { w.foes[j].marks[WEAK] = 4.; }
            }
            fx_add(w, Fx { x: fx, z: fz, x2: 0., z2: 0., r: 2.5, t: 0.4, max: 0.4, rgb: 0xe0e8f0, kind: RING });
        }
        WATER if m[BURN] > 0. => { d += w.foes[k].burn * m[BURN]; w.foes[k].marks[BURN] = 0.; }
        _ => {}
    }
    if el == FROST { w.foes[k].marks[BURN] = 0.; }
    if el == FIRE { w.foes[k].marks[CHILL] = 0.; w.foes[k].marks[FROZEN] = 0.; }
    let (mk, amt) = mark;
    if mk != NO_MARK && w.foes[k].alive != 0 {
        let mk = mk as usize;
        w.foes[k].marks[mk] = w.foes[k].marks[mk].max(amt);
        if mk == BURN { w.foes[k].burn = w.foes[k].burn.max(power(w) * 0.25); }
        if mk == POISON { w.foes[k].poison = w.foes[k].poison.max(power(w) * 0.3); }
    }
    if w.venom > 0. { w.foes[k].marks[POISON] = 4.; w.foes[k].poison = w.foes[k].poison.max(power(w) * 0.35); }
    hurt(w, k, d);
}

/// Damage with no element: it only takes life away.
pub fn hurt(w: &mut World, k: usize, dmg: f32) {
    let f = &mut w.foes[k];
    if f.alive == 0 { return; }
    f.hp -= dmg;
    f.hit = 0.12;
    if f.hp > 0. { return; }
    f.alive = 0;
    w.kills += 1;
    let kind = &FOES[f.kind as usize];
    let (x, z) = (f.x, f.z);
    let xp = 5. * kind.tier as f32 * f.power;
    if let Some(o) = w.orbs.iter_mut().find(|o| o.alive == 0) { *o = Orb { x, z, xp, alive: 1 }; }
    if k as i32 == w.warden {
        // The warden falls: a card, life, and the way on to the next land.
        log(&format!("warden down land {} t {}", w.land, w.t as u32));
        w.land += 1;
        w.land_t = 0.;
        w.warden = -1;
        w.wave = 0;
        w.life = w.max_life;
        w.pending += 1;
        w.banner = 3.;
        for f in w.foes.iter_mut() { f.alive = 0; }
    }
}

fn fx_add(w: &mut World, f: Fx) {
    let n = w.fx.iter().position(|f| f.t <= 0.).unwrap_or((w.t * 60.) as usize % MAX_FX);
    w.fx[n] = f;
}

// --- the hero fights by itself -----------------------------------------------------------------------------
fn nearest(w: &World, x: f32, z: f32, range: f32) -> Option<usize> {
    (0..MAX_FOES).filter(|&k| w.foes[k].alive != 0).map(|k| (k, (w.foes[k].x - x).hypot(w.foes[k].z - z))).filter(|&(_, d)| d < range).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(k, _)| k)
}
fn count_near(w: &World, x: f32, z: f32, r: f32) -> usize {
    w.foes.iter().filter(|f| f.alive != 0 && (f.x - x).hypot(f.z - z) < r).count()
}
/// The foe within `range` with the most others around it.
fn thickest(w: &World, range: f32, r: f32) -> Option<usize> {
    (0..MAX_FOES).filter(|&k| w.foes[k].alive != 0 && (w.foes[k].x - w.x).hypot(w.foes[k].z - w.z) < range).max_by_key(|&k| count_near(w, w.foes[k].x, w.foes[k].z, r))
}

fn plain_attack(w: &mut World, dt: f32) {
    let h = &HEROES[w.hero as usize];
    w.swing -= dt;
    if w.swing > 0. { return; }
    let p = power(w);
    if h.shot {
        let Some(k) = nearest(w, w.x, w.z, h.range) else { return };
        let (dx, dz) = (w.foes[k].x - w.x, w.foes[k].z - w.z);
        let d = dx.hypot(dz).max(0.01);
        shoot(w, (dx / d, dz / d), 13., p, h.el, h.mark, 0, 0.);
    } else {
        if nearest(w, w.x, w.z, h.range).is_none() { return; }
        fx_add(w, Fx { x: w.x, z: w.z, x2: 0., z2: 0., r: h.range, t: 0.15, max: 0.15, rgb: h.trim, kind: RING });
        for k in 0..MAX_FOES {
            if w.foes[k].alive != 0 && (w.foes[k].x - w.x).hypot(w.foes[k].z - w.z) < h.range + FOES[w.foes[k].kind as usize].size * 0.4 { strike(w, k, p, h.el, h.mark); }
        }
    }
    w.swing = 1. / (h.aps * (1. + 0.1 * perk(w, HASTE)));
}

#[allow(clippy::too_many_arguments)]
fn shoot(w: &mut World, dir: (f32, f32), speed: f32, dmg: f32, el: u8, mark: (u8, f32), pierce: u32, splash: f32) {
    let (x, z) = (w.x, w.z);
    if let Some(s) = w.shots.iter_mut().find(|s| s.alive == 0) {
        *s = Shot { x, z, vx: dir.0 * speed, vz: dir.1 * speed, t: 1.2, dmg, el, mark: mark.0, foe: 0, pierce: pierce as u8, amt: mark.1, splash, alive: 1, last: -1 };
    }
}

fn cast(w: &mut World, dt: f32) {
    let h = w.hero as usize;
    for n in 0..4 {
        if w.ranks[n] == 0 { continue; }
        w.cds[n] -= dt;
        if w.cds[n] > 0. { continue; }
        let sk = &SKILLS[h][n];
        let dmg = power(w) * sk.dmg * rank_mult(w.ranks[n]);
        let a = area(w);
        let cast = match sk.kind {
            Kind::Bolt { n: count, speed, spread, pierce, splash } => match nearest(w, w.x, w.z, 9.) {
                Some(k) => {
                    let base = (w.foes[k].z - w.z).atan2(w.foes[k].x - w.x);
                    let count = count + w.perks[VOLLEY];
                    for j in 0..count {
                        let off = (j as f32 - (count - 1) as f32 / 2.) * spread.max(0.12);
                        shoot(w, ((base + off).cos(), (base + off).sin()), speed, dmg, sk.el, sk.mark, pierce, splash * a);
                    }
                    true
                }
                None => false,
            },
            Kind::Burst { r, range, zone } => match thickest(w, range, r * a) {
                Some(k) => {
                    let (x, z) = (w.foes[k].x, w.foes[k].z);
                    for j in 0..MAX_FOES {
                        if w.foes[j].alive != 0 && (w.foes[j].x - x).hypot(w.foes[j].z - z) < r * a { strike(w, j, dmg, sk.el, sk.mark); }
                    }
                    fx_add(w, Fx { x, z, x2: 0., z2: 0., r: r * a, t: 0.4, max: 0.4, rgb: EL_COLOR[sk.el as usize], kind: DISC });
                    if zone > 0. {
                        if let Some(zn) = w.zones.iter_mut().find(|z| z.t <= 0.) {
                            *zn = Zone { x, z, r: r * a, t: zone, tick: 0.5, dmg: dmg * 1.5, el: sk.el as u32, mark: sk.mark.0 as u32, amt: sk.mark.1 };
                        }
                    }
                    true
                }
                None => false,
            },
            Kind::Nova { r, hits, freeze } => {
                if count_near(w, w.x, w.z, r * a) >= 2 || (w.warden >= 0 && count_near(w, w.x, w.z, r * a) >= 1) {
                    for _ in 0..hits {
                        for j in 0..MAX_FOES {
                            if w.foes[j].alive != 0 && (w.foes[j].x - w.x).hypot(w.foes[j].z - w.z) < r * a {
                                strike(w, j, dmg, sk.el, sk.mark);
                                if freeze > 0. && w.foes[j].alive != 0 { w.foes[j].marks[FROZEN] = freeze; }
                            }
                        }
                    }
                    fx_add(w, Fx { x: w.x, z: w.z, x2: 0., z2: 0., r: r * a, t: 0.45, max: 0.45, rgb: EL_COLOR[sk.el as usize], kind: RING });
                    true
                } else { false }
            }
            Kind::Cone { r, arc } => match nearest(w, w.x, w.z, r * a) {
                Some(k) => {
                    let face = (w.foes[k].z - w.z).atan2(w.foes[k].x - w.x);
                    for j in 0..MAX_FOES {
                        let f = &w.foes[j];
                        if f.alive == 0 { continue; }
                        let (dx, dz) = (f.x - w.x, f.z - w.z);
                        let off = ((dz.atan2(dx) - face + core::f32::consts::PI).rem_euclid(core::f32::consts::TAU) - core::f32::consts::PI).abs();
                        if dx.hypot(dz) < r * a && off < arc { strike(w, j, dmg, sk.el, sk.mark); }
                    }
                    for s in 1..=6 {
                        let d = r * a * s as f32 / 6.;
                        for e in [-arc * 0.8, 0., arc * 0.8] {
                            let (x, z) = (w.x + (face + e).cos() * d, w.z + (face + e).sin() * d);
                            fx_add(w, Fx { x, z, x2: 0., z2: 0., r: 0.5, t: 0.3, max: 0.3, rgb: EL_COLOR[sk.el as usize], kind: DISC });
                        }
                    }
                    true
                }
                None => false,
            },
            Kind::Chain { hops, fall, range } => match nearest(w, w.x, w.z, range) {
                Some(first) => {
                    let (mut x, mut z, mut d, mut k) = (w.x, w.z, dmg, first);
                    let mut seen = [usize::MAX; 12];
                    for hop in 0..hops as usize {
                        let (kx, kz) = (w.foes[k].x, w.foes[k].z);
                        fx_add(w, Fx { x, z, x2: kx, z2: kz, r: 0., t: 0.25, max: 0.25, rgb: 0xd8c0ff, kind: LINE });
                        strike(w, k, d, sk.el, sk.mark);
                        seen[hop] = k;
                        (x, z, d) = (kx, kz, d * fall);
                        let next = (0..MAX_FOES).filter(|j| w.foes[*j].alive != 0 && !seen.contains(j)).map(|j| (j, (w.foes[j].x - x).hypot(w.foes[j].z - z))).filter(|&(_, dd)| dd < 4.).min_by(|a, b| a.1.total_cmp(&b.1));
                        match next { Some((j, _)) => k = j, None => break }
                    }
                    true
                }
                None => false,
            },
            Kind::Dash { range, haste } => {
                if count_near(w, w.x, w.z, 4.) > 0 {
                    let (sx, sz) = (w.x, w.z);
                    let (ex, ez) = (w.x + w.fx_dir * range, w.z + w.fz_dir * range);
                    for j in 0..MAX_FOES {
                        let f = &w.foes[j];
                        if f.alive == 0 { continue; }
                        // Distance from the foe to the line it was cut along.
                        let (vx, vz) = (ex - sx, ez - sz);
                        let t = (((f.x - sx) * vx + (f.z - sz) * vz) / (vx * vx + vz * vz)).clamp(0., 1.);
                        if (sx + vx * t - f.x).hypot(sz + vz * t - f.z) < 1.3 { strike(w, j, dmg, sk.el, sk.mark); }
                    }
                    fx_add(w, Fx { x: sx, z: sz, x2: ex, z2: ez, r: 0., t: 0.3, max: 0.3, rgb: 0x9be07a, kind: LINE });
                    (w.x, w.z, w.haste) = (ex, ez, haste);
                    true
                } else { false }
            }
            Kind::Sentry { dur, .. } => {
                if count_near(w, w.x, w.z, 9.) > 0 {
                    let (x, z) = (w.x, w.z);
                    let n = w.sentries.iter().position(|s| s.t <= 0.).unwrap_or(0);
                    w.sentries[n] = Sentry { x, z, t: dur, cd: 0. };
                    true
                } else { false }
            }
            Kind::Ward { dur } => if count_near(w, w.x, w.z, 3.) > 0 { w.ward = dur; true } else { false },
            Kind::Cloud { dur, .. } => if count_near(w, w.x, w.z, 6.5) > 0 { w.cloud = dur; true } else { false },
            Kind::Venom { dur } => if count_near(w, w.x, w.z, 4.) > 0 { w.venom = dur; true } else { false },
        };
        if cast { w.cds[n] = sk.cd * cd_mult(w); }
    }
    // Thunderhead strikes on its own beat.
    if w.cloud > 0. {
        w.cloud_tick -= dt;
        if w.cloud_tick <= 0. {
            w.cloud_tick = 0.6;
            if let Some(k) = nearest(w, w.x, w.z, 6.5) {
                let (x, z) = (w.foes[k].x, w.foes[k].z);
                let dmg = power(w) * SKILLS[1][3].dmg * rank_mult(w.ranks[3]);
                fx_add(w, Fx { x, z: z, x2: x, z2: z, r: 0., t: 0.2, max: 0.2, rgb: 0xe0d0ff, kind: LINE });
                strike(w, k, dmg, STORM, (NO_MARK, 0.));
            }
        }
    }
}

fn sentries(w: &mut World, dt: f32) {
    let sk = &SKILLS[0][2];
    let Kind::Sentry { rate, range, .. } = sk.kind else { return };
    for n in 0..MAX_SENTRIES {
        if w.sentries[n].t <= 0. { continue; }
        w.sentries[n].t -= dt;
        w.sentries[n].cd -= dt;
        if w.sentries[n].cd > 0. { continue; }
        let (sx, sz) = (w.sentries[n].x, w.sentries[n].z);
        if let Some(k) = nearest(w, sx, sz, range) {
            w.sentries[n].cd = rate;
            let (dx, dz) = (w.foes[k].x - sx, w.foes[k].z - sz);
            let d = dx.hypot(dz).max(0.01);
            let dmg = power(w) * sk.dmg * rank_mult(w.ranks[2]);
            if let Some(s) = w.shots.iter_mut().find(|s| s.alive == 0) {
                *s = Shot { x: sx, z: sz, vx: dx / d * 12., vz: dz / d * 12., t: 1., dmg, el: FIRE, mark: sk.mark.0, foe: 0, pierce: 0, amt: sk.mark.1, splash: 0., alive: 1, last: -1 };
            }
        }
    }
}

fn orbs(w: &mut World, dt: f32) {
    let reach = 3.5;
    for n in 0..MAX_ORBS {
        let o = &mut w.orbs[n];
        if o.alive == 0 { continue; }
        let (dx, dz) = (w.x - o.x, w.z - o.z);
        let d = dx.hypot(dz);
        if d < 0.5 {
            o.alive = 0;
            w.xp += o.xp;
            while w.xp >= xp_to_next(w.level) {
                w.xp -= xp_to_next(w.level);
                w.level += 1;
                w.max_life += HEROES[w.hero as usize].grow;
                w.life += HEROES[w.hero as usize].grow;
                w.pending += 1;
                log(&format!("level {} t {} kills {}", w.level, w.t as u32, w.kills));
            }
        } else if d < reach {
            o.x += dx / d * 9. * dt;
            o.z += dz / d * 9. * dt;
        }
    }
}

// --- three cards a level ------------------------------------------------------------------------------------
fn deal(w: &mut World) {
    let mut pool: [Card; 16] = [Card { kind: 0, idx: 0 }; 16];
    let mut n = 0;
    let h = w.hero as usize;
    let mut due = None;
    for s in 0..4 {
        let sk = &SKILLS[h][s];
        if w.ranks[s] == 0 && w.level >= sk.at { pool[n] = Card { kind: SKILL_CARD, idx: s as u32 }; due = Some(n); n += 1; }
        else if w.ranks[s] > 0 && w.ranks[s] < MAX_RANK { pool[n] = Card { kind: SKILL_CARD, idx: s as u32 }; n += 1; }
    }
    for p in 0..PERKS.len() {
        if w.perks[p] < PERKS[p].max && n < pool.len() { pool[n] = Card { kind: PERK_CARD, idx: p as u32 }; n += 1; }
    }
    // A skill that is due is always among the three.
    let mut pick = [usize::MAX; 3];
    if let Some(d) = due { pick[0] = d; }
    for slot in 0..3 {
        if pick[slot] != usize::MAX { continue; }
        for _ in 0..32 {
            let c = (rand(w) * n as f32) as usize % n.max(1);
            if !pick.contains(&c) { pick[slot] = c; break; }
        }
    }
    for (slot, &c) in pick.iter().enumerate() { w.cards[slot] = pool[c.min(n.saturating_sub(1))]; }
    w.screen = CARDS;
    w.idle = 0.;
}

fn take(w: &mut World, k: usize) {
    let c = w.cards[k.min(2)];
    if c.kind == SKILL_CARD { let r = &mut w.ranks[c.idx as usize]; *r = (*r + 1).min(MAX_RANK); }
    else {
        w.perks[c.idx as usize] += 1;
        if c.idx as usize == HEART { w.max_life += 25.; w.life += 25.; }
    }
    w.pending = w.pending.saturating_sub(1);
    w.screen = PLAY;
    if w.pending > 0 { deal(w); }
}

// --- the built-in player: it stays out of reach and walks to the light ------------------------------------------
fn bot_move(w: &World) -> (f32, f32) {
    let (mut dx, mut dz) = (0f32, 0f32);
    for f in w.foes.iter().filter(|f| f.alive != 0) {
        let (ax, az) = (w.x - f.x, w.z - f.z);
        let d = ax.hypot(az).max(0.1);
        let keep = HEROES[w.hero as usize].range.min(4.) + 1.;
        if d < keep + 2. { let push = (keep + 2. - d) / d; dx += ax / d * push; dz += az / d * push; }
    }
    for s in w.shots.iter().filter(|s| s.alive != 0 && s.foe != 0) {
        let (ax, az) = (w.x - s.x, w.z - s.z);
        let d = ax.hypot(az).max(0.1);
        if d < 3. { dx += -s.vz.signum() * 0.5 + ax / d; dz += s.vx.signum() * 0.5 + az / d; }
    }
    for f in w.fx.iter().filter(|f| f.kind == WIND && f.t > 0.) {
        let (ax, az) = (w.x - f.x, w.z - f.z);
        let d = ax.hypot(az).max(0.1);
        if d < f.r + 1. { dx += ax / d * 4.; dz += az / d * 4.; }
    }
    // The light pulls: the nearest orb, more strongly the less there is to run from.
    if let Some(o) = w.orbs.iter().filter(|o| o.alive != 0).min_by(|a, b| (a.x - w.x).hypot(a.z - w.z).total_cmp(&(b.x - w.x).hypot(b.z - w.z))) {
        let (ox, oz) = (o.x - w.x, o.z - w.z);
        let d = ox.hypot(oz).max(0.1);
        let pull = if dx.hypot(dz) < 0.3 { 1. } else { 0.6 };
        dx += ox / d * pull;
        dz += oz / d * pull;
    }
    if dx.hypot(dz) < 0.3 {
        // Nothing to run from and nothing to fetch: circle slowly.
        let a = w.t * 0.3;
        return (a.cos() * 0.4, a.sin() * 0.4);
    }
    (dx, dz)
}

fn bot_card(w: &World) -> u32 {
    // Skills first (new ones most), then damage and life.
    let score = |c: &Card| match c.kind {
        SKILL_CARD => if w.ranks[c.idx as usize] == 0 { 10 } else { 6 },
        _ => match c.idx as usize { EDGE | HASTE | FOCUS => 5, HEART | GUARD => 4, _ => 3 },
    };
    (0..3).max_by_key(|&k| score(&w.cards[k])).unwrap_or(0) as u32
}
