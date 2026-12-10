// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve's src/main.js and the event half of src/view.js (https://github.com/bboxy450/lanterndelve):
// the loop, the keys and the pointer, the windows, and the sparks the rules' events leave behind.

//! The cartridge: WORLD is the whole game (the rules' `Game` plus what is on screen), one block of plain numbers the
//! host can rewind, keep and swap new code under. `frame` moves it on: input, the rules, then the picture.

use crate::bot::bot_think;
use crate::cam::Cam;
use crate::data::*;
use crate::sim::*;
use crate::view;
use crate::zone::*;
use bboxy450_wasm::guest::*;

/// Bumped whenever WORLD changes shape in a way its size would not show: an old world is then started over.
pub const TAG: u32 = 0x1d2_0003;
pub const TITLE: u8 = 0;
pub const PLAY: u8 = 1;
// The windows. Only one is open at a time; the game waits while it is.
pub const M_NONE: u8 = 0;
pub const M_PICK: u8 = 1;
pub const M_OFFER: u8 = 2;
pub const M_PACK: u8 = 3;
pub const M_SHOP: u8 = 4;
pub const M_SKILLS: u8 = 5;
pub const M_GATE: u8 = 6;
pub const M_DEAD: u8 = 7;
pub const M_CODEX: u8 = 8;
pub const M_KING: u8 = 9;
// What happens once the screen has gone dark.
const P_NONE: u8 = 0;
const P_START: u8 = 1;
const P_RECALL: u8 = 2;
const P_TRAVEL: u8 = 3;
const P_RESPAWN: u8 = 4;
const P_TITLE: u8 = 5;

pub const MAX_SPARKS: usize = 500;
pub const MAX_RINGS: usize = 32;
pub const MAX_FLOATS: usize = 40;
pub const MAX_DYING: usize = 24;
pub const MAX_FLASH: usize = 24;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Spark { pub x: f32, pub y: f32, pub z: f32, pub vx: f32, pub vy: f32, pub vz: f32, pub t: f32, pub life: f32, pub size: f32, pub grav: f32, pub glow: f32, pub rgb: u32 }
/// A ring on the ground, growing from `from` of its radius to all of it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ring { pub x: f32, pub y: f32, pub r: f32, pub from: f32, pub t: f32, pub life: f32, pub rgb: u32, pub disc: u32 }
/// A word or a number rising from where it happened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float { pub x: f32, pub y: f32, pub t: f32, pub rgb: u32, pub small: u8, pub len: u8, pub text: [u8; 14] }
/// A line of text for a while: a toast, or the banner.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Line { pub t: f32, pub rgb: u32, pub len: u8, pub text: [u8; 95] }
impl Line {
    pub fn text(&self) -> &str { core::str::from_utf8(&self.text[..self.len as usize]).unwrap_or("") }
    fn new(s: &str, rgb: u32, t: f32) -> Line { let mut l = Line { t, rgb, len: 0, text: [0; 95] }; let b = s.as_bytes(); let n = b.len().min(95); l.text[..n].copy_from_slice(&b[..n]); l.len = n as u8; l }
}
/// A foe falling: it sinks and is gone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dying { pub x: f32, pub y: f32, pub r: f32, pub face: f32, pub t: f32, pub key: u8, pub champ: u8, pub _p: [u8; 2] }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct World {
    pub tag: u32,
    pub screen: u8, pub modal: u8, pub bot: u8, pub pending: u8, pub pend_arg: u8, pub held_obj: u8, pub ui_hover: u8, pub was_down: u8,
    pub keys: [u8; 32],
    pub vis: u32, pub bot_at: u32, pub last_hit: u32, pub seed: u32,
    pub time: f64,
    pub acc: f32, pub idle: f32, pub fade: f32, pub fade_to: f32,
    pub view_h: f32, pub cam: [f32; 2], pub shake: f32, pub lunge: f32, pub flash: f32, pub move_at: f32,
    pub banner: Line,
    pub toasts: [Line; 4],
    pub floats: [Float; MAX_FLOATS],
    pub sparks: [Spark; MAX_SPARKS],
    pub rings: [Ring; MAX_RINGS],
    pub dying: [Dying; MAX_DYING],
    /// Foes struck a moment ago: (id, seconds of white left).
    pub hit_flash: [(u32, f32); MAX_FLASH],
    /// Foes winding up a blow: (id, how far through the lunge, 1 to 0).
    pub lunges: [(u32, f32); MAX_FLASH],
    /// The flash light of lightning and blasts: x, y, z, intensity; and its colour.
    pub fl: [f32; 4], pub fl_rgb: u32,
    /// The newest drop already greeted with sparks.
    pub drop_seen: u32,
    /// Draw the world alone (see boot).
    pub bare: u8,
    pub g: Game,
}

static mut WORLD: World = unsafe { core::mem::zeroed() };
bboxy450_wasm::state!(WORLD);

#[unsafe(link_section = "bboxy")]
#[used]
static META: [u8; 45] = *br#"{"title": "Lanterndelve", "w": 960, "h": 600}"#;

pub fn world() -> &'static mut World { unsafe { &mut *core::ptr::addr_of_mut!(WORLD) } }

/// A visual random number: the sparks never touch the rules' dice.
pub fn vr(w: &mut World) -> f32 {
    w.vis ^= w.vis << 13;
    w.vis ^= w.vis >> 17;
    w.vis ^= w.vis << 5;
    (w.vis & 0xffffff) as f32 / 16777216.
}

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    let w = world();
    unsafe { core::ptr::write_bytes(w as *mut World, 0, 1) };
    w.tag = TAG;
    w.vis = 0x9e3779b9;
    w.view_h = 9.5;
    w.fade = 0.;
    w.fade_to = 1.;
    title_scene(w, 0x5eed);
}
/// The title screen looks down on a land with its fog lifted.
fn title_scene(w: &mut World, seed: u32) {
    w.screen = TITLE;
    w.view_h = 17.;
    w.modal = M_NONE;
    w.bot = 0;
    new_game_in(&mut w.g, seed, EMBER);
    enter_zone(&mut w.g, VALE, None);
    w.g.zone.seen = [1; MT];
    w.g.hero.x = -50.;
    w.g.nev = 0;
    w.cam = [w.g.zone.w as f32 / 2., w.g.zone.h as f32 / 2.];
    w.sparks = unsafe { core::mem::zeroed() };
}
/// A game set up from outside, as the original's `?play&seed=&hero=&zone=&level=&bot`: a message on the granted
/// `boot` port, `seed hero [zone] [level] [bot] [bare]` (lanternkit shot takes it from LANTERN_BOOT); `bare` draws the
/// world alone, without the bar and windows. For side-by-side pictures with the original (tools/parity.py).
fn boot(w: &mut World) {
    let mut buf = [0u8; 96];
    let Ok(Some(n)) = bboxy450_wasm::guest::recv("boot", &mut buf) else { return };
    let s = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let a: Vec<&str> = s.split_whitespace().collect();
    let seed = a.first().and_then(|v| v.parse().ok()).unwrap_or(3u32);
    let cls = HEROES.iter().position(|h| Some(&h.key) == a.get(1)).unwrap_or(EMBER);
    let rest = a.get(2..).unwrap_or(&[]);
    let zone = rest.iter().find_map(|k| LANDS.iter().position(|l| l.key == *k));
    let level = rest.iter().find_map(|v| v.parse::<u32>().ok());
    w.bare = rest.contains(&"bare") as u8;
    let g = &mut w.g;
    new_game_in(g, seed, cls);
    if let Some(k) = zone {
        let to = level.unwrap_or(LANDS[k].lvl);
        g.found |= (2u32 << k) - 1;
        while g.hero.level < to { let need = xp_to_next(g.hero.level) as f64 - g.hero.xp as f64; gain_xp(g, need); }
        g.nev = 0;
        travel(g, k as u8);
    }
    w.screen = PLAY;
    w.modal = M_NONE;
    w.bot = rest.contains(&"bot") as u8;
    w.view_h = 9.5;
    w.fade = 1.;
    w.fade_to = 1.;
    w.cam = [w.g.hero.x, w.g.hero.y];
    w.sparks = unsafe { core::mem::zeroed() };
    reveal(&mut w.g);
    react(w);
}
fn start(w: &mut World, cls: u8, bot: bool) {
    w.pending = P_START;
    w.pend_arg = cls;
    w.bot = bot as u8;
    w.fade_to = 0.;
    w.modal = M_NONE;
}
fn fade_then(w: &mut World, p: u8, arg: u8) { w.pending = p; w.pend_arg = arg; w.fade_to = 0.; }
fn on_dark(w: &mut World) {
    let g = &mut w.g;
    match w.pending {
        P_START => {
            let seed = (w.time * 1000.) as u32 ^ w.vis ^ w.seed.wrapping_mul(2654435761);
            w.seed = seed;
            new_game_in(g, seed, w.pend_arg as usize);
            w.screen = PLAY;
            w.view_h = 9.5;
            w.cam = [g.hero.x, g.hero.y];
            w.sparks = unsafe { core::mem::zeroed() };
            log(&format!("begin {} seed {seed}", HEROES[w.pend_arg as usize].key));
        }
        P_RECALL => { recall(g); }
        P_TRAVEL => travel(g, w.pend_arg),
        P_RESPAWN => { let lost = respawn(g); if lost > 0 { toast(w, &format!("Lost {lost} gold."), 0xff8a70); } }
        P_TITLE => title_scene(w, w.vis),
        _ => {}
    }
    w.pending = P_NONE;
    w.fade_to = 1.;
    w.cam = [w.g.hero.x, w.g.hero.y];
    react(w);
}

pub fn toast(w: &mut World, s: &str, rgb: u32) {
    w.toasts.copy_within(1.., 0);
    w.toasts[3] = Line::new(s, rgb, 2.7);
}
fn banner(w: &mut World, s: &str, rgb: u32) { w.banner = Line::new(s, rgb, 1.15); }

/// Keys, as the host numbers them.
pub const K_ENTER: u32 = 13;
pub const K_ESC: u32 = 27;
pub const K_LEFT: u32 = 256;
pub const K_RIGHT: u32 = 257;
pub const K_UP: u32 = 258;
pub const K_DOWN: u32 = 259;
pub const K_SHIFT: u32 = 260;
/// The keys watched for a press (down this frame, up the last).
const WATCH: [u32; 24] = [b'q' as u32, b'i' as u32, b'c' as u32, b'k' as u32, b't' as u32, b'h' as u32, b'=' as u32, b'-' as u32, b'b' as u32, b'l' as u32,
    b'1' as u32, b'2' as u32, b'3' as u32, K_ESC, K_ENTER, b'n' as u32, b'+' as u32, b'p' as u32, b'4' as u32, b'r' as u32, b'w' as u32, b'a' as u32, b's' as u32, b'd' as u32];
/// The pad's buttons, as the keys they stand for (the host already makes the sticks and the cross the arrows,
/// the right stick the pointer and A its button): Start, B, X drink, Y pack, LB skills, RB elements,
/// Back recall, LT and RT zoom, the right stick pressed hands the lantern to the built-in player.
const PAD_KEYS: [(u32, u32); 10] = [(9, K_ENTER), (1, K_ESC), (2, b'q' as u32), (3, b'i' as u32), (4, b'k' as u32), (5, b'l' as u32),
    (8, b't' as u32), (6, b'-' as u32), (7, b'=' as u32), (11, b'b' as u32)];
fn held(code: u32) -> bool { key(code) || PAD_KEYS.iter().any(|&(n, k)| k == code && key(bboxy450_wasm::key::PAD + n)) }
pub fn pressed(w: &World, code: u32) -> bool { WATCH.iter().position(|&c| c == code).is_some_and(|i| w.keys[i] == 2) }

/// What the windows and the bar ask for, from view.rs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    NewGame, Pick(u8), Back, Close, Choose(usize), Equip(usize), Unequip(usize), Drop(usize), Sell(usize), Buy, Gamble,
    Gate(u8), GateBack, Rise, Open(u8), Drink, Recall, ToggleBot,
}

#[unsafe(no_mangle)]
pub extern "C" fn frame(dt: f32) {
    let w = world();
    if w.tag != TAG { init(); }
    let i = input();
    boot(w);
    let dt = dt.clamp(0., 0.05);
    w.time += dt as f64;
    for (n, &c) in WATCH.iter().enumerate() { let now = held(c); w.keys[n] = if now { if w.keys[n] == 0 { 2 } else { 1 } } else { 0 }; }
    let tapped = i.tap != 0;
    w.ui_hover = view::over() as u8;
    if tapped || WATCH.iter().any(|&c| held(c)) || [K_LEFT, K_RIGHT, K_UP, K_DOWN].iter().any(|&c| key(c)) { w.idle = 0.; } else { w.idle += dt; }
    // the fade: the screen goes dark, something happens, it comes back
    if w.fade != w.fade_to { let d = w.fade_to - w.fade; w.fade += d.signum() * d.abs().min(dt * 3.4); }
    if w.fade <= 0.001 && w.pending != P_NONE { on_dark(w); }

    if w.screen == TITLE {
        let t = w.time as f32 * 0.06;
        w.cam = [w.g.zone.w as f32 / 2. + (t).cos() * 10., w.g.zone.h as f32 / 2. + (t * 1.3).sin() * 10.];
        if w.idle > 4. && w.modal == M_NONE && w.pending == P_NONE { let cls = (vr(w) * 4.) as u8 % 4; start(w, cls, true); } // nobody at the keys: the lantern carries itself
    } else if w.modal == M_NONE && w.pending == P_NONE {
        play(w, &i, dt);
    } else {
        w.g.hero.has_dir = 0;
    }
    if w.screen == PLAY { keys(w); }
    else if w.modal == M_NONE && w.pending == P_NONE && (pressed(w, K_ENTER) || pressed(w, b'n' as u32)) { act(w, Act::NewGame); }
    else if w.modal == M_PICK {
        if pressed(w, K_ESC) { act(w, Act::Back); }
        for n in 0..4u8 { if pressed(w, b'1' as u32 + n as u32) { act(w, Act::Pick(n)); } }
    }
    fx_step(w, dt);
    ambient(w, dt);
    if w.modal == M_OFFER { if w.g.hero.noffers == 0 { w.modal = M_NONE; } else { offer(&mut w.g); } } // its cards are drawn the first time it is looked at
    let acts = view::draw(w, &i);
    for a in acts { act(w, a); }
    w.was_down = (i.down != 0) as u8;
}

/// The camera the picture is drawn with: corner-on, the hero in the middle.
/// Orthographic, from (40, 44, 40) off what it looks at, `view_h` tall; it shakes when the ground does.
pub fn cam(w: &World) -> Cam {
    let r = |k: f64| ((w.time * 60.).floor() * k).sin().fract() as f32 * 43758.547 % 1.;
    let (sx, sy) = ((r(12.9898).abs() - 0.5) * w.shake, (r(78.233).abs() - 0.5) * w.shake);
    Cam { target: [w.cam[0] + sx, sy, w.cam[1] - sx], yaw: core::f32::consts::FRAC_PI_4, pitch: (44f32).atan2(40. * core::f32::consts::SQRT_2), dist: w.view_h, fov: 0. }
}
pub const DYING: f32 = 1. / 3.;
/// The point of the ground under the pointer: down the ray until it meets the land (as the original's pick).
pub fn pick(w: &World, px: f32, py: f32, sw: f32, sh: f32) -> Option<(f32, f32)> {
    let z = &w.g.zone;
    let (o, d) = cam(w).ray(px, py, sw, sh);
    if d[1] >= -1e-4 { return None; }
    let (mut t, end) = ((o[1] - 2.5) / -d[1], (o[1] + 1.) / -d[1]);
    while t < end {
        let (x, y, zz) = (o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t);
        if y <= crate::scene::height_at(z, x, zz) || y <= -0.3 { return Some((x.clamp(0.01, z.w() as f32 - 0.01), zz.clamp(0.01, z.h() as f32 - 0.01))); }
        t += 0.03;
    }
    None
}

fn play(w: &mut World, i: &bboxy450_wasm::RawInput, dt: f32) {
    // the land is seen from a corner: up the screen is north-west on the ground
    let held = |c: &[u32]| c.iter().any(|&k| key(k));
    let sx = held(&[b'd' as u32, K_RIGHT]) as i32 - held(&[b'a' as u32, K_LEFT]) as i32;
    let sy = held(&[b's' as u32, K_DOWN]) as i32 - held(&[b'w' as u32, K_UP]) as i32;
    if (sx != 0 || sy != 0) && w.bot != 0 { w.bot = 0; toast(w, "You take the lantern.", 0xffd98a); }
    if w.bot == 0 {
        let h = &mut w.g.hero;
        if sx != 0 || sy != 0 { h.has_dir = 1; h.dir = [(sx + sy) as f32, (sy - sx) as f32]; } else { h.has_dir = 0; }
        if w.ui_hover == 0 {
            if i.tap != 0 { w.move_at = 0.; press(w, i); }
            else if i.down != 0 { w.move_at -= dt; if w.move_at <= 0. { w.move_at = 0.09; if w.held_obj == 0 { press(w, i); } } } // holding the button: keep walking after the pointer
        }
    }
    let step_t = 1. / 60.;
    w.acc = (w.acc + dt).min(0.25);
    while w.acc >= step_t {
        w.acc -= step_t;
        if w.bot != 0 { w.bot_at += 1; if w.bot_at % 8 == 0 { bot_think(&mut w.g); } }
        step(&mut w.g, step_t);
        reveal(&mut w.g);
        if w.g.ev().iter().any(|e| e.t == E_ZONE) { break; }
    }
    react(w);
    if w.bot == 0 && w.modal == M_NONE && w.g.hero.noffers > 0 && w.g.hero.dead == 0 { w.modal = M_OFFER; } // the built-in player chooses for itself
    let (hx, hy) = (w.g.hero.x, w.g.hero.y);
    let z = &w.g.zone;
    let goal = [hx.clamp(4., z.w() as f32 - 4.), hy.clamp(3., z.h() as f32 - 3.)];
    let k = 1. - (-dt * 7.).exp();
    w.cam = [w.cam[0] + (goal[0] - w.cam[0]) * k, w.cam[1] + (goal[1] - w.cam[1]) * k];
}
/// The fog lifts as the lantern passes.
pub const SIGHT: f32 = 9.5;
fn reveal(g: &mut Game) {
    let (hx, hy) = (g.hero.x, g.hero.y);
    let z = &mut g.zone;
    if z.safe != 0 { z.seen = [1; MT]; return; }
    for y in (hy - SIGHT).floor().max(0.) as i32..=((hy + SIGHT).ceil() as i32).min(z.h() - 1) {
        for x in (hx - SIGHT).floor().max(0.) as i32..=((hx + SIGHT).ceil() as i32).min(z.w() - 1) {
            if ((x as f32 + 0.5 - hx) as f64).hypot((y as f32 + 0.5 - hy) as f64) <= SIGHT as f64 { let i = z.idx(x, y); z.seen[i] = 1; }
        }
    }
}
/// What the pointer is on: a foe, a thing, or just the ground.
pub fn under(w: &World, px: f32, py: f32, sw: f32, sh: f32) -> (Option<usize>, Option<usize>, Option<(f32, f32)>) {
    let c = cam(w);
    let g = &w.g;
    let ground = pick(w, px, py, sw, sh);
    let mut mob = None;
    if g.zone.safe == 0 {
        let mut bd = 30f32;
        for (i, m) in g.mobs[..g.nmobs as usize].iter().enumerate() {
            if m.dead != 0 || !seen(g, m.x, m.y) { continue; }
            let (sx, sy) = c.project([m.x, 0.45 * m.r / 0.3, m.y], sw, sh);
            let d = ((sx - px) as f64).hypot((sy - py) as f64) as f32;
            if d < bd.min(18. + 30. * m.r) { bd = d; mob = Some(i); }
        }
    }
    let mut obj = None;
    if mob.is_none() {
        let mut bd = 34f32;
        for o in g.zone.objects() {
            if g.zone.seen[g.zone.idx(o.x as i32, o.y as i32)] == 0 || (o.kind == O_CHEST && o.used != 0) { continue; }
            let (x, y) = (o.x as f32 + 0.5, o.y as f32 + if o.big() { 0. } else { 0.5 });
            let (sx, sy) = c.project([x, 0.5, y], sw, sh);
            let d = ((sx - px) as f64).hypot((sy - py) as f64) as f32;
            let r = if o.big() { 70. } else { 34. };
            if d < r && d < bd { bd = d; obj = Some(o.id as usize); }
        }
    }
    (mob, obj, ground)
}
pub fn seen(g: &Game, x: f32, y: f32) -> bool { let (tx, ty) = (x.floor() as i32, y.floor() as i32); g.zone.inside(tx, ty) && g.zone.seen[g.zone.idx(tx, ty)] != 0 }
/// The left button: use this, or go there. Fighting needs no button.
fn press(w: &mut World, i: &bboxy450_wasm::RawInput) {
    let (_, obj, ground) = under(w, i.x, i.y, i.w, i.h);
    if let Some(o) = obj { order(&mut w.g, O_USE, 0., 0., o as u32); w.held_obj = 1; }
    else if let Some((x, y)) = ground { order(&mut w.g, O_MOVE, x, y, 0); w.held_obj = 0; }
}
fn keys(w: &mut World) {
    let open = w.modal != M_NONE;
    if open {
        if pressed(w, K_ESC) && !matches!(w.modal, M_OFFER | M_DEAD) { w.modal = M_NONE; }
        if w.modal == M_OFFER { for n in 0..3 { if pressed(w, b'1' as u32 + n as u32) { act(w, Act::Choose(n)); } } }
        if w.modal == M_DEAD && (pressed(w, K_ENTER) || pressed(w, K_ESC)) { act(w, Act::Rise); }
        if w.modal == M_KING && (pressed(w, K_ENTER) || pressed(w, K_ESC)) { w.modal = M_NONE; }
        if matches!(w.modal, M_PACK | M_SHOP) && (pressed(w, b'i' as u32) || pressed(w, b'c' as u32)) { w.modal = M_NONE; }
        if w.modal == M_SKILLS && pressed(w, b'k' as u32) { w.modal = M_NONE; }
        if w.modal == M_CODEX && pressed(w, b'l' as u32) { w.modal = M_NONE; }
        return;
    }
    if w.pending != P_NONE { return; }
    if pressed(w, b'q' as u32) { act(w, Act::Drink); }
    if pressed(w, b'i' as u32) || pressed(w, b'c' as u32) { w.modal = M_PACK; }
    if pressed(w, b'k' as u32) { w.modal = M_SKILLS; }
    if pressed(w, b'l' as u32) { w.modal = M_CODEX; }
    if pressed(w, b't' as u32) || pressed(w, b'h' as u32) { act(w, Act::Recall); }
    if pressed(w, b'=' as u32) || pressed(w, b'+' as u32) { w.view_h = (w.view_h * 0.85).clamp(7., 20.); }
    if pressed(w, b'-' as u32) { w.view_h = (w.view_h * 1.18).clamp(7., 20.); }
    if pressed(w, b'b' as u32) { act(w, Act::ToggleBot); }
}
fn act(w: &mut World, a: Act) {
    let g = &mut w.g;
    match a {
        Act::NewGame => w.modal = M_PICK,
        Act::Pick(cls) => start(w, cls, false),
        Act::Back | Act::Close => w.modal = M_NONE,
        Act::Choose(n) => { if choose(g, n) { log("chose"); } if g.hero.noffers == 0 { w.modal = M_NONE; } }
        Act::Equip(i) => { equip(g, i); }
        Act::Unequip(k) => { if !unequip(g, k) { toast(w, "Your pack is full.", 0xffd98a); } }
        Act::Drop(i) => { drop_item(g, i); }
        Act::Sell(i) => { let n = sell(g, i); if n > 0 { toast(w, &format!("Sold for {n} gold."), 0xf2c14a); } }
        Act::Buy => { buy_potion(g); }
        Act::Gamble => { if let Some(it) = gamble(g) { let s = it.name().to_string(); toast(w, &s, RARITY[it.rarity as usize].1); } }
        Act::Gate(k) => { w.modal = M_NONE; fade_then(w, P_TRAVEL, k); }
        Act::GateBack => { w.modal = M_NONE; fade_then(w, P_RECALL, 0); }
        Act::Rise => { w.modal = M_NONE; fade_then(w, P_RESPAWN, 0); }
        Act::Open(m) => if w.screen == PLAY && w.pending == P_NONE { w.modal = m },
        Act::Drink => { drink(g); }
        Act::Recall => {
            if g.hero.dead != 0 { return; }
            if g.zone.safe != 0 && g.has_back == 0 { toast(w, "The lantern knows no place to go back to.", 0xffd98a); } else { fade_then(w, P_RECALL, 0); }
        }
        Act::ToggleBot => { w.bot ^= 1; toast(w, if w.bot != 0 { "The lantern carries itself." } else { "You take the lantern." }, 0xffd98a); }
    }
}

/// What the rules reported this frame that a window, a word or a spark should answer.
fn react(w: &mut World) {
    let n = w.g.nev as usize;
    let mut floats = 0;
    for k in 0..n {
        let e = w.g.ev[k];
        let near = ((e.x - w.g.hero.x) as f64).hypot((e.y - w.g.hero.y) as f64) < (SIGHT + 4.) as f64;
        let bot = w.bot != 0;
        match e.t {
            E_ZONE => { let l = &LANDS[e.kind as usize]; banner(w, l.name, LOOKS[LAND_LOOK[e.kind as usize]].mote); w.cam = [w.g.hero.x, w.g.hero.y]; w.sparks = unsafe { core::mem::zeroed() }; w.rings = unsafe { core::mem::zeroed() }; w.dying = unsafe { core::mem::zeroed() }; log(&format!("zone {} level {}", l.key, w.g.hero.level)); }
            E_GATE => if !bot { w.modal = M_GATE },
            E_SHOP => if !bot { w.modal = M_SHOP },
            E_REST => toast(w, "You rest by the hearth. Your life is whole.", 0x9be07a),
            E_DEAD => { log(&format!("fell at level {}", w.g.hero.level)); if !bot { w.modal = M_DEAD; } }
            E_HIT => {
                w.last_hit = e.id;
                if !near { continue; }
                flash_mob(w, e.id);
                let burn = matches!(e.kind, K_BURN | K_BLAST | FIRE);
                let tint = if e.kind < 7 { Some(el_color(e.kind)) } else if e.kind == K_POISON { Some(0x9be07a) } else if e.kind == K_STEAM { Some(0xe0e4f0) } else { None };
                if floats < 10 && (e.n > 1 || e.kind != K_BURN) {
                    floats += 1;
                    let s = if e.a != 0 { format!("{}!", e.n) } else { format!("{}", e.n) };
                    let jx = (vr(w) - 0.5) * 0.5;
                    float(w, e.x + jx, e.y, &s, if burn { 0xffb040 } else { tint.unwrap_or(0xffffff) }, e.a == 0);
                }
                let c = if burn { 0xff8a2a } else { tint.unwrap_or(0xffd9a0) };
                burst(w, e.x, e.y, 0.5, (4. + e.n as f32 / 3.).min(14.) as usize, Fly { speed: 2.6, up: 2.4, ..fly(c) });
            }
            E_HURT => {
                float(w, e.x, e.y, &format!("{}", e.n), 0xff5a4a, false);
                w.flash = (0.12 + e.n as f32 / w.g.hero.d.life).min(0.4);
                w.shake = 0.18;
                burst(w, e.x, e.y, 0.6, 10, Fly { speed: 3., up: 2.5, ..fly(0xff4a3a) });
            }
            E_DIE => {
                if !near { continue; }
                if let Some(slot) = w.dying.iter().position(|d| d.t <= 0.) {
                    let m = w.g.mobs[..w.g.nmobs as usize].iter().find(|m| m.id == e.id).copied();
                    if let Some(m) = m { w.dying[slot] = Dying { x: m.x, y: m.y, r: m.r, face: m.face, t: DYING, key: m.key, champ: m.champ, _p: [0; 2] }; }
                }
                let boss = e.a != 0;
                burst(w, e.x, e.y, 0.5, if boss { 90 } else { 26 }, Fly { speed: if boss { 6. } else { 3.4 }, up: 3.6, life: 0.8, size: 0.09, ..fly(0xd8d0ff) });
                if boss { w.shake = 0.6; log(&format!("warden {} falls", FOES[e.kind as usize].key)); }
            }
            E_REACT => {
                if !near { continue; }
                let (label, col, sp) = REACT[e.kind as usize];
                float(w, e.x, e.y + 0.1, label, col, true);
                if sp > 0 { burst(w, e.x, e.y, 0.6, sp as usize, Fly { speed: if e.kind == R_EXPLODE { 6. } else { 3.4 }, up: 4., life: 0.8, size: 0.1, ..fly(col) }); }
                if e.kind == R_EXPLODE { ring(w, e.x, e.y, 2.5, 0xffb040, 0.3, 0.2, false); w.shake = 0.4; flash_light(w, e.x, e.y, 0xffb040, 60.); }
            }
            E_ARC => { if near { bolt(w, e.x, e.y, e.x1, e.y1, if e.a == 1 { 0xffd060 } else { 0xc9a0ff }); } }
            E_CAST => {
                let c = el_color(e.kind);
                let (hx, hy) = (w.g.hero.x, w.g.hero.y);
                w.lunge = 1.;
                match e.a {
                    NOVA => { ring(w, hx, hy, e.r, c, 0.32, 0.2, false); w.shake = 0.2; }
                    BURST => ring(w, e.x, e.y, e.r, c, 0.3, 0.2, false),
                    CONE => for _ in 0..26 {
                        let a = e.x1 + (vr(w) - 0.5) * 1.6;
                        let d = 0.6 + vr(w) * (e.r - 0.6);
                        burst(w, hx + a.cos() * d, hy + a.sin() * d, 0.5, 2, Fly { speed: 1.4, up: 2.2, grav: 2., life: 0.5, size: 0.1, glow: 4., ..fly(c) });
                    },
                    DASH | BUFF => burst(w, hx, hy, 0.6, 22, Fly { speed: 2.4, up: 3., grav: 2., ..fly(c) }),
                    _ => {}
                }
            }
            E_SPLASH => if near { ring(w, e.x, e.y, e.r, el_color(e.kind), 0.28, 0.2, false) },
            E_NOVA => if near { ring(w, e.x, e.y, e.r, 0xff5a4a, 0.3, 0.2, false); w.shake = 0.35; },
            E_WIND => if near { lunge_mob(w, e.id); if e.r > 0. { ring(w, e.x, e.y, e.r, 0xff3a2a, e.x1, 1., true) } },
            E_SWING => { w.lunge = 1.; if e.r > 0. { let (hx, hy) = (w.g.hero.x, w.g.hero.y); ring(w, hx, hy, e.r, el_color(e.kind), 0.16, 0.5, true); } }
            E_HEX => float(w, e.x, e.y + 0.2, "Weakened", 0x9ad0ff, true),
            E_PICK => {
                if e.n > 0 { float(w, e.x, e.y, &format!("+{}", e.n), 0xf2c14a, true); }
                if e.b != 0 { if let Some(it) = w.g.hero.inv().last() { let s = it.name().to_string(); toast(w, &s, RARITY[it.rarity as usize].1); } }
            }
            E_DRINK => { let (hx, hy) = (w.g.hero.x, w.g.hero.y); burst(w, hx, hy, 0.6, 16, Fly { speed: 1.4, up: 3., grav: 1., life: 0.8, ..fly(0xff5a4a) }); }
            E_LEVEL => {
                banner(w, &format!("Level {}", e.n), 0xc08aff);
                let (hx, hy) = (w.g.hero.x, w.g.hero.y);
                burst(w, hx, hy, 0.6, 60, Fly { speed: 3., up: 5., grav: 3., life: 1., ..fly(0xc08aff) });
                log(&format!("level {}", e.n));
            }
            E_FULL => toast(w, "Your pack is full.", 0xffd98a),
            E_NOWAY => toast(w, "There is no way there on foot.", 0xffd98a),
            E_SPENT => toast(w, "Nothing more here.", 0x9a93a8),
            E_SEALED => toast(w, &format!("The way is sealed while {} lives.", FOES[e.kind as usize].name), 0xff8a70),
            E_BOSS => { banner(w, FOES[e.kind as usize].name, 0xff8a70); log(&format!("warden {} wakes", FOES[e.kind as usize].key)); }
            E_SIGIL => {
                banner(w, if e.a != 0 { "The Gloom lifts" } else { "The way opens" }, 0x7de08a);
                if e.a != 0 && !bot { w.modal = M_KING; }
            }
            E_DEEPER => { toast(w, &format!("Depth {}: the Gloom is older here.", e.n + 1), 0xc08aff); log(&format!("deeper {}", e.n)); }
            E_SHRINE => { let s = SHRINES[e.kind as usize]; toast(w, &format!("{}: {}", s.0, s.2), s.1); }
            _ => {}
        }
    }
    w.g.nev = 0;
}

// --- sparks, rings, lightning and words ------------------------------------------------------------------
/// How a burst of sparks flies: the original's Sparks.burst options, with its defaults.
#[derive(Clone, Copy)]
pub struct Fly { pub rgb: u32, pub glow: f32, pub speed: f32, pub up: f32, pub life: f32, pub size: f32, pub grav: f32, pub spread: f32 }
pub const FLY: Fly = Fly { rgb: 0xffa040, glow: 3., speed: 3., up: 2., life: 0.6, size: 0.07, grav: 9., spread: 0.3 };
pub fn fly(rgb: u32) -> Fly { Fly { rgb, ..FLY } }
/// `n` sparks from `h` above the ground at (`x`, `y`). The oldest give way when all are flying.
pub fn burst(w: &mut World, x: f32, y: f32, h: f32, n: usize, f: Fly) {
    let base = crate::scene::height_at(&w.g.zone, x, y) + h;
    for _ in 0..n {
        let i = w.sparks.iter().position(|s| s.t <= 0.).unwrap_or_else(|| (w.vis as usize) % MAX_SPARKS);
        let a = vr(w) * 6.283;
        let s = f.speed * (0.4 + vr(w) * 0.8);
        let (px, pz, py) = (x + (vr(w) - 0.5) * f.spread, y + (vr(w) - 0.5) * f.spread, base + (vr(w) - 0.5) * f.spread);
        let (vz, l, sz) = (f.up * (0.5 + vr(w)), f.life * (0.6 + vr(w) * 0.7), f.size * (0.6 + vr(w) * 0.8));
        w.sparks[i] = Spark { x: px, y: pz, z: py, vx: a.cos() * s, vy: a.sin() * s, vz, t: l, life: l, size: sz, grav: f.grav, glow: f.glow, rgb: f.rgb };
    }
}
fn flash_light(w: &mut World, x: f32, y: f32, rgb: u32, i: f32) {
    w.fl = [x, crate::scene::height_at(&w.g.zone, x, y) + 1., y, i];
    w.fl_rgb = rgb;
}
/// Lightning: a line of hot sparks, and a flash where it lands.
fn bolt(w: &mut World, x0: f32, y0: f32, x1: f32, y1: f32, rgb: u32) {
    let n = 3usize.max((((x1 - x0) as f64).hypot((y1 - y0) as f64) * 3.).ceil() as usize);
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let (x, y) = (x0 + (x1 - x0) * k + (vr(w) - 0.5) * 0.3, y0 + (y1 - y0) * k + (vr(w) - 0.5) * 0.3);
        burst(w, x, y, 0.7, 2, Fly { rgb, speed: 0.4, up: 0.3, grav: 0., life: 0.22, size: 0.11, glow: 5., spread: 0.1 });
    }
    flash_light(w, x1, y1, rgb, 26.);
}
/// What smoulders and drips on its own: trails behind shots, drops from pools, marks on foes, new loot.
fn ambient(w: &mut World, dt: f32) {
    for k in 0..w.g.nshots as usize {
        let s = w.g.shots[k];
        if vr(w) < dt * 20. { burst(w, s.x, s.y, 0.6, 1, Fly { rgb: if s.el == NONE { 0xb264ff } else { el_color(s.el) }, speed: 0.3, up: 0.2, grav: 0., life: 0.25, size: 0.07, ..FLY }); }
    }
    for k in 0..w.g.npools as usize {
        let p = w.g.pools[k];
        if vr(w) < dt * 30. {
            let (a, d) = (vr(w) * 6.283, vr(w) * p.r);
            burst(w, p.x + a.cos() * d, p.y + a.sin() * d, 2.5, 1, Fly { rgb: el_color(p.el), speed: 0.1, up: -3., grav: 6., life: 0.5, size: 0.06, ..FLY });
        }
    }
    if w.screen == PLAY {
        let (hx, hy) = (w.g.hero.x, w.g.hero.y);
        for k in 0..w.g.nmobs as usize {
            let m = w.g.mobs[k];
            if m.dead != 0 || !seen(&w.g, m.x, m.y) || ((m.x - hx) as f64).hypot((m.y - hy) as f64) >= (SIGHT + 2.) as f64 || vr(w) >= dt * 3. { continue; }
            let st = m.st;
            let c = if st.burn > 0. { 0xff8a2a } else if st.poison > 0. { 0x9be07a } else if st.chill > 0. { 0x9fe8ff } else if st.wet > 0. { 0x4aa8ff } else if st.oil > 0. { 0xd9a92c } else { 0 };
            if c != 0 { burst(w, m.x, m.y, 0.5, 2, Fly { rgb: c, speed: 0.5, up: 1.6, grav: 0.5, life: 0.7, size: 0.06, ..FLY }); }
        }
    }
    for k in 0..w.g.ndrops as usize {
        let d = w.g.drops[k];
        if d.id > w.drop_seen {
            w.drop_seen = d.id;
            if d.item.is() { burst(w, d.x, d.y, 0.3, 10, Fly { speed: 1.4, up: 3., ..fly(RARITY[d.item.rarity as usize].1) }); }
        }
    }
}
fn lunge_mob(w: &mut World, id: u32) {
    let i = w.lunges.iter().position(|f| f.0 == id || f.1 <= 0.).unwrap_or(0);
    w.lunges[i] = (id, 1.);
}
fn ring(w: &mut World, x: f32, y: f32, r: f32, rgb: u32, life: f32, from: f32, disc: bool) {
    let i = w.rings.iter().position(|q| q.t <= 0.).unwrap_or(0);
    w.rings[i] = Ring { x, y, r, from, t: life.max(0.05), life: life.max(0.05), rgb, disc: disc as u32 };
}
fn float(w: &mut World, x: f32, y: f32, s: &str, rgb: u32, small: bool) {
    let i = w.floats.iter().position(|f| f.t <= 0.).unwrap_or(0);
    let mut f = Float { x, y, t: 1., rgb, small: small as u8, len: 0, text: [0; 14] };
    let b = s.as_bytes();
    let n = b.len().min(14);
    f.text[..n].copy_from_slice(&b[..n]);
    f.len = n as u8;
    w.floats[i] = f;
}
fn flash_mob(w: &mut World, id: u32) {
    let i = w.hit_flash.iter().position(|f| f.0 == id || f.1 <= 0.).unwrap_or(0);
    w.hit_flash[i] = (id, 0.09);
}
fn fx_step(w: &mut World, dt: f32) {
    for s in w.sparks.iter_mut().filter(|s| s.t > 0.) {
        s.t -= dt;
        s.vz -= s.grav * dt;
        s.x += s.vx * dt; s.y += s.vy * dt; s.z += s.vz * dt;
    }
    for r in w.rings.iter_mut() { r.t -= dt; }
    for f in w.floats.iter_mut() { f.t -= dt; }
    for d in w.dying.iter_mut() { d.t -= dt; }
    for f in w.hit_flash.iter_mut() { f.1 -= dt; }
    for f in w.lunges.iter_mut() { f.1 -= dt * 4.; }
    w.fl[3] = (w.fl[3] - dt * 160.).max(0.);
    for t in w.toasts.iter_mut() { t.t -= dt; }
    w.banner.t -= dt;
    w.shake = (w.shake - dt * 1.6).max(0.);
    w.lunge = (w.lunge - dt * 5.).max(0.);
    w.flash = (w.flash - dt * 1.4).max(0.);
}
