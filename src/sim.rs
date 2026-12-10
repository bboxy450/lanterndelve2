// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve's src/sim.js (https://github.com/bboxy450/lanterndelve), rule for rule; its element
// reactions are adapted from Lanternmarch's combat.js (https://github.com/bboxy450/lanternmarch).

//! The rules, in real time. No drawing: orders in, events out, so the tests can play it natively.
//!
//! An autobattler: the hero strikes and casts by itself (autocast); the player only says where to go.
//! State: `Game` holds the hero, the land, its foes, shots, pools, sentries and drops, and the journey around it
//! (seed, depth, lands found, ways opened, the next horde). It is one block of plain numbers with no pointers, so
//! the host can keep it, rewind it and swap new rules under it.
//! Actions: `order` or `hero.dir` to move, `choose` when `offer` has one, `drink`, `equip` and the rest of the pack,
//! `travel`, and `step`, which moves time on. Everything that happened is left in `ev` for whoever draws it.
//! Invariants (checked by tests/sim.rs after every step): 0 <= life <= max, nobody stands in a wall, every number is
//! finite, a dead foe is gone from the living, the pack never holds more than INV.

use crate::data::*;
use crate::zone::*;

pub const INV: usize = 24;
pub const MAX_MOBS: usize = 224;
pub const MAX_SHOTS: usize = 192;
pub const MAX_DROPS: usize = 96;
pub const MAX_POOLS: usize = 16;
pub const MAX_SENTRIES: usize = 3;
pub const MAX_OFFERS: usize = 32;
pub const MAX_EV: usize = 400;
pub const MAX_PATH: usize = 512;
pub const HORDE_CAP: usize = 70;
pub const MAX_FORGE: u8 = 5;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Marks { pub burn: f32, pub burn_t: f32, pub poison: f32, pub poison_t: f32, pub wet: f32, pub oil: f32, pub oil_t: f32, pub chill: f32, pub frozen: f32, pub weak: f32, pub immune: f32, pub slow: f32 }
impl Marks {
    /// How much of a mark is on (for drawing and the bars).
    pub fn of(&self, m: u8) -> f32 { match m { BURN => self.burn, WET => self.wet, OILED => self.oil, CHILL => self.chill, POISON => self.poison, WEAK => self.weak, FROZEN => self.frozen, _ => 0. } }
}

// --- items -------------------------------------------------------------------------------------------------
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Item {
    /// WEAPON..CHARM, or EMPTY for nothing.
    pub slot: u8, pub rarity: u8, pub el: u8,
    /// The unique rule (ROD..THORNMAIL), or NONE.
    pub u: u8, pub plus: u8,
    /// Which base it is (an index into BASES[slot]), or NONE for a unique.
    pub kind: u8, pub nb: u8, pub ns: u8,
    pub ilvl: u32,
    pub dmg: [f32; 2], pub aps: f32,
    /// What it always gives (besides damage): stat and amount.
    pub bk: [u8; 2], pub bv: [f32; 2],
    /// What its affixes or its legend give.
    pub sk: [u8; 4], pub sv: [f32; 4],
    pub nlen: u8, pub name: [u8; 47],
}
impl Item {
    pub const EMPTY: Item = Item { slot: EMPTY, rarity: 0, el: NONE, u: NONE, plus: 0, kind: NONE, nb: 0, ns: 0, ilvl: 0, dmg: [0.; 2], aps: 0., bk: [0; 2], bv: [0.; 2], sk: [0; 4], sv: [0.; 4], nlen: 0, name: [0; 47] };
    pub fn is(&self) -> bool { self.slot != EMPTY }
    pub fn name(&self) -> &str { core::str::from_utf8(&self.name[..self.nlen as usize]).unwrap_or("?") }
    pub fn set_name(&mut self, s: &str) { let b = s.as_bytes(); let n = b.len().min(47); self.name[..n].copy_from_slice(&b[..n]); self.nlen = n as u8; }
    pub fn weapon(&self) -> bool { self.dmg[1] > 0. }
    pub fn base(&self) -> impl Iterator<Item = (usize, f32)> + '_ { (0..self.nb as usize).map(|i| (self.bk[i] as usize, self.bv[i])) }
    pub fn stats(&self) -> impl Iterator<Item = (usize, f32)> + '_ { (0..self.ns as usize).map(|i| (self.sk[i] as usize, self.sv[i])) }
    pub fn stat(&self, k: usize) -> f32 { self.base().chain(self.stats()).filter(|s| s.0 == k).map(|s| s.1).sum() }
    fn add_base(&mut self, k: usize, v: f32) { self.bk[self.nb as usize] = k as u8; self.bv[self.nb as usize] = v; self.nb += 1; }
    fn add_stat(&mut self, k: usize, v: f32) { self.sk[self.ns as usize] = k as u8; self.sv[self.ns as usize] = v; self.ns += 1; }
    /// The picture it is drawn with.
    pub fn art(&self) -> &'static str { if self.u != NONE { UNIQUES[self.u as usize].art } else if self.kind != NONE { BASES[self.slot as usize][self.kind as usize].art } else { SLOTS[self.slot as usize].2 } }
    /// What kind of thing it is, in words.
    pub fn kind_name(&self) -> &'static str { if self.kind != NONE && self.rarity != PLAIN { BASES[self.slot as usize][self.kind as usize].name } else { SLOTS[self.slot as usize].0 } }
}
fn grow(n: f64, ilvl: u32, k: f64) -> f64 { n * (1. + k * (ilvl as f64 - 1.)) }
fn r1(n: f64) -> f64 { (n * 10.).round() / 10. }
const RARE_A: [&str; 12] = ["Grim", "Ashen", "Hollow", "Bright", "Dusk", "Storm", "Rime", "Ember", "Bone", "Gloom", "Dawn", "Iron"];
const RARE_B: [&str; 12] = ["Thorn", "Vow", "Song", "Fang", "Ward", "Bite", "Crown", "Grasp", "Mark", "Wake", "Lash", "Oath"];
const ANY_SLOT: [u8; 13] = [WEAPON, WEAPON, WEAPON, OFFHAND, OFFHAND, HEAD, HEAD, BODY, BODY, FEET, FEET, CHARM, CHARM];
fn pick<T: Copy>(rng: &mut Rng, a: &[T]) -> T { a[rng.int(a.len())] }
fn scale_base(it: &mut Item, dmg: [f32; 2], aps: f32, stats: &[(usize, f32)], ilvl: u32) {
    if dmg[1] > 0. {
        it.dmg = [grow(dmg[0] as f64, ilvl, 0.16).round().max(1.) as f32, grow(dmg[1] as f64, ilvl, 0.16).round().max(2.) as f32];
        it.aps = aps;
    }
    for &(k, v) in stats { it.add_base(k, if is_pct(k) { v } else { r1(grow(v as f64, ilvl, 0.11)) as f32 }); }
}
/// A thing to wear: of `ilvl`, at least `least` rare, `find` percent luckier, for `slot` (or any).
pub fn make_item(rng: &mut Rng, ilvl: u32, find: f32, least: u8, slot: Option<u8>) -> Item {
    let slot = slot.unwrap_or_else(|| pick(rng, &ANY_SLOT));
    let roll = rng.next() / (1. + find as f64 / 100.);
    let mut rarity = if roll < 0.012 { UNIQUE } else if roll < 0.09 { RARE } else if roll < 0.4 || slot == CHARM { MAGIC } else { PLAIN };
    if rarity < least { rarity = least; }
    let mut it = Item { slot, rarity, ilvl, ..Item::EMPTY };
    if rarity == UNIQUE {
        let pool: Vec<usize> = (0..UNIQUES.len()).filter(|&i| UNIQUES[i].slot == slot).collect();
        if !pool.is_empty() {
            let ui = pick(rng, &pool);
            let u = &UNIQUES[ui];
            for &(k, v) in u.stats { it.add_stat(k, if is_pct(k) { v } else { r1(grow(v as f64, ilvl, 0.1)) as f32 }); }
            scale_base(&mut it, u.dmg, u.aps, u.base, ilvl);
            it.u = ui as u8;
            it.el = u.el;
            it.set_name(u.name);
            return it;
        }
        rarity = RARE;
        it.rarity = RARE;
    }
    let bi = rng.int(BASES[slot as usize].len());
    let b = &BASES[slot as usize][bi];
    it.kind = bi as u8;
    let n = if rarity == RARE { rng.range(3, 4) } else if rarity == MAGIC { rng.range(1, 2) } else { 0 };
    let mut pool: Vec<usize> = (0..AFFIXES.len()).filter(|&i| AFFIXES[i].4 & (1 << slot) != 0).collect();
    let mut words: Vec<(&str, bool)> = vec![];
    let mut i = 0;
    while i < n && !pool.is_empty() {
        let a = pool.remove(rng.int(pool.len()));
        let (word, stat, lo, hi, _, pre) = AFFIXES[a];
        i += 1;
        if it.stats().any(|s| s.0 == stat) { continue; }
        let v = lo as f64 + rng.next() * (hi - lo) as f64;
        it.add_stat(stat, if stat == SKILLSUP { 1. } else if is_pct(stat) { v.round() as f32 } else { r1(grow(v, ilvl, 0.1)) as f32 });
        words.push((word, pre));
    }
    scale_base(&mut it, b.dmg, b.aps, b.stats, ilvl);
    let pre = words.iter().find(|w| w.1);
    let suf = words.iter().find(|w| !w.1);
    if slot == WEAPON { it.el = rng.int(7) as u8; }
    let name = if rarity == RARE { format!("{} {}", pick(rng, &RARE_A), pick(rng, &RARE_B)) } else {
        let mut s = String::new();
        if let Some(p) = pre { s += p.0; s += " "; }
        if it.el != NONE { s += WEAPON_EL[it.el as usize].0; s += " "; }
        s += b.name;
        if let Some(p) = suf { s += " "; s += p.0; }
        s
    };
    it.set_name(&name);
    it
}
/// One number for "is this better": what the built-in player and the green arrow both go by.
pub fn item_score(it: &Item) -> f32 {
    if !it.is() { return 0.; }
    let mut s = if it.u != NONE { 12. } else if it.el != NONE { 6. } else { 0. };
    if it.weapon() { s += (it.dmg[0] + it.dmg[1]) / 2. * it.aps * 4.; }
    for (k, v) in it.base().chain(it.stats()) { s += v * WORTH[k]; }
    s
}
pub fn sell_price(it: &Item) -> i64 { ((3. + it.ilvl as f64 * 1.5) * [1., 3., 8., 20.][it.rarity as usize]).round() as i64 }
pub fn potion_price(g: &Game) -> i64 { 20 + 4 * g.hero.level as i64 }
pub fn gamble_price(g: &Game) -> i64 { 60 + 22 * g.hero.level as i64 }
/// Forging: everything an item gives, a fifth more (whole numbers at least one more), and a +1 on its name; at most
/// MAX_FORGE times, so no number runs away.
pub fn forge(it: &mut Item) {
    let up = |n: f32| (n + 1.).max((n as f64 * (1. + FORGE as f64)).round() as f32);
    it.plus += 1;
    let name = it.name().to_string();
    let bare = match name.rfind(" +") { Some(i) if name[i + 2..].chars().all(|c| c.is_ascii_digit()) && i + 2 < name.len() => &name[..i], _ => &name[..] };
    let named = format!("{bare} +{}", it.plus);
    it.set_name(&named);
    if it.weapon() { it.dmg = [up(it.dmg[0]), up(it.dmg[1])]; }
    for i in 0..it.nb as usize { let k = it.bk[i] as usize; if k != SKILLSUP { it.bv[i] = if is_pct(k) { up(it.bv[i]) } else { r1(it.bv[i] as f64 * (1. + FORGE as f64)) as f32 }; } }
    for i in 0..it.ns as usize { let k = it.sk[i] as usize; if k != SKILLSUP { it.sv[i] = if is_pct(k) { up(it.sv[i]) } else { r1(it.sv[i] as f64 * (1. + FORGE as f64)) as f32 }; } }
}

// --- the hero ------------------------------------------------------------------------------------------------
/// Everything the hero is, worked out from level and what is worn.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Derived { pub s: [f32; NSTAT], pub dmg: [f32; 2], pub avg: f32, pub aps: f32, pub mv: f32, pub life: f32, pub u: u32, pub wel: u8, pub _p: [u8; 3] }
impl Derived { pub fn has(&self, u: u8) -> bool { self.u & (1 << u) != 0 } }

pub const O_NONE: u8 = 0;
pub const O_MOVE: u8 = 1;
pub const O_PICK: u8 = 2;
pub const O_USE: u8 = 3;
/// Buffs: shrine and skill clocks, in seconds left.
pub const B_AEGIS: usize = 0;
pub const B_VENOM: usize = 1;
pub const B_STORM: usize = 2;
pub const B_HASTE: usize = 3;
pub const B_ATK: usize = 4;
pub const B_DEF: usize = 5;
pub const B_LORE: usize = 6;

/// A card: learn or rank a skill (`id` is the hero's skill slot), a perk (`id` into PERKS), something to wear, or
/// the forge for what is worn at `id`.
pub const C_LEARN: u8 = 0;
pub const C_RANK: u8 = 1;
pub const C_PERK: u8 = 2;
pub const C_ITEM: u8 = 3;
pub const C_FORGE: u8 = 4;
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Card { pub t: u8, pub id: u8, pub _p: [u8; 2], pub item: Item }
pub const K_LEVEL: u8 = 0;
pub const K_CHEST: u8 = 1;
/// A level, a chest, a champion or a warden: three cards, drawn the first time it is looked at.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Offer { pub kind: u8, pub least: u8, pub from: u8, pub drawn: u8, pub n: u8, pub _p: [u8; 3], pub lvl: u32, pub cards: [Card; 3] }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeroS {
    pub cls: u8, pub dead: u8, pub moving: u8, pub has_dir: u8, pub order: u8, pub has_path: u8, pub ninv: u8, pub noffers: u8,
    pub level: u32, pub kills: u32, pub deaths: u32, pub potions: u32,
    pub xp: i64, pub gold: i64,
    pub x: f32, pub y: f32, pub face: f32, pub r: f32, pub life: f32,
    pub atk: f32, pub tick: f32, pub wisp_at: f32, pub repath: f32, pub stall: f32,
    pub dir: [f32; 2],
    /// The order: where to (move), or which drop (pick) or thing (use).
    pub ox: f32, pub oy: f32, pub oid: u32,
    pub plen: u16, pub phead: u16, pub path: [u16; MAX_PATH],
    pub ranks: [u8; 4], pub perks: [u8; 12],
    pub cds: [f32; 4], pub pcd: f32,
    pub buffs: [f32; 7], pub storm_n: f32, pub storm_at: f32, pub venom_n: f32,
    pub st: Marks,
    pub inv: [Item; INV + 1],
    pub eq: [Item; WORN],
    pub offers: [Offer; MAX_OFFERS],
    pub d: Derived,
}
impl HeroS {
    pub fn inv(&self) -> &[Item] { &self.inv[..self.ninv as usize] }
    pub fn path(&self) -> &[u16] { &self.path[self.phead as usize..self.plen as usize] }
    pub fn rank(&self, id: usize) -> u8 { HEROES[self.cls as usize].skills.iter().position(|&s| s == id).map_or(0, |i| self.ranks[i]) }
    fn push_inv(&mut self, it: Item) { self.inv[self.ninv as usize] = it; self.ninv += 1; }
    fn remove_inv(&mut self, i: usize) -> Item { let it = self.inv[i]; self.inv.copy_within(i + 1..self.ninv as usize, i); self.ninv -= 1; self.inv[self.ninv as usize] = Item::EMPTY; it }
    pub fn offers(&self) -> &[Offer] { &self.offers[..self.noffers as usize] }
    fn push_offer(&mut self, kind: u8, lvl: u32, least: u8, from: u8) {
        if (self.noffers as usize) < MAX_OFFERS {
            self.offers[self.noffers as usize] = Offer { kind, least, from, drawn: 0, n: 0, _p: [0; 3], lvl, cards: [Card { t: 0, id: 0, _p: [0; 2], item: Item::EMPTY }; 3] };
            self.noffers += 1;
        }
    }
}

// --- foes, and what flies and lies about -------------------------------------------------------------------------
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Mob {
    pub id: u32, pub key: u8, pub champ: u8, pub boss: u8, pub horde: u8, pub awake: u8, pub act: u8, pub dead: u8, pub _p: u8,
    pub lvl: u32, pub brood: u32, pub casts: u32,
    pub x: f32, pub y: f32, pub r: f32, pub face: f32, pub hp: f32, pub max_hp: f32, pub dmg: f32, pub spd: f32,
    pub cd: f32, pub wind: f32, pub move_at: f32, pub dash: f32, pub dash_cd: f32, pub dash_a: f32, pub reach: f32,
    pub st: Marks,
}
impl Mob { pub fn def(&self) -> &'static Foe { &FOES[self.key as usize] } }

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub id: u32, pub hero: u8, pub el: u8, pub crit: u8, pub blade: u8, pub basic: u8, pub nhit: u8, pub gone: u8, pub _p: u8,
    pub src: u32, pub lvl: u32,
    pub x: f32, pub y: f32, pub vx: f32, pub vy: f32, pub life: f32, pub dmg: f32, pub splash: f32, pub pierce: i32,
    pub mark: Mark, pub hit: [u32; 6],
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Ground { pub x: f32, pub y: f32, pub r: f32, pub t: f32, pub tick: f32, pub next: f32, pub dmg: f32, pub slow: f32, pub el: u8, pub _p: [u8; 3], pub mark: Mark }
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Sentry { pub id: u32, pub x: f32, pub y: f32, pub t: f32, pub rate: f32, pub next: f32, pub range: f32, pub dmg: f32, pub el: u8, pub _p: [u8; 3], pub mark: Mark }
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Drop { pub id: u32, pub gold: i64, pub potion: u8, pub _p: [u8; 3], pub x: f32, pub y: f32, pub far: f32, pub item: Item }

// --- what happened, for whoever draws it ----------------------------------------------------------------------------
pub const E_HIT: u8 = 1;
pub const E_HURT: u8 = 2;
pub const E_DIE: u8 = 3;
pub const E_REACT: u8 = 4;
pub const E_ARC: u8 = 5;
pub const E_CAST: u8 = 6;
pub const E_SPLASH: u8 = 7;
pub const E_NOVA: u8 = 8;
pub const E_WIND: u8 = 9;
pub const E_SWING: u8 = 10;
pub const E_HEX: u8 = 11;
pub const E_PICK: u8 = 12;
pub const E_DROP: u8 = 13;
pub const E_DRINK: u8 = 14;
pub const E_LEVEL: u8 = 15;
pub const E_OPEN: u8 = 16;
pub const E_SHRINE: u8 = 17;
pub const E_WELL: u8 = 18;
pub const E_ZONE: u8 = 19;
pub const E_GATE: u8 = 20;
pub const E_SHOP: u8 = 21;
pub const E_REST: u8 = 22;
pub const E_DEAD: u8 = 23;
pub const E_FULL: u8 = 24;
pub const E_NOWAY: u8 = 25;
pub const E_SPENT: u8 = 26;
pub const E_SEALED: u8 = 27;
pub const E_BOSS: u8 = 28;
pub const E_SIGIL: u8 = 29;
pub const E_DEEPER: u8 = 30;
pub const E_CHOSE: u8 = 31;
pub const E_DASH: u8 = 32;
/// What a blow was: an element (0..7), or one of these.
pub const K_HIT: u8 = 10;
pub const K_BURN: u8 = 11;
pub const K_POISON: u8 = 12;
pub const K_BLAST: u8 = 13;
pub const K_STEAM: u8 = 14;
pub const K_THORNS: u8 = 15;
/// Reactions.
pub const R_IMMUNE: u8 = 0;
pub const R_FREEZE: u8 = 1;
pub const R_EXPLODE: u8 = 2;
pub const R_THAW: u8 = 3;
pub const R_STEAM: u8 = 4;
pub const R_SCALD: u8 = 5;
pub const R_QUENCH: u8 = 6;
pub const R_CONDUCT: u8 = 7;
pub const R_SHATTER: u8 = 8;
/// [label, colour, sparks]
pub const REACT: [(&str, u32, u32); 9] = [
    ("IMMUNE", 0x9a93a8, 0), ("FROZEN", 0x9fe8ff, 30), ("EXPLOSION", 0xffb040, 60), ("THAW", 0x7fc8ff, 12), ("STEAM", 0xe0e4f0, 30),
    ("SCALD", 0xffd0b0, 24), ("QUENCHED", 0x9fe8ff, 12), ("CONDUCT", 0xc9a0ff, 30), ("SHATTER", 0xe8fbff, 40),
];
/// One thing that happened. `kind` is what kind (a blow, a reaction, a skill's element...), `a` a flag (a crit, a
/// wisp, the King), `n` a number, `id` whose.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Ev { pub t: u8, pub kind: u8, pub a: u8, pub b: u8, pub id: u32, pub n: i64, pub x: f32, pub y: f32, pub x1: f32, pub y1: f32, pub r: f32 }

/// The land last left, as it was left, until another is walked into.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Kept { pub key: u8, pub _p: [u8; 3], pub nmobs: u32, pub ndrops: u32, pub boss_id: u32, pub zone: Zone, pub mobs: [Mob; MAX_MOBS], pub drops: [Drop; MAX_DROPS] }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Game {
    pub seed: u32, pub rng: Rng, pub t: f64,
    pub depth: u32, pub visits: u32, pub next_id: u32,
    /// Lands found and ways opened, a bit per land.
    pub found: u32, pub opened: u32,
    pub zone_key: u8, pub has_back: u8, pub back_key: u8, pub _p: u8,
    pub back: [f32; 2],
    pub boss_id: u32, pub wave: f32, pub waves: u32, pub flow_at: i32,
    pub stat_kills: u32, pub stat_gold: i64,
    pub nmobs: u32, pub nshots: u32, pub npools: u32, pub nsentries: u32, pub ndrops: u32, pub nev: u32,
    pub hero: HeroS,
    pub zone: Zone,
    pub mobs: [Mob; MAX_MOBS],
    pub shots: [Shot; MAX_SHOTS],
    pub pools: [Ground; MAX_POOLS],
    pub sentries: [Sentry; MAX_SENTRIES],
    pub drops: [Drop; MAX_DROPS],
    pub flow: [f32; MT],
    pub kept: Kept,
    pub ev: [Ev; MAX_EV],
}

/// Who a mark or a reaction lands on.
#[derive(Clone, Copy, PartialEq)]
enum U { H, M(usize) }
/// What a blow carries.
#[derive(Clone, Copy)]
pub struct Blow { pub el: u8, pub mark: Mark, pub crit: bool, pub basic: bool, pub blade: bool, pub arc: bool }
impl Blow {
    pub const PLAIN: Blow = Blow { el: NONE, mark: NO_MARK, crit: false, basic: false, blade: false, arc: true };
    pub fn el(el: u8) -> Blow { Blow { el, ..Blow::PLAIN } }
}
/// What a new foe brings with it.
#[derive(Clone, Copy, Default)]
struct Extra { champ: Option<u8>, boss: bool, horde: bool, awake: bool, up: u32, brood: u32 }
/// What a shot is made of.
struct ShotSpec { hero: bool, speed: f32, dmg: f32, el: u8, mark: Mark, pierce: i32, splash: f32, crit: bool, blade: bool, basic: bool, lvl: u32, src: u32, range: f32 }
impl ShotSpec { fn new(hero: bool, speed: f32, dmg: f32, el: u8, mark: Mark) -> ShotSpec { ShotSpec { hero, speed, dmg, el, mark, pierce: 0, splash: 0., crit: false, blade: false, basic: false, lvl: 0, src: 0, range: 0. } } }

fn hyp(x: f32, y: f32) -> f32 { (x as f64).hypot(y as f64) as f32 }
fn round(n: f32) -> f32 { (n as f64).round() as f32 }

impl Game {
    // --- the living ---
    pub fn mobs(&self) -> impl Iterator<Item = &Mob> { self.mobs[..self.nmobs as usize].iter().filter(|m| m.dead == 0) }
    pub fn live(&self) -> usize { self.mobs().count() }
    fn ids(&self) -> Vec<usize> { (0..self.nmobs as usize).filter(|&i| self.mobs[i].dead == 0).collect() }
    pub fn mob(&self, id: u32) -> Option<usize> { (0..self.nmobs as usize).find(|&i| self.mobs[i].id == id && self.mobs[i].dead == 0) }
    pub fn shots(&self) -> &[Shot] { &self.shots[..self.nshots as usize] }
    pub fn drops(&self) -> &[Drop] { &self.drops[..self.ndrops as usize] }
    pub fn pools(&self) -> &[Ground] { &self.pools[..self.npools as usize] }
    pub fn sentries(&self) -> &[Sentry] { &self.sentries[..self.nsentries as usize] }
    pub fn ev(&self) -> &[Ev] { &self.ev[..self.nev as usize] }
    pub fn found(&self, k: u8) -> bool { self.found & (1 << k) != 0 }
    pub fn opened(&self, k: u8) -> bool { self.opened & (1 << k) != 0 }
    fn emit(&mut self, e: Ev) { if (self.nev as usize) < MAX_EV { self.ev[self.nev as usize] = e; self.nev += 1; } }
    fn next_id(&mut self) -> u32 { let i = self.next_id; self.next_id += 1; i }
    fn has(&self, u: u8) -> bool { self.hero.d.has(u) }
    fn marks(&self, u: U) -> &Marks { match u { U::H => &self.hero.st, U::M(i) => &self.mobs[i].st } }
    fn st(&mut self, u: U) -> &mut Marks { match u { U::H => &mut self.hero.st, U::M(i) => &mut self.mobs[i].st } }
    fn at(&self, u: U) -> (f32, f32) { match u { U::H => (self.hero.x, self.hero.y), U::M(i) => (self.mobs[i].x, self.mobs[i].y) } }
    fn gone(&self, u: U) -> bool { match u { U::H => false, U::M(i) => self.mobs[i].hp <= 0. } }
    fn dist_h(&self, i: usize) -> f32 { hyp(self.mobs[i].x - self.hero.x, self.mobs[i].y - self.hero.y) }
    fn dist_m(&self, i: usize, j: usize) -> f32 { hyp(self.mobs[i].x - self.mobs[j].x, self.mobs[i].y - self.mobs[j].y) }
    /// The living within `r` (plus their own size) of (x, y).
    pub fn within(&self, x: f32, y: f32, r: f32) -> Vec<usize> { self.ids().into_iter().filter(|&i| hyp(self.mobs[i].x - x, self.mobs[i].y - y) < r + self.mobs[i].r).collect() }
    fn by_dist(&self, v: &mut [usize], x: f32, y: f32) { v.sort_by(|&a, &b| hyp(self.mobs[a].x - x, self.mobs[a].y - y).partial_cmp(&hyp(self.mobs[b].x - x, self.mobs[b].y - y)).unwrap()); }
    /// Throw away the fallen, the spent and the gone, keeping the order of the rest.
    fn compact(&mut self) {
        let mut n = 0;
        for i in 0..self.nmobs as usize { if self.mobs[i].dead == 0 { self.mobs[n] = self.mobs[i]; n += 1; } }
        self.nmobs = n as u32;
        let mut n = 0;
        for i in 0..self.nshots as usize { if self.shots[i].gone == 0 { self.shots[n] = self.shots[i]; n += 1; } }
        self.nshots = n as u32;
    }
}

pub fn slot_keys() -> core::ops::Range<usize> { 0..WORN }
/// The places an item of `slot` can be worn.
pub fn keys_for(slot: u8) -> Vec<usize> { (0..WORN).filter(|&k| WORN_SLOT[k] == slot).collect() }

/// Everything the hero is, worked out from level and what is worn. Call after either changes.
pub fn refresh(g: &mut Game) {
    let h = &mut g.hero;
    let who = &HEROES[h.cls as usize];
    let mut s = [0f64; NSTAT];
    for (k, &n) in h.perks.iter().enumerate() { s[PERKS[k].stat] += PERKS[k].n as f64 * n as f64; }
    let mut dmg = [1f64, 3.];
    let mut aps = 1f64;
    s[ARMOR] = 0.;
    s[LIFEREGEN] += 0.6 + 0.05 * h.level as f64;
    let mut u = 0u32;
    let mut wel = NONE;
    s[LIFE] += who.life as f64 + who.grow as f64 * (h.level as f64 - 1.);
    for it in h.eq.iter().filter(|i| i.is()) {
        if it.weapon() { dmg = [it.dmg[0] as f64, it.dmg[1] as f64]; aps = it.aps as f64; }
        for (k, v) in it.base().chain(it.stats()) { s[k] += v as f64; }
        if it.u != NONE { u |= 1 << it.u; }
        if it.el != NONE { wel = it.el; s[el_pct(it.el)] += 15.; if it.el == AIR { s[APSPCT] += 12.; } }
    }
    let aegis = h.rank(AEGIS);
    if aegis > 0 { s[GUARD] += AEGIS_GUARD[0] as f64 + AEGIS_GUARD[1] as f64 * ((MAX_RANK + 3) as f64).min(aegis as f64 + s[SKILLSUP]); }
    let dmg = dmg.map(|n| ((n + s[DMGFLAT]) * (1. + s[DMGPCT] / 100.) * POWER as f64).round());
    let avg = (dmg[0] + dmg[1]) / 2.;
    let aps = aps * who.basic.aps as f64 * (1. + s[APSPCT] / 100.);
    let mv = 4.3 * (1. + s[MOVEPCT] / 100.);
    let life = s[LIFE].round();
    s[RESALL] = s[RESALL].min(60.);
    s[CRIT] += 5.;
    s[CDPCT] = s[CDPCT].min(50.);
    s[GUARD] = s[GUARD].min(60.);
    h.d = Derived { s: s.map(|v| v as f32), dmg: dmg.map(|v| v as f32), avg: avg as f32, aps: aps as f32, mv: mv as f32, life: life as f32, u, wel, _p: [0; 3] };
    h.life = h.life.min(h.d.life);
}
/// A skill's rank with what is worn: 0 if not learned. `id` indexes SKILLS.
pub fn rank_of(g: &Game, id: usize) -> u32 { let r = g.hero.rank(id); if r == 0 { 0 } else { ((MAX_RANK + 3) as f32).min(r as f32 + g.hero.d.s[SKILLSUP]) as u32 } }

/// Begin a journey: `g` is made anew in place.
pub fn new_game_in(g: &mut Game, seed: u32, cls: usize) {
    unsafe { core::ptr::write_bytes(g as *mut Game, 0, 1) };
    g.seed = seed;
    g.rng = Rng::new(seed ^ 0x51f15e);
    g.found = 1 << KEEP;
    g.next_id = 1;
    g.zone_key = NONE;
    g.kept.key = NONE;
    g.flow_at = -1;
    let h = &mut g.hero;
    h.cls = cls as u8;
    h.level = 1;
    h.r = 0.3;
    h.life = HEROES[cls].life;
    h.potions = 3;
    h.ranks[0] = 1;
    h.inv = [Item::EMPTY; INV + 1];
    h.eq = [Item::EMPTY; WORN];
    let (bi, name) = match cls { DUSK => (2, "Twin Daggers"), EMBER => (3, "Mace"), _ => (0, "Shortsword") };
    let mut w = Item { slot: WEAPON, rarity: PLAIN, ilvl: 1, kind: bi, dmg: [3., 6.], aps: 1., ..Item::EMPTY };
    w.set_name(name);
    h.eq[0] = w;
    refresh(g);
    g.hero.life = g.hero.d.life;
    enter_zone(g, KEEP, None);
}
pub fn new_game(seed: u32, cls: usize) -> Box<Game> {
    let mut g: Box<Game> = unsafe { Box::new_zeroed().assume_init() };
    new_game_in(&mut g, seed, cls);
    g
}

// --- lands -----------------------------------------------------------------------------------------------------
fn spawn_mob(g: &mut Game, key: u8, x: f32, y: f32, ex: Extra) -> Option<usize> {
    let def = &FOES[key as usize];
    let lvl = g.zone.lvl + if def.boss { 2 } else { g.rng.int(3) as u32 } + ex.up;
    let r = 0.3 * if def.size > 0. { def.size } else if def.tier >= 3 { 1.15 } else { 1. };
    let cd = g.rng.f();
    let move_at = 3. + g.rng.f() * 2.;
    let champ = ex.champ.unwrap_or(NONE);
    let k = (lvl - 1) as f64;
    let max_hp = (def.hp as f64 * (1. + 0.26 * k + 0.008 * k * k) * if champ == STOUT { 3. } else if champ != NONE { 1.8 } else { 1. }).round() as f32;
    let mut m = Mob {
        id: 0, key, champ, boss: ex.boss as u8, horde: ex.horde as u8, awake: ex.awake as u8, act: 0, dead: 0, _p: 0, lvl, brood: ex.brood, casts: 0,
        x, y, r, face: 0., hp: max_hp, max_hp, dmg: (def.dmg as f64 * (1. + 0.15 * k) * if champ != NONE { 1.25 } else { 1. }) as f32,
        spd: def.spd * if champ == SWIFT { 1.5 } else { 1. }, cd, wind: 0., move_at, dash: 0., dash_cd: 0., dash_a: 0., reach: 0., st: Marks::default(),
    };
    let girth = m.r.min(0.45);
    let mut n = 0;
    while n < 30 && !g.zone.fits(m.x, m.y, girth) { m.x = x + (g.rng.f() - 0.5) * 3.; m.y = y + (g.rng.f() - 0.5) * 3.; n += 1; }
    if !g.zone.fits(m.x, m.y, girth) || g.nmobs as usize >= MAX_MOBS { return None; }
    m.id = g.next_id();
    let i = g.nmobs as usize;
    g.mobs[i] = m;
    g.nmobs += 1;
    Some(i)
}
/// Walk into a land. The last land you were in is as you left it (its foes asleep again) until you walk into
/// another; any other is made anew from the seed. `at` puts the hero somewhere other than its gate.
pub fn enter_zone(g: &mut Game, key: u8, at: Option<[f32; 2]>) {
    g.compact();
    if g.zone_key != NONE && g.zone.safe == 0 {
        g.kept.key = g.zone_key;
        g.kept.zone = g.zone;
        let mut n = 0;
        for i in 0..g.nmobs as usize { if g.mobs[i].horde == 0 && g.mobs[i].dead == 0 { g.kept.mobs[n] = g.mobs[i]; n += 1; } }
        g.kept.nmobs = n as u32;
        g.kept.drops = g.drops;
        g.kept.ndrops = g.ndrops;
        g.kept.boss_id = g.boss_id;
    }
    if !LANDS[key as usize].safe && g.kept.key != key { g.kept.key = NONE; }
    g.zone_key = key;
    g.nshots = 0; g.npools = 0; g.nsentries = 0; g.flow_at = -1; g.wave = 3.; g.waves = 0;
    if g.kept.key == key {
        g.zone = g.kept.zone;
        g.mobs = g.kept.mobs; g.nmobs = g.kept.nmobs;
        g.drops = g.kept.drops; g.ndrops = g.kept.ndrops;
        g.boss_id = g.kept.boss_id;
        for m in g.mobs[..g.nmobs as usize].iter_mut() { m.awake = 0; m.wind = 0.; m.act = 0; }
    } else {
        let seed = g.seed.wrapping_add(g.visits.wrapping_mul(7919));
        g.visits += 1;
        let (z, packs) = gen_zone(key, seed, g.depth);
        g.zone = *z;
        g.nmobs = 0; g.ndrops = 0; g.boss_id = 0;
        for p in &packs {
            for (i, &k) in p.keys.iter().enumerate() {
                let x = p.x + (g.rng.f() - 0.5) * 2.4;
                let y = p.y + (g.rng.f() - 0.5) * 2.4;
                let champ = if p.champ && i == 0 { Some(g.rng.int(CHAMPS.len()) as u8) } else { None };
                spawn_mob(g, k, x, y, Extra { champ, ..Extra::default() });
            }
        }
        if g.zone.boss_key != NONE {
            let [bx, by] = g.zone.boss;
            if let Some(b) = spawn_mob(g, g.zone.boss_key, bx, by, Extra { boss: true, ..Extra::default() }) { g.boss_id = g.mobs[b].id; }
        }
    }
    let [x, y] = at.unwrap_or(g.zone.spawn);
    let h = &mut g.hero;
    h.x = x; h.y = y; h.order = O_NONE; h.has_path = 0; h.has_dir = 0; h.st = Marks::default();
    g.found |= 1 << key;
    if g.zone.safe != 0 { g.hero.life = g.hero.d.life; g.hero.buffs = [0.; 7]; }
    g.emit(Ev { t: E_ZONE, kind: key, ..Ev::default() });
}
pub fn travel(g: &mut Game, key: u8) { if g.found(key) && g.hero.dead == 0 { enter_zone(g, key, None); } }
/// The lantern's road: from anywhere out there straight home, and from home back to the very spot.
pub fn recall(g: &mut Game) -> bool {
    if g.hero.dead != 0 { return false; }
    if g.zone.safe == 0 { g.has_back = 1; g.back_key = g.zone_key; g.back = [g.hero.x, g.hero.y]; enter_zone(g, KEEP, None); return true; }
    if g.has_back == 0 { return false; }
    g.has_back = 0;
    enter_zone(g, g.back_key, Some(g.back));
    true
}
pub fn respawn(g: &mut Game) -> i64 {
    let lost = (g.hero.gold as f64 * 0.1).floor() as i64;
    g.hero.dead = 0; g.hero.gold -= lost; g.hero.deaths += 1;
    refresh(g);
    enter_zone(g, KEEP, None);
    lost
}
pub fn is_sealed(g: &Game) -> bool { g.boss_id != 0 && !g.opened(g.zone_key) && g.mob(g.boss_id).is_some() }

// --- marks and reactions -----------------------------------------------------------------------------------------
fn react(g: &mut Game, u: U, kind: u8) { let (x, y) = g.at(u); g.emit(Ev { t: E_REACT, kind, x, y, ..Ev::default() }); }
fn add_mark(g: &mut Game, u: U, key: u8, n: f32) {
    if !(n > 0.) || g.gone(u) { return; }
    let long = if u != U::H && g.has(CIRCLET) { 1.5 } else { 1. };
    if let U::M(i) = u { if mark_el(key) != NONE && g.mobs[i].def().resist == mark_el(key) { react(g, u, R_IMMUNE); return; } }
    let st = g.st(u);
    match key {
        BURN => { st.burn = (st.burn + n).min(n * 6.); st.burn_t = 4. * long; }
        POISON => { st.poison = (st.poison + n).min(n * 8.); st.poison_t = 7. * long; }
        WET => st.wet = st.wet.max(n * long),
        CHILL => st.chill = st.chill.max(n * long),
        WEAK => st.weak = st.weak.max(n),
        OILED => { st.oil = (st.oil + n).min(9.); st.oil_t = 9. * long; if st.burn > 0. { explode(g, u); } }
        _ => {}
    }
}
fn freeze(g: &mut Game, u: U, secs: f32) {
    let boss = match u { U::M(i) => g.mobs[i].boss != 0, U::H => false };
    let st = g.st(u);
    if st.frozen > 0. { return; }
    if st.immune > 0. || u == U::H { st.chill = st.chill.max(secs); if u == U::H { st.slow = st.slow.max(1.); } return; }
    st.frozen = secs * if boss { 0.45 } else { 1. };
    st.immune = st.frozen + if boss { 7. } else { 3. };
    st.chill = 0.; st.wet = 0.;
    react(g, u, R_FREEZE);
}
fn explode(g: &mut Game, u: U) {
    let big = if g.has(FLINT) { 1.5 } else { 1. };
    let st = g.st(u);
    let n = st.oil;
    st.oil = 0.; st.oil_t = 0.;
    react(g, u, R_EXPLODE);
    let U::M(me) = u else { let l = g.hero.d.life; hurt_hero(g, n * 0.03 * l, FIRE, None); return; };
    let d = &g.hero.d;
    let dmg = n * d.avg * 0.85 * big * (1. + (d.s[el_pct(OIL)] + d.s[el_pct(FIRE)]) / 100.);
    let burn = d.avg * 0.2;
    for m in g.ids() {
        if m != me && g.dist_m(m, me) < 2.5 * big { raw_damage(g, m, dmg * 0.5, K_BLAST); if g.mobs[m].hp > 0. { add_mark(g, U::M(m), BURN, burn); } }
    }
    raw_damage(g, me, dmg, K_BLAST);
}
/// An element touches a unit: what is already on it reacts. Returns what the blow itself is multiplied by.
fn touch(g: &mut Game, u: U, el: u8) -> f32 {
    if (el == FIRE || el == STORM) && g.st(u).oil > 0. { explode(g, u); }
    if g.gone(u) { return 1.; }
    match el {
        FIRE => {
            let st = g.st(u);
            if st.frozen > 0. { st.frozen = 0.; st.wet = 2.; react(g, u, R_THAW); }
            else if st.wet > 0. {
                st.wet = 0.;
                react(g, u, R_STEAM);
                if let U::M(me) = u { for m in g.ids() { if g.dist_m(m, me) < 3.2 { add_mark(g, U::M(m), WEAK, 5.); } } }
            }
            g.st(u).chill = 0.;
        }
        WATER => {
            let st = g.st(u);
            if st.burn > 0. {
                let n = st.burn * 4.;
                st.burn = 0.; st.burn_t = 0.;
                react(g, u, R_SCALD);
                match u { U::H => hurt_hero(g, n, NONE, None), U::M(i) => raw_damage(g, i, n, K_STEAM) }
            }
            if g.st(u).chill > 0. && !g.gone(u) { freeze(g, u, 2.4); }
        }
        FROST => {
            let st = g.st(u);
            if st.burn > 0. { st.burn = 0.; st.burn_t = 0.; react(g, u, R_QUENCH); }
            if g.st(u).wet > 0. { freeze(g, u, 2.4); }
        }
        STORM if u != U::H && g.marks(u).wet > 0. => { g.st(u).wet = 0.; react(g, u, R_CONDUCT); return 2.; }
        _ => {}
    }
    1.
}
/// Damage with no element and no reaction: burns, blasts, thorns. Handles the death.
fn raw_damage(g: &mut Game, m: usize, n: f32, kind: u8) {
    if g.mobs[m].hp <= 0. || !(n > 0.) { return; }
    let n = round(n).max(1.);
    g.mobs[m].hp -= n;
    g.mobs[m].awake = 1;
    let (id, x, y) = (g.mobs[m].id, g.mobs[m].x, g.mobs[m].y);
    g.emit(Ev { t: E_HIT, id, x, y, n: n as i64, kind, ..Ev::default() });
    if g.mobs[m].hp <= 0. { kill(g, m); }
}
/// The hero strikes a foe.
pub fn hit_mob(g: &mut Game, m: usize, amount: f32, o: Blow) {
    if g.mobs[m].hp <= 0. { return; }
    let el = o.el;
    let iced = g.mobs[m].st.frozen > 0.; // the blow that freezes is not the blow that shatters
    let mut k = if el != NONE { touch(g, U::M(m), el) } else { 1. };
    if g.mobs[m].hp <= 0. { return; }
    let def = g.mobs[m].def();
    let d = g.hero.d;
    if el != NONE { k *= 1. + d.s[el_pct(el)] / 100.; }
    if el != NONE && def.weak == el { k *= 1.5; } else if el != NONE && def.resist == el { k *= 0.5; }
    if def.armor > 0. && (el == NONE || def.weak != el) { k *= 1. - def.armor; }
    if g.hero.buffs[B_ATK] > 0. { k *= 1.5; }
    if iced && g.mobs[m].st.frozen > 0. && el != FIRE { k *= if g.has(PICK) { 3. } else { 2. }; g.mobs[m].st.frozen = 0.; react(g, U::M(m), R_SHATTER); }
    if o.crit { k *= 2.; }
    let n = round(amount * k).max(1.);
    g.mobs[m].hp -= n;
    g.mobs[m].awake = 1;
    let (id, x, y) = (g.mobs[m].id, g.mobs[m].x, g.mobs[m].y);
    g.emit(Ev { t: E_HIT, id, x, y, n: n as i64, kind: if el != NONE { el } else { K_HIT }, a: o.crit as u8, ..Ev::default() });
    if k >= 2. && el == STORM && o.arc {
        for f in g.ids() {
            if f != m && g.dist_m(f, m) < 3.6 {
                let (fx, fy) = (g.mobs[f].x, g.mobs[f].y);
                g.emit(Ev { t: E_ARC, x, y, x1: fx, y1: fy, ..Ev::default() });
                let amt = n * if g.has(ROD) { 1. } else { 0.5 } / if g.mobs[f].def().weak == STORM { 1.5 } else { 1. };
                hit_mob(g, f, amt, Blow { arc: false, ..Blow::el(STORM) });
            }
        }
    }
    if o.basic && d.s[LIFEONHIT] > 0. { g.hero.life = d.life.min(g.hero.life + d.s[LIFEONHIT]); }
    if g.mobs[m].hp <= 0. { kill(g, m); return; }
    if o.mark.0 != NONE { add_mark(g, U::M(m), o.mark.0, o.mark.1); }
    if g.hero.buffs[B_VENOM] > 0. && (o.basic || o.blade) { let n = g.hero.venom_n; add_mark(g, U::M(m), POISON, n); }
}
/// Put something on the ground near (x, y), where a hero can reach it.
fn drop_at(g: &mut Game, x: f32, y: f32, gold: i64, potion: bool, item: Item) {
    let (mut px, mut py) = (x, y);
    for n in 0..24 {
        let a = g.rng.f() * 6.283;
        let r = 0.3 + g.rng.f() * (0.8 + n as f32 * 0.08);
        px = x + a.cos() * r; py = y + a.sin() * r;
        if g.zone.fits(px, py, 0.3) { break; }
        px = g.hero.x; py = g.hero.y;
    }
    if g.ndrops as usize >= MAX_DROPS { // full: the oldest coin or draught makes room; a thing to wear never does
        match (0..g.ndrops as usize).find(|&i| !g.drops[i].item.is()) {
            Some(i) => { g.drops.copy_within(i + 1..g.ndrops as usize, i); g.ndrops -= 1; }
            None => return,
        }
    }
    let id = g.next_id();
    g.drops[g.ndrops as usize] = Drop { id, gold, potion: potion as u8, _p: [0; 3], x: px, y: py, far: 0., item };
    g.ndrops += 1;
    g.emit(Ev { t: E_DROP, ..Ev::default() });
}
fn kill(g: &mut Game, m: usize) {
    if g.mobs[m].dead != 0 { return; }
    g.mobs[m].dead = 1;
    g.mobs[m].hp = 0.;
    let mb = g.mobs[m];
    let def = mb.def();
    g.emit(Ev { t: E_DIE, id: mb.id, x: mb.x, y: mb.y, a: mb.boss, kind: mb.key, ..Ev::default() });
    if mb.champ == VOLATILE {
        g.emit(Ev { t: E_REACT, kind: R_EXPLODE, x: mb.x, y: mb.y, ..Ev::default() });
        if hyp(mb.x - g.hero.x, mb.y - g.hero.y) < 2.4 { hurt_hero(g, mb.dmg * 1.6, FIRE, None); }
    }
    if mb.brood != 0 { return; } // what a warden calls up is worth nothing
    g.stat_kills += 1;
    g.hero.kills += 1;
    let tier = def.tier;
    let ilvl = mb.lvl;
    let d = g.hero.d;
    let xp = [0., 5., 9., 14., 70., 180.][tier as usize] * (1. + 0.22 * (mb.lvl as f64 - 1.)) * if mb.champ != NONE { 3. } else { 1. } * if mb.horde != 0 { 0.25 } else { 1. }
        * if g.hero.buffs[B_LORE] > 0. { 1.5 } else { 1. } * (1. + d.s[XPPCT] as f64 / 100.);
    gain_xp(g, xp);
    let d = g.hero.d;
    if d.s[LIFEONKILL] > 0. { g.hero.life = d.life.min(g.hero.life + d.s[LIFEONKILL]); }
    if g.has(CLEAVER) { g.hero.life = d.life.min(g.hero.life + d.life * 0.1); }
    if g.has(SPURS) { g.hero.buffs[B_HASTE] = g.hero.buffs[B_HASTE].max(3.); }
    let gold_k = 1. + d.s[GOLDPCT] as f64 / 100.;
    if mb.boss != 0 {
        g.hero.push_offer(K_CHEST, ilvl + 2, RARE, mb.key);
        drop_at(g, mb.x, mb.y, ((40. + ilvl as f64 * 12.) * gold_k).round() as i64, false, Item::EMPTY);
        drop_at(g, mb.x, mb.y, 0, true, Item::EMPTY);
        drop_at(g, mb.x, mb.y, 0, true, Item::EMPTY);
        g.opened |= 1 << g.zone_key;
        g.emit(Ev { t: E_SIGIL, kind: mb.key, a: (def.key == "king") as u8, ..Ev::default() });
        return;
    }
    let rich = if mb.horde != 0 { 0.3 } else { 1. }; // a horde is many, and carries little
    if mb.champ != NONE { g.hero.push_offer(K_CHEST, ilvl + 1, MAGIC, mb.key); } // things to wear come only as a choice
    if g.rng.chance(0.4 * rich) {
        let r = g.rng.next();
        let gold = ((2. + ilvl as f64 * 1.4) * (0.6 + r) * tier as f64 * if mb.champ != NONE { 3. } else { 1. } * gold_k).round().max(1.) as i64;
        drop_at(g, mb.x, mb.y, gold, false, Item::EMPTY);
    }
    if g.rng.chance(0.06 * rich) { drop_at(g, mb.x, mb.y, 0, true, Item::EMPTY); }
}
pub fn gain_xp(g: &mut Game, n: f64) {
    g.hero.xp += n.round() as i64;
    while g.hero.xp as f32 >= xp_to_next(g.hero.level) {
        g.hero.xp -= xp_to_next(g.hero.level) as i64;
        g.hero.level += 1;
        let l = g.hero.level;
        g.hero.push_offer(K_LEVEL, l, 0, NONE);
        refresh(g);
        g.hero.life = g.hero.d.life;
        g.emit(Ev { t: E_LEVEL, n: l as i64, ..Ev::default() });
    }
}

// --- choices: a level puts three cards on the table, and so does a chest, a champion or a warden -----------------------
fn draw_cards(g: &mut Game) {
    let h = &g.hero;
    let o = h.offers[0];
    let skills = HEROES[h.cls as usize].skills;
    let mut cards: Vec<Card> = vec![];
    let card = |t: u8, id: usize, item: Item| Card { t, id: id as u8, _p: [0; 2], item };
    if o.kind == K_LEVEL {
        let due: Vec<usize> = (0..4).filter(|&i| h.ranks[i] == 0 && SKILLS[skills[i]].at <= h.level).collect();
        if !due.is_empty() { let i = pick(&mut g.rng, &due); cards.push(card(C_LEARN, i, Item::EMPTY)); } // a skill that is due is always on the table
        let h = &g.hero;
        let mut pool: Vec<Card> = (0..4).filter(|&i| h.ranks[i] > 0 && h.ranks[i] < MAX_RANK).map(|i| card(C_RANK, i, Item::EMPTY)).collect();
        pool.extend((0..PERKS.len()).filter(|&k| h.perks[k] < PERKS[k].max).map(|k| card(C_PERK, k, Item::EMPTY)));
        while cards.len() < 3 && !pool.is_empty() { let i = g.rng.int(pool.len()); cards.push(pool.remove(i)); }
    } else {
        let mut slots = vec![WEAPON, WEAPON, OFFHAND, HEAD, BODY, FEET, CHARM];
        let worn: Vec<usize> = slot_keys().filter(|&k| h.eq[k].is() && h.eq[k].plus < MAX_FORGE).collect();
        let n = if worn.is_empty() { 3 } else { 2 };
        let find = h.d.s[FINDPCT] + 40.;
        for _ in 0..n {
            let slot = pick(&mut g.rng, &slots);
            slots.retain(|&s| s != slot);
            let it = make_item(&mut g.rng, o.lvl, find, o.least, Some(slot));
            cards.push(card(C_ITEM, 0, it));
        }
        if !worn.is_empty() { let k = if worn.contains(&0) && g.rng.chance(0.5) { 0 } else { pick(&mut g.rng, &worn) }; cards.push(card(C_FORGE, k, Item::EMPTY)); }
    }
    let o = &mut g.hero.offers[0];
    o.n = cards.len() as u8;
    for (i, c) in cards.into_iter().enumerate() { o.cards[i] = c; }
    o.drawn = 1;
}
/// The choice waiting, its cards drawn.
pub fn offer(g: &mut Game) -> Option<Offer> {
    if g.hero.noffers == 0 { return None; }
    if g.hero.offers[0].drawn == 0 { draw_cards(g); }
    Some(g.hero.offers[0])
}
pub fn choose(g: &mut Game, i: usize) -> bool {
    let Some(o) = offer(g) else { return false };
    if i >= o.n as usize { return false; }
    let c = o.cards[i];
    let h = &mut g.hero;
    match c.t {
        C_LEARN | C_RANK => h.ranks[c.id as usize] += 1,
        C_PERK => h.perks[c.id as usize] += 1,
        C_ITEM => {
            h.push_inv(c.item);
            let n = h.ninv as usize;
            equip(g, n - 1); // what it replaces goes to the pack
            if g.hero.ninv as usize > INV { let n = g.hero.ninv as usize; let it = g.hero.remove_inv(n - 1); let (x, y) = (g.hero.x, g.hero.y); drop_at(g, x, y, 0, false, it); }
        }
        _ => { let k = c.id as usize; if h.eq[k].is() && h.eq[k].plus < MAX_FORGE { forge(&mut h.eq[k]); } }
    }
    let was = g.hero.d.life;
    let h = &mut g.hero;
    h.offers.copy_within(1..h.noffers as usize, 0);
    h.noffers -= 1;
    refresh(g);
    let h = &mut g.hero;
    h.life = h.d.life.min(h.life + (h.d.life - was).max(0.)); // more life comes filled
    g.emit(Ev { t: E_CHOSE, kind: c.t, ..Ev::default() });
    true
}

/// A foe (or the ground) hurts the hero. `src` is the foe, or a foe's level with nobody behind it any more.
fn hurt_hero(g: &mut Game, n: f32, el: u8, src: Option<(u32, Option<usize>)>) {
    if g.hero.dead != 0 || !(n > 0.) { return; }
    let d = g.hero.d;
    let lvl = src.map_or(g.zone.lvl, |s| s.0) as f32;
    let mut k = 1. - d.s[ARMOR] / (d.s[ARMOR] + 30. + 9. * lvl) * if el != NONE { 0.5 } else { 1. };
    if el != NONE { k *= 1. - d.s[RESALL] / 100.; }
    if g.hero.buffs[B_AEGIS] > 0. { k *= AEGIS_WARD; }
    if g.hero.buffs[B_DEF] > 0. { k *= 0.67; }
    k *= 1. - d.s[GUARD] / 100.;
    let src_m = src.and_then(|s| s.1);
    if let Some(m) = src_m { if g.mobs[m].st.weak > 0. { k *= 0.75; } }
    let n = round(n * k).max(1.);
    g.hero.life -= n;
    let (x, y) = (g.hero.x, g.hero.y);
    g.emit(Ev { t: E_HURT, n: n as i64, x, y, kind: el, ..Ev::default() });
    if let Some(m) = src_m {
        if g.mobs[m].hp > 0. {
            if d.s[THORNS] > 0. { raw_damage(g, m, d.s[THORNS], K_THORNS); }
            if g.mobs[m].hp > 0. && g.has(THORNMAIL) { add_mark(g, U::M(m), POISON, d.avg * 0.12); }
            if g.mobs[m].hp > 0. && g.hero.buffs[B_AEGIS] > 0. { add_mark(g, U::M(m), CHILL, AEGIS_CHILL); }
        }
    }
    if g.hero.life <= 0. { let h = &mut g.hero; h.life = 0.; h.dead = 1; h.order = O_NONE; h.has_path = 0; g.emit(Ev { t: E_DEAD, ..Ev::default() }); }
}

// --- what the player can ask for -------------------------------------------------------------------------------------
/// An order: move to (x, y), pick up drop `id`, or use thing `id`. Fighting is not an order: it happens.
pub fn order(g: &mut Game, kind: u8, x: f32, y: f32, id: u32) {
    let h = &mut g.hero;
    if h.dead != 0 || !(O_MOVE..=O_USE).contains(&kind) { return; }
    if h.order == kind && if kind == O_MOVE { hyp(h.ox - x, h.oy - y) < 0.4 && h.has_path != 0 } else { h.oid == id } { return; } // the same order again: carry on
    h.order = kind; h.ox = x; h.oy = y; h.oid = id; h.has_path = 0; h.repath = 0.;
}
fn roll(g: &mut Game) -> f32 { let d = g.hero.d; d.dmg[0] + g.rng.f() * (d.dmg[1] - d.dmg[0]) }
fn crit(g: &mut Game) -> bool { g.rng.next() * 100. < g.hero.d.s[CRIT] as f64 }
fn shoot(g: &mut Game, x: f32, y: f32, ang: f32, o: ShotSpec) {
    if g.nshots as usize >= MAX_SHOTS { return; }
    let id = g.next_id();
    let range = if o.range > 0. { o.range } else { 9. };
    g.shots[g.nshots as usize] = Shot {
        id, hero: o.hero as u8, el: o.el, crit: o.crit as u8, blade: o.blade as u8, basic: o.basic as u8, nhit: 0, gone: 0, _p: 0, src: o.src, lvl: o.lvl,
        x, y, vx: ang.cos() * o.speed, vy: ang.sin() * o.speed, life: range / o.speed, dmg: o.dmg, splash: o.splash, pierce: o.pierce, mark: o.mark, hit: [0; 6],
    };
    g.nshots += 1;
}
/// The hero's slot for skill `id`, if it is one of hers.
fn slot_of(g: &Game, id: usize) -> Option<usize> { HEROES[g.hero.cls as usize].skills.iter().position(|&s| s == id) }
pub fn can_cast(g: &Game, id: usize) -> bool { slot_of(g, id).is_some_and(|i| rank_of(g, id) > 0 && g.hero.dead == 0 && g.zone.safe == 0 && !(g.hero.cds[i] > 0.)) }
pub fn cast(g: &mut Game, id: usize, tx: f32, ty: f32) -> bool {
    if !can_cast(g, id) { return false; }
    let s = &SKILLS[id];
    let i = slot_of(g, id).unwrap();
    let rank = rank_of(g, id);
    let k = 1. + 0.15 * (rank as f32 - 1.);
    let (hx, hy) = (g.hero.x, g.hero.y);
    let mut ang = (ty - hy).atan2(tx - hx);
    if !ang.is_finite() { ang = g.hero.face; }
    let d = g.hero.d;
    g.hero.cds[i] = s.cd * if g.has(HOURGLASS) { 0.75 } else { 1. } * (1. - d.s[CDPCT] / 100.);
    let mark_of = |m: Mark| if m.0 == NONE { NO_MARK } else { Mark(m.0, if m.0 == BURN { m.1 * d.avg * 0.13 * k } else if m.0 == POISON { m.1 * d.avg * 0.1 * k } else { m.1 }) };
    let mark = mark_of(s.mark);
    let area = 1. + d.s[AREA] / 100.;
    let rr = s.r * area;
    let reach = hyp(tx - hx, ty - hy).min(if s.range > 0. { s.range } else { 99. });
    let (px, py) = (hx + ang.cos() * reach, hy + ang.sin() * reach);
    g.emit(Ev { t: E_CAST, id: id as u32, kind: s.el, a: s.kind, x: px, y: py, r: rr, x1: ang, ..Ev::default() });
    match s.kind {
        BOLT => {
            let n = s.n + d.s[BOLTS] as u32;
            let spread = if s.spread > 0. { s.spread } else { 0.18 };
            for j in 0..n {
                let dmg = roll(g) * s.dmg * k;
                let c = crit(g);
                let a = ang + (j as f32 - (n as f32 - 1.) / 2.) * spread;
                shoot(g, hx, hy, a, ShotSpec { pierce: s.pierce, splash: s.splash * area, crit: c, blade: id == KNIVES, ..ShotSpec::new(true, s.speed, dmg, s.el, mark) });
            }
        }
        BURST => {
            for m in g.within(px, py, rr) { let a = roll(g) * s.dmg * k; hit_mob(g, m, a, Blow { mark, ..Blow::el(s.el) }); }
            if let Some(z) = s.zone {
                if (g.npools as usize) < MAX_POOLS {
                    g.pools[g.npools as usize] = Ground { x: px, y: py, r: rr, t: z.dur, tick: z.tick, next: z.tick, dmg: z.dmg * k, slow: z.slow, el: s.el, _p: [0; 3], mark };
                    g.npools += 1;
                }
            }
        }
        NOVA => {
            for _ in 0..s.hits {
                for m in g.within(hx, hy, rr) {
                    let a = roll(g) * s.dmg * k;
                    let c = crit(g);
                    hit_mob(g, m, a, Blow { mark, crit: c, blade: id == WHIRL, ..Blow::el(s.el) });
                    if s.freeze > 0. && g.mobs[m].hp > 0. { freeze(g, U::M(m), s.freeze); }
                }
            }
        }
        CONE => {
            for m in g.within(hx, hy, rr) {
                let mut da = (g.mobs[m].y - hy).atan2(g.mobs[m].x - hx) - ang;
                da = da.sin().atan2(da.cos());
                if da.abs() < s.arc || g.dist_h(m) < 1. { let a = roll(g) * s.dmg * k; let c = crit(g); hit_mob(g, m, a, Blow { mark, crit: c, ..Blow::el(s.el) }); }
            }
        }
        CHAIN => {
            let mut near: Vec<usize> = g.ids().into_iter().filter(|&m| hyp(g.mobs[m].x - tx, g.mobs[m].y - ty) < 2.5 && g.dist_h(m) < s.range + 2.).collect();
            g.by_dist(&mut near, tx, ty);
            let mut at = near.first().copied().or_else(|| { let mut w = g.within(hx, hy, s.range); g.by_dist(&mut w, hx, hy); w.first().copied() });
            let (mut fx, mut fy) = (hx, hy);
            let mut dmg = roll(g) * s.dmg * k;
            let mut done = vec![];
            let mut hop = 0;
            while hop < s.hops && let Some(a) = at {
                let (ax, ay) = (g.mobs[a].x, g.mobs[a].y);
                g.emit(Ev { t: E_ARC, x: fx, y: fy, x1: ax, y1: ay, ..Ev::default() });
                done.push(a);
                hit_mob(g, a, dmg, Blow::el(STORM));
                dmg *= s.fall;
                fx = ax; fy = ay;
                let mut next: Vec<usize> = g.ids().into_iter().filter(|m| !done.contains(m) && hyp(g.mobs[*m].x - fx, g.mobs[*m].y - fy) < 4.5).collect();
                g.by_dist(&mut next, fx, fy);
                at = next.first().copied();
                hop += 1;
            }
        }
        DASH => {
            let (mut x, mut y) = (hx, hy);
            let mut hit = vec![];
            let mut j = 0.;
            while j < reach * 4. {
                let (nx, ny) = (x + ang.cos() * 0.25, y + ang.sin() * 0.25);
                if !g.zone.fits(nx, ny, g.hero.r) { break; }
                x = nx; y = ny;
                for m in g.within(x, y, 0.9) {
                    if !hit.contains(&m) { hit.push(m); let a = roll(g) * s.dmg * k; let c = crit(g); hit_mob(g, m, a, Blow { crit: c, blade: true, ..Blow::el(s.el) }); }
                }
                j += 1.;
            }
            let h = &mut g.hero;
            h.x = x; h.y = y; h.has_path = 0; h.buffs[B_HASTE] = h.buffs[B_HASTE].max(s.haste);
        }
        BUFF => {
            let h = &mut g.hero;
            if id == THUNDERHEAD { h.buffs[B_STORM] = s.dur; h.storm_n = STORM_DMG * k; h.storm_at = 0.2; }
            else if id == AEGIS { h.buffs[B_AEGIS] = s.dur + rank as f32 * 0.4; }
            else if id == VENOM { h.buffs[B_VENOM] = s.dur; h.venom_n = s.poison * d.avg * 0.1 * k; }
        }
        _ => {
            if g.nsentries as usize >= MAX_SENTRIES { g.sentries.copy_within(1.., 0); g.nsentries -= 1; }
            let sid = g.next_id();
            g.sentries[g.nsentries as usize] = Sentry { id: sid, x: px, y: py, t: s.dur, rate: s.rate, next: 0.3, range: s.range, dmg: s.dmg * k, el: s.el, _p: [0; 3], mark };
            g.nsentries += 1;
        }
    }
    true
}
pub fn drink(g: &mut Game) -> bool {
    let h = &mut g.hero;
    if h.dead != 0 || h.potions == 0 || h.pcd > 0. || h.life >= h.d.life { return false; }
    h.potions -= 1; h.pcd = 1.5;
    h.life = h.d.life.min(h.life + h.d.life * 0.45);
    g.emit(Ev { t: E_DRINK, ..Ev::default() });
    true
}
/// The pack. Wearing an item takes the first free place of its kind, or changes places with the worst worn there.
pub fn equip(g: &mut Game, i: usize) -> bool {
    let h = &mut g.hero;
    if i >= h.ninv as usize { return false; }
    let it = h.inv[i];
    let keys = keys_for(it.slot);
    let key = keys.iter().copied().find(|&k| !h.eq[k].is()).unwrap_or_else(|| keys.iter().copied().reduce(|a, b| if item_score(&h.eq[b]) < item_score(&h.eq[a]) { b } else { a }).unwrap());
    let old = h.eq[key];
    h.eq[key] = it;
    if old.is() { h.inv[i] = old; } else { h.remove_inv(i); }
    refresh(g);
    true
}
pub fn unequip(g: &mut Game, key: usize) -> bool {
    let h = &mut g.hero;
    if !h.eq[key].is() || h.ninv as usize >= INV { return false; }
    let it = h.eq[key];
    h.push_inv(it);
    h.eq[key] = Item::EMPTY;
    refresh(g);
    true
}
pub fn drop_item(g: &mut Game, i: usize) -> bool {
    if i >= g.hero.ninv as usize { return false; }
    let it = g.hero.remove_inv(i);
    let (x, y) = (g.hero.x, g.hero.y);
    drop_at(g, x, y, 0, false, it);
    true
}
pub fn sell(g: &mut Game, i: usize) -> i64 {
    if i >= g.hero.ninv as usize || g.zone.safe == 0 { return 0; }
    let it = g.hero.remove_inv(i);
    let n = sell_price(&it);
    g.hero.gold += n;
    n
}
pub fn buy_potion(g: &mut Game) -> bool {
    let p = potion_price(g);
    let h = &mut g.hero;
    if g.zone.safe == 0 || h.gold < p || h.potions >= POTION_MAX { return false; }
    h.gold -= p; h.potions += 1;
    true
}
pub fn gamble(g: &mut Game) -> Option<Item> {
    let p = gamble_price(g);
    if g.zone.safe == 0 || g.hero.gold < p || g.hero.ninv as usize >= INV { return None; }
    g.hero.gold -= p;
    let it = make_item(&mut g.rng, g.hero.level + 1, 60. + g.hero.d.s[FINDPCT], MAGIC, None);
    g.hero.push_inv(it);
    Some(it)
}
fn pick_up(g: &mut Game, di: usize) -> bool {
    let d = g.drops[di];
    let h = &mut g.hero;
    if d.gold > 0 { h.gold += d.gold; g.stat_gold += d.gold; if h.d.has(IDOL) { h.life = h.d.life.min(h.life + 2. + h.level as f32); } }
    else if d.potion != 0 { if h.potions >= POTION_MAX { return false; } h.potions += 1; }
    else { if h.ninv as usize >= INV { g.emit(Ev { t: E_FULL, ..Ev::default() }); return false; } h.push_inv(d.item); }
    g.drops.copy_within(di + 1..g.ndrops as usize, di);
    g.ndrops -= 1;
    g.emit(Ev { t: E_PICK, n: d.gold, a: d.potion, b: d.item.is() as u8, kind: d.item.rarity, x: d.x, y: d.y, ..Ev::default() });
    true
}
fn use_obj(g: &mut Game, oi: usize) {
    let o = g.zone.objects[oi];
    match o.kind {
        O_GATE => g.emit(Ev { t: E_GATE, ..Ev::default() }),
        O_MERCHANT => g.emit(Ev { t: E_SHOP, ..Ev::default() }),
        O_KEEP => { g.hero.life = g.hero.d.life; g.emit(Ev { t: E_REST, ..Ev::default() }); }
        O_EXIT => {
            if is_sealed(g) { let b = g.zone.boss_key; g.emit(Ev { t: E_SEALED, kind: b, ..Ev::default() }); return; }
            if g.zone_key == HOLLOW {
                g.depth += 1; g.opened = 0; g.found = 1 << KEEP; g.kept.key = NONE; g.has_back = 0;
                let d = g.depth;
                g.emit(Ev { t: E_DEEPER, n: d as i64, ..Ev::default() });
                enter_zone(g, KEEP, None);
            } else { enter_zone(g, o.to, None); }
        }
        _ if o.used != 0 => g.emit(Ev { t: E_SPENT, ..Ev::default() }),
        O_CHEST => {
            g.zone.objects[oi].used = 1;
            let lvl = g.zone.lvl;
            g.hero.push_offer(K_CHEST, lvl + 1, MAGIC, NONE);
            let r = g.rng.next();
            let gold = ((8. + lvl as f64 * 4.) * (0.7 + r) * (1. + g.hero.d.s[GOLDPCT] as f64 / 100.)).round() as i64;
            let (x, y) = (g.hero.x, g.hero.y);
            drop_at(g, x, y, gold, false, Item::EMPTY);
            g.emit(Ev { t: E_OPEN, id: oi as u32, ..Ev::default() });
        }
        O_STONE => { g.zone.objects[oi].used = 1; g.hero.buffs[B_ATK + o.stat as usize] = 60.; g.emit(Ev { t: E_SHRINE, kind: o.stat, id: oi as u32, ..Ev::default() }); }
        O_SPRING => { g.zone.objects[oi].used = 1; g.hero.life = g.hero.d.life; g.hero.st = Marks::default(); g.emit(Ev { t: E_WELL, id: oi as u32, ..Ev::default() }); }
        _ => {}
    }
}

// --- time ----------------------------------------------------------------------------------------------------------------
/// Move, sliding along what is in the way. How wide a body is to the walls: never wider than a tile can vouch for.
fn slide(z: &Zone, x: &mut f32, y: &mut f32, r: f32, dx: f32, dy: f32) {
    let r = r.min(0.45);
    if z.fits(*x + dx, *y, r) { *x += dx; }
    if z.fits(*x, *y + dy, r) { *y += dy; }
}
fn slide_mob(g: &mut Game, m: usize, dx: f32, dy: f32) { let mb = &mut g.mobs[m]; let (mut x, mut y) = (mb.x, mb.y); slide(&g.zone, &mut x, &mut y, mb.r, dx, dy); let mb = &mut g.mobs[m]; mb.x = x; mb.y = y; }
fn slide_hero(g: &mut Game, dx: f32, dy: f32) { let (mut x, mut y) = (g.hero.x, g.hero.y); slide(&g.zone, &mut x, &mut y, g.hero.r, dx, dy); g.hero.x = x; g.hero.y = y; }
/// Step toward (x, y): true when there.
fn walk_to(z: &Zone, ux: &mut f32, uy: &mut f32, r: f32, face: &mut f32, x: f32, y: f32, speed: f32, dt: f32) -> bool {
    let (dx, dy) = (x - *ux, y - *uy);
    let d = hyp(dx, dy);
    let s = d.min(speed * dt);
    if d < 1e-4 { return true; }
    *face = dy.atan2(dx);
    slide(z, ux, uy, r, dx / d * s, dy / d * s);
    d - s < 0.08
}
/// Burn, poison and the clocks on every mark. Returns what the burn and the poison deal, if it is their half second.
fn tick_marks(st: &mut Marks, dt: f32, half: bool) -> [f32; 2] {
    for v in [&mut st.wet, &mut st.chill, &mut st.frozen, &mut st.weak, &mut st.immune, &mut st.slow] { if *v > 0. { *v = (*v - dt).max(0.); } }
    if st.oil > 0. { st.oil_t -= dt; if st.oil_t <= 0. { st.oil = 0.; } }
    let mut out = [0.; 2];
    if st.burn > 0. { if half { out[0] = st.burn / 2.; } st.burn_t -= dt; if st.burn_t <= 0. { st.burn = 0.; } }
    if st.poison > 0. { if half { out[1] = st.poison / 2.; } st.poison_t -= dt; if st.poison_t <= 0. { st.poison = 0.; } }
    out
}
fn tile_mid(z: &Zone, i: u16) -> (f32, f32) { ((i as i32 % z.w()) as f32 + 0.5, (i as i32 / z.w()) as f32 + 0.5) }
fn straight(z: &Zone, ax: f32, ay: f32, r: f32, bx: f32, by: f32) -> bool {
    let n = (hyp(bx - ax, by - ay) * 4.).ceil() as i32;
    (1..=n).all(|i| z.fits(ax + (bx - ax) * i as f32 / n as f32, ay + (by - ay) * i as f32 / n as f32, r))
}

fn step_hero(g: &mut Game, dt: f32) {
    if g.hero.dead != 0 { return; }
    let d = g.hero.d;
    let h = &mut g.hero;
    h.life = d.life.min(h.life + d.s[LIFEREGEN] * dt);
    for c in h.cds.iter_mut().chain(core::iter::once(&mut h.pcd)) { if *c > 0. { *c -= dt; } }
    for b in h.buffs.iter_mut() { if *b > 0. { *b -= dt; if *b <= 0. { *b = 0.; } } }
    h.tick += dt;
    let half = h.tick >= 0.5;
    if half { h.tick -= 0.5; }
    let hurt = tick_marks(&mut h.st, dt, half);
    for n in hurt { if n > 0. { hurt_hero(g, n, NONE, None); } }
    if g.hero.dead != 0 { return; }
    if g.hero.buffs[B_STORM] > 0. { // the cloud overhead
        g.hero.storm_at -= dt;
        if g.hero.storm_at <= 0. {
            g.hero.storm_at = STORM_EVERY;
            let near = g.within(g.hero.x, g.hero.y, STORM_RANGE);
            if !near.is_empty() {
                let m = pick(&mut g.rng, &near);
                let (hx, hy) = (g.hero.x, g.hero.y);
                g.emit(Ev { t: E_ARC, x: hx, y: hy - 0.4, x1: g.mobs[m].x, y1: g.mobs[m].y, a: 2, ..Ev::default() });
                let a = roll(g) * g.hero.storm_n;
                hit_mob(g, m, a, Blow::el(STORM));
            }
        }
    }
    if g.has(WISP) && g.zone.safe == 0 {
        g.hero.wisp_at -= dt;
        if g.hero.wisp_at <= 0. {
            g.hero.wisp_at = 1.;
            let (hx, hy) = (g.hero.x, g.hero.y);
            let mut near = g.within(hx, hy, 6.);
            g.by_dist(&mut near, hx, hy);
            if let Some(&m) = near.first() {
                g.emit(Ev { t: E_ARC, x: hx, y: hy, x1: g.mobs[m].x, y1: g.mobs[m].y, a: 1, ..Ev::default() });
                let a = roll(g) * 0.6;
                hit_mob(g, m, a, Blow::el(FIRE));
            }
        }
    }
    // the magnet: gold and draughts come from a little way off, an item when you walk over it
    let ids: Vec<u32> = g.drops().iter().map(|d| d.id).collect();
    for id in ids {
        let Some(i) = g.drops().iter().position(|d| d.id == id) else { continue };
        let dr = g.drops[i];
        let reach = if dr.item.is() { 0.9 } else { 2.6 * (1. + g.hero.d.s[MAGNET] / 100.) };
        if hyp(dr.x - g.hero.x, dr.y - g.hero.y) < reach && !(dr.item.is() && g.hero.ninv as usize >= INV) { pick_up(g, i); }
    }
    if g.zone.safe == 0 { strike(g, dt); autocast(g); }
    let h = &g.hero;
    let speed = h.d.mv * if h.buffs[B_HASTE] > 0. { 1.3 } else { 1. } * if h.st.chill > 0. || h.st.slow > 0. { 0.7 } else { 1. };
    if h.has_dir != 0 {
        let n = { let n = hyp(h.dir[0], h.dir[1]); if n > 0. { n } else { 1. } };
        let (dx, dy) = (h.dir[0], h.dir[1]);
        g.hero.face = dy.atan2(dx);
        slide_hero(g, dx / n * speed * dt, dy / n * speed * dt);
        let h = &mut g.hero;
        h.order = O_NONE; h.has_path = 0; h.moving = 1;
        return;
    }
    g.hero.moving = 0;
    let o = g.hero.order;
    if o == O_NONE { return; }
    let (gx, gy, reach);
    if o == O_MOVE { gx = g.hero.ox; gy = g.hero.oy; reach = 0.12; }
    else if o == O_PICK {
        let Some(i) = g.drops().iter().position(|d| d.id == g.hero.oid) else { g.hero.order = O_NONE; return };
        gx = g.drops[i].x; gy = g.drops[i].y; reach = 1.0;
    } else {
        let oi = g.hero.oid as usize;
        if oi >= g.zone.nobj as usize { g.hero.order = O_NONE; return; }
        let ob = g.zone.objects[oi];
        gx = ob.x as f32 + 0.5; gy = ob.y as f32 + if ob.big() { 0. } else { 0.5 }; reach = if ob.big() { 2.4 } else { 1.6 };
    }
    let act = |g: &mut Game| {
        match o {
            O_MOVE => g.hero.order = O_NONE,
            O_PICK => { if let Some(i) = g.drops().iter().position(|d| d.id == g.hero.oid) { pick_up(g, i); } g.hero.order = O_NONE; }
            _ => { g.hero.order = O_NONE; g.hero.has_path = 0; let oi = g.hero.oid as usize; use_obj(g, oi); }
        }
    };
    // no way there on foot (across water, say): give it up, and remember that it is out of reach
    let mark_far = |g: &mut Game| {
        let t = g.t as f32 + 6.;
        if o == O_USE { let oi = g.hero.oid as usize; g.zone.objects[oi].far = t; }
        else if o == O_PICK { if let Some(i) = g.drops().iter().position(|d| d.id == g.hero.oid) { g.drops[i].far = t; } }
    };
    if hyp(gx - g.hero.x, gy - g.hero.y) <= reach { g.hero.has_path = 0; act(g); return; }
    let need = g.hero.has_path == 0 || { g.hero.repath -= dt; g.hero.repath <= 0. };
    if need {
        let path = find_path(&g.zone, g.hero.x, g.hero.y, gx, gy);
        let h = &mut g.hero;
        h.repath = 2.;
        match &path {
            Some(p) => { let n = p.len().min(MAX_PATH); h.path[..n].copy_from_slice(&p[..n]); h.plen = n as u16; h.phead = 0; h.has_path = 1; }
            None => h.has_path = 0,
        }
        let (ex, ey) = match path.as_ref().and_then(|p| p.last().copied()) { Some(i) => tile_mid(&g.zone, i), None => (g.hero.x, g.hero.y) };
        if o != O_MOVE && hyp(ex - gx, ey - gy) > reach + 0.3 { mark_far(g); let h = &mut g.hero; h.order = O_NONE; h.has_path = 0; g.emit(Ev { t: E_NOWAY, ..Ev::default() }); return; }
        if path.is_none() { g.hero.order = O_NONE; return; }
    }
    if g.hero.path().is_empty() { // as near as the tiles allow, and still short: close the last step directly, for a moment
        g.hero.has_path = 0; g.hero.repath = 0.;
        g.hero.stall += dt;
        if o == O_MOVE || g.hero.stall > 0.8 { if o != O_MOVE { mark_far(g); } g.hero.order = O_NONE; g.hero.stall = 0.; return; }
        let h = &mut g.hero;
        let (mut x, mut y, mut f) = (h.x, h.y, h.face);
        walk_to(&g.zone, &mut x, &mut y, h.r, &mut f, gx, gy, speed, dt);
        let h = &mut g.hero;
        h.x = x; h.y = y; h.face = f;
        return;
    }
    g.hero.stall = 0.;
    g.hero.moving = 1;
    // skip to the farthest bend that can be walked to in a straight line
    while g.hero.path().len() > 1 {
        let (bx, by) = tile_mid(&g.zone, g.hero.path()[1]);
        if straight(&g.zone, g.hero.x, g.hero.y, g.hero.r, bx, by) { g.hero.phead += 1; } else { break; }
    }
    let (px, py) = tile_mid(&g.zone, g.hero.path()[0]);
    let h = &mut g.hero;
    let (mut x, mut y, mut f) = (h.x, h.y, h.face);
    let there = walk_to(&g.zone, &mut x, &mut y, h.r, &mut f, px, py, speed, dt);
    let h = &mut g.hero;
    h.x = x; h.y = y; h.face = f;
    if there { h.phead += 1; if h.path().is_empty() && o == O_MOVE { h.has_path = 0; h.order = O_NONE; } }
}

// --- what the hero does by itself -------------------------------------------------------------------------------
fn nearest(g: &Game, r: f32, fx: f32, fy: f32) -> Option<usize> {
    let (mut best, mut bd) = (None, r);
    for i in g.ids() { let d = hyp(g.mobs[i].x - fx, g.mobs[i].y - fy) - g.mobs[i].r; if d < bd { bd = d; best = Some(i); } }
    best
}
/// The foe with the most others around it.
fn densest(g: &Game, r: f32, reach: f32) -> Option<usize> {
    let (mut best, mut bn) = (None, 0);
    let ids = g.ids();
    for &m in &ids {
        if g.dist_h(m) > reach { continue; }
        let n = ids.iter().filter(|&&f| g.dist_m(f, m) < r).count();
        if n > bn { bn = n; best = Some(m); }
    }
    best
}
/// The plain attack: at the nearest foe in reach, whenever it is ready. A blade sweeps everything around it; a bolt
/// flies at the one.
fn strike(g: &mut Game, dt: f32) {
    let b = HEROES[g.hero.cls as usize].basic;
    g.hero.atk -= dt;
    if g.hero.atk > 0. { return; }
    let (hx, hy) = (g.hero.x, g.hero.y);
    let m = nearest(g, b.range + 0.3, hx, hy);
    let Some(m) = m.filter(|&m| b.shot == 0. || g.zone.clear_shot(hx, hy, g.mobs[m].x, g.mobs[m].y)) else { g.hero.atk = 0.; return };
    let d = g.hero.d;
    g.hero.atk = 1. / d.aps;
    let ang = (g.mobs[m].y - hy).atan2(g.mobs[m].x - hx);
    let mark = if b.mark.0 == NONE { NO_MARK } else { Mark(b.mark.0, if b.mark.0 == BURN { b.mark.1 * d.avg * 0.13 } else { b.mark.1 }) };
    if g.hero.moving == 0 { g.hero.face = ang; }
    g.emit(Ev { t: E_SWING, r: if b.shot > 0. { 0. } else { b.range + 0.3 }, kind: if d.wel != NONE { d.wel } else { b.el }, ..Ev::default() });
    if b.shot > 0. {
        let dmg = roll(g) * b.dmg;
        let c = crit(g);
        shoot(g, hx, hy, ang, ShotSpec { crit: c, basic: true, ..ShotSpec::new(true, b.shot, dmg, b.el, mark) });
        return;
    }
    for f in g.within(hx, hy, b.range + 0.3) {
        let a = roll(g) * b.dmg;
        let c = crit(g);
        hit_mob(g, f, a, Blow { mark, crit: c, basic: true, ..Blow::el(b.el) });
        weapon_touch(g, f);
    }
}
/// What the worn weapon's element adds to a plain blow that landed on `m`.
fn weapon_touch(g: &mut Game, m: usize) {
    let d = g.hero.d;
    let el = d.wel;
    if el == NONE || g.mobs[m].hp <= 0. { return; }
    let key = WEAPON_EL[el as usize].2;
    if key != NONE { add_mark(g, U::M(m), key, if key == BURN { d.avg * 0.1 } else if key == POISON { d.avg * 0.08 } else { 1.2 }); }
    else if el == STORM && g.rng.next() < 0.3 {
        let f = g.ids().into_iter().find(|&x| x != m && g.mobs[x].hp > 0. && g.dist_m(x, m) < 3.5);
        if let Some(f) = f {
            g.emit(Ev { t: E_ARC, x: g.mobs[m].x, y: g.mobs[m].y, x1: g.mobs[f].x, y1: g.mobs[f].y, ..Ev::default() });
            let a = roll(g) * 0.5;
            hit_mob(g, f, a, Blow { arc: false, ..Blow::el(STORM) });
        }
    }
}
/// Every learned skill casts itself when it is ready and has something worth casting at.
pub fn autocast(g: &mut Game) {
    for id in HEROES[g.hero.cls as usize].skills {
        if !can_cast(g, id) { continue; }
        let s = &SKILLS[id];
        let (hx, hy) = (g.hero.x, g.hero.y);
        let me = Some((hx, hy));
        let at = |m: Option<usize>| m.map(|m| (g.mobs[m].x, g.mobs[m].y));
        let t = match s.kind {
            BURST => at(densest(g, s.r, s.range)),
            NOVA => nearest(g, s.r - 0.4, hx, hy).and(me),
            CONE => at(nearest(g, s.r - 0.3, hx, hy)),
            BUFF => nearest(g, 5.5, hx, hy).and(me),
            SENTRY => nearest(g, s.range - 1., hx, hy).and(me),
            DASH => if g.hero.moving != 0 && nearest(g, 6., hx, hy).is_some() { Some((hx + g.hero.face.cos() * s.range, hy + g.hero.face.sin() * s.range)) } else { None }, // a burst of the way you run
            _ => at(nearest(g, if s.range > 0. { s.range } else { 8.5 }, hx, hy)), // bolt, chain
        };
        if let Some((x, y)) = t { cast(g, id, x, y); }
    }
}
/// The hordes: out in the wild more foes keep coming from beyond sight: sooner, more of them and a level higher
/// every 8 waves, the longer you stay. They are worth less than the packs the land was made with.
fn step_horde(g: &mut Game, dt: f32) {
    if g.zone.safe != 0 || g.hero.dead != 0 { return; }
    g.wave -= dt;
    if g.wave > 0. { return; }
    g.waves += 1;
    g.wave = (3.5 - g.waves as f32 * 0.05).max(1.2);
    if g.mobs().filter(|m| m.horde != 0).count() >= HORDE_CAP { return; }
    let groups = LANDS[g.zone_key as usize].groups;
    let keys = groups[g.rng.int(groups.len())];
    let n = 4 + (g.waves / 4).min(10) as usize;
    for _ in 0..12 {
        let a = g.rng.f() * 6.283;
        let r = 11. + g.rng.f() * 4.;
        let (x, y) = (g.hero.x + a.cos() * r, g.hero.y + a.sin() * r);
        let (tx, ty) = (x.floor() as i32, y.floor() as i32);
        if !g.zone.inside(tx, ty) { continue; }
        let f = g.flow[g.zone.idx(tx, ty)];
        if !(f >= 9. && f < 20.) { continue; }
        for i in 0..n {
            let px = x + (g.rng.f() - 0.5) * 2.;
            let py = y + (g.rng.f() - 0.5) * 2.;
            spawn_mob(g, foe(keys[i % keys.len()]), px, py, Extra { horde: true, awake: true, up: g.waves / 8, ..Extra::default() });
        }
        return;
    }
}
fn mob_shot(g: &mut Game, m: usize, ang: f32, k: f32) {
    let mb = g.mobs[m];
    let def = mb.def();
    let el = if def.shot != NONE { def.shot } else { def.el };
    shoot(g, mb.x, mb.y, ang, ShotSpec { lvl: mb.lvl, src: mb.id, range: 10., ..ShotSpec::new(false, if mb.boss != 0 { 8. } else { 7. }, mb.dmg * k, el, def.mark) });
}
fn mob_mark(g: &mut Game, m: usize) {
    let mb = g.mobs[m];
    let mk = if mb.champ == BURNING { Mark(BURN, 2.) } else if mb.champ == FROSTBOUND { Mark(CHILL, 2.) } else { mb.def().mark };
    if mk.0 == NONE || g.hero.dead != 0 { return; }
    add_mark(g, U::H, mk.0, if mk.0 == BURN || mk.0 == POISON { mk.1 * mb.dmg * 0.07 } else { mk.1 });
}
fn step_mob(g: &mut Game, m: usize, dt: f32, half: bool) {
    let def = g.mobs[m].def();
    let hurt = tick_marks(&mut g.mobs[m].st, dt, half);
    if hurt[0] > 0. { raw_damage(g, m, hurt[0] * if def.resist == FIRE { 0.5 } else { 1. }, K_BURN); }
    if hurt[1] > 0. { raw_damage(g, m, hurt[1] * if def.resist == EARTH { 0.5 } else { 1. }, K_POISON); }
    if g.mobs[m].hp <= 0. { return; }
    if def.regen > 0. && half && g.mobs[m].hp < g.mobs[m].max_hp { let mb = &mut g.mobs[m]; mb.hp = mb.max_hp.min(mb.hp + mb.max_hp * def.regen / 2.); }
    let d = g.dist_h(m);
    let (hx, hy, hdead) = (g.hero.x, g.hero.y, g.hero.dead != 0);
    let boss = g.mobs[m].boss != 0;
    if g.mobs[m].awake == 0 {
        if d < if boss { 9. } else { 8. } && !hdead {
            g.mobs[m].awake = 1;
            if boss { let (key, id) = (g.mobs[m].key, g.mobs[m].id); g.emit(Ev { t: E_BOSS, kind: key, id, ..Ev::default() }); }
            for f in g.ids() { if g.mobs[f].awake == 0 && g.dist_m(f, m) < 4. { g.mobs[f].awake = 1; } }
        }
        return;
    }
    if d > 24. || hdead { let mb = &mut g.mobs[m]; if mb.horde != 0 { mb.dead = 1; } mb.awake = 0; mb.wind = 0.; return; }
    if g.mobs[m].st.frozen > 0. { return; }
    let st = g.mobs[m].st;
    let slow = (if st.chill > 0. { if boss { 0.8 } else { 0.6 } } else { 1. }) * if st.slow > 0. { 0.65 } else { 1. };
    let speed = g.mobs[m].spd * slow;
    let ang = (hy - g.mobs[m].y).atan2(hx - g.mobs[m].x);
    g.mobs[m].face = ang;
    if g.mobs[m].wind > 0. { // the blow it has begun
        g.mobs[m].wind -= dt * slow;
        if g.mobs[m].wind > 0. { return; }
        let mb = g.mobs[m];
        match mb.act {
            HIT => if d <= mb.reach + 0.7 {
                let k = 0.85 + g.rng.f() * 0.3;
                hurt_hero(g, mb.dmg * k, def.el, Some((mb.lvl, Some(m))));
                mob_mark(g, m);
                if (mb.champ == LEECHING || def.leech > 0.) && g.mobs[m].hp > 0. { let mb = &mut g.mobs[m]; mb.hp = mb.max_hp.min(mb.hp + mb.max_hp * 0.06); }
            },
            SHOT => { let a = ang + (g.rng.f() - 0.5) * 0.12; mob_shot(g, m, a, 1.); }
            HEX => { add_mark(g, U::H, WEAK, 5.); g.emit(Ev { t: E_HEX, x: hx, y: hy, ..Ev::default() }); }
            MNOVA => {
                g.emit(Ev { t: E_NOVA, x: mb.x, y: mb.y, r: 3.8, kind: def.el, ..Ev::default() });
                if d < 3.8 { hurt_hero(g, mb.dmg * 1.9, def.el, Some((mb.lvl, Some(m)))); mob_mark(g, m); }
            }
            VOLLEY => for i in -3..=3 { mob_shot(g, m, ang + i as f32 * 0.2, 0.8); },
            SUMMON => {
                let brood = foe(def.brood);
                for _ in 0..3 {
                    if g.mobs().filter(|x| x.brood == mb.id).count() >= 6 { break; }
                    let x = mb.x + (g.rng.f() - 0.5) * 3.;
                    let y = mb.y + (g.rng.f() - 0.5) * 3.;
                    if let Some(b) = spawn_mob(g, brood, x, y, Extra { brood: mb.id, ..Extra::default() }) { g.mobs[b].awake = 1; }
                }
            }
            _ => {}
        }
        g.mobs[m].act = 0;
        return;
    }
    if g.mobs[m].cd > 0. { g.mobs[m].cd -= dt * slow; }
    let begin = |g: &mut Game, act: u8, wind: f32, cd: f32| {
        let mb = &mut g.mobs[m];
        mb.act = act; mb.wind = wind; mb.cd = cd;
        let (id, x, y) = (mb.id, mb.x, mb.y);
        g.emit(Ev { t: E_WIND, id, kind: act, x, y, r: if act == MNOVA { 3.8 } else { 0. }, x1: wind, ..Ev::default() });
    };
    if boss {
        g.mobs[m].move_at -= dt;
        if g.mobs[m].move_at <= 0. {
            g.mobs[m].move_at = 4.5;
            let mv = def.moves[g.mobs[m].casts as usize % def.moves.len()];
            g.mobs[m].casts += 1;
            begin(g, mv, if mv == MNOVA { 1.0 } else { 0.6 }, 1.2);
            return;
        }
    }
    let ranged = def.ai == RANGED || def.ai == CASTER;
    let reach = if ranged { 7. } else { 0.75 } + g.mobs[m].r + g.hero.r;
    g.mobs[m].reach = reach;
    let (mx, my) = (g.mobs[m].x, g.mobs[m].y);
    if ranged {
        let sees = d < 7.5 && g.zone.clear_shot(mx, my, hx, hy);
        if sees && g.mobs[m].cd <= 0. {
            let hex = def.hex && { let c = g.mobs[m].casts; g.mobs[m].casts += 1; c % 3 == 2 };
            if hex { begin(g, HEX, 0.7, 2.2); } else { begin(g, SHOT, 0.45, if def.ai == CASTER { 1.9 } else { 1.6 }); }
            return;
        }
        if sees && d < 3.2 { slide_mob(g, m, -ang.cos() * speed * 0.8 * dt, -ang.sin() * speed * 0.8 * dt); return; }
        if sees && d < 6. { return; }
    } else {
        if d <= reach { if g.mobs[m].cd <= 0. { begin(g, HIT, if boss { 0.5 } else { 0.36 }, if g.mobs[m].champ == SWIFT { 0.75 } else { 1.15 }); } return; }
        if def.ai == CHARGE {
            if g.mobs[m].dash > 0. { g.mobs[m].dash -= dt; let a = g.mobs[m].dash_a; slide_mob(g, m, a.cos() * speed * 2.4 * dt, a.sin() * speed * 2.4 * dt); return; }
            g.mobs[m].dash_cd -= dt;
            if g.mobs[m].dash_cd <= 0. && d > 2.5 && d < 7. && g.zone.clear_shot(mx, my, hx, hy) {
                let r = g.rng.f();
                let mb = &mut g.mobs[m];
                mb.dash = 0.7; mb.dash_a = ang; mb.dash_cd = 3. + r * 2.;
                let id = mb.id;
                g.emit(Ev { t: E_DASH, id, ..Ev::default() });
                return;
            }
        }
    }
    // follow the hero's trail: step to the neighbouring tile that is nearer on foot
    let z = &g.zone;
    let (tx, ty) = (mx.floor() as i32, my.floor() as i32);
    let here = if z.inside(tx, ty) { g.flow[z.idx(tx, ty)] } else { f32::INFINITY };
    let (mut bx, mut by) = (hx, hy);
    if here > 1.5 && here < f32::INFINITY {
        let mut best = here;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 { continue; }
                let (nx, ny) = (tx + dx, ty + dy);
                if z.blocked(nx, ny) || (dx != 0 && dy != 0 && (z.blocked(tx + dx, ty) || z.blocked(tx, ty + dy))) { continue; }
                let f = g.flow[z.idx(nx, ny)];
                if f < best { best = f; bx = nx as f32 + 0.5; by = ny as f32 + 0.5; }
            }
        }
    }
    let mb = &mut g.mobs[m];
    let (mut x, mut y, mut f) = (mb.x, mb.y, mb.face);
    walk_to(&g.zone, &mut x, &mut y, mb.r, &mut f, bx, by, speed, dt);
    let mb = &mut g.mobs[m];
    mb.x = x; mb.y = y; mb.face = ang;
}

fn step_shots(g: &mut Game, dt: f32) {
    let n = g.nshots as usize;
    for si in 0..n {
        if g.shots[si].gone != 0 { continue; }
        let s = &mut g.shots[si];
        s.x += s.vx * dt; s.y += s.vy * dt; s.life -= dt;
        let (tx, ty) = (s.x.floor() as i32, s.y.floor() as i32);
        let wall = !g.zone.inside(tx, ty) || g.zone.ty[g.zone.idx(tx, ty)] > WATERT;
        let mut gone = wall || s.life <= 0.;
        let s = g.shots[si];
        if !gone && s.hero != 0 {
            for m in g.ids() {
                let sh = g.shots[si];
                if sh.hit[..sh.nhit as usize].contains(&g.mobs[m].id) || hyp(g.mobs[m].x - sh.x, g.mobs[m].y - sh.y) > g.mobs[m].r + 0.3 { continue; }
                if (sh.nhit as usize) < 6 { g.shots[si].hit[sh.nhit as usize] = g.mobs[m].id; g.shots[si].nhit += 1; }
                if sh.splash > 0. { gone = true; break; }
                hit_mob(g, m, sh.dmg, Blow { el: sh.el, mark: sh.mark, crit: sh.crit != 0, basic: sh.basic != 0, blade: sh.blade != 0, arc: true });
                if sh.basic != 0 { weapon_touch(g, m); }
                let p = g.shots[si].pierce;
                g.shots[si].pierce -= 1;
                if p <= 0 { gone = true; break; }
            }
        } else if !gone && s.hero == 0 && g.hero.dead == 0 && hyp(g.hero.x - s.x, g.hero.y - s.y) < g.hero.r + 0.25 {
            let src = g.mob(s.src);
            hurt_hero(g, s.dmg, s.el, Some((src.map_or(s.lvl, |m| g.mobs[m].lvl), src)));
            if s.mark.0 != NONE && g.hero.dead == 0 { add_mark(g, U::H, s.mark.0, if s.mark.0 == BURN || s.mark.0 == POISON { s.mark.1 * s.dmg * 0.07 } else { s.mark.1 }); }
            gone = true;
        }
        if gone {
            let s = g.shots[si];
            if s.splash > 0. && s.hero != 0 {
                g.emit(Ev { t: E_SPLASH, x: s.x, y: s.y, r: s.splash, kind: s.el, ..Ev::default() });
                for m in g.within(s.x, s.y, s.splash) { hit_mob(g, m, s.dmg, Blow { el: s.el, mark: s.mark, crit: s.crit != 0, ..Blow::PLAIN }); }
            }
            g.shots[si].gone = 1;
        }
    }
}

pub fn step(g: &mut Game, dt: f32) {
    g.compact();
    g.t += dt as f64;
    step_hero(g, dt);
    let (hx, hy) = (g.hero.x, g.hero.y);
    let tile = hy.floor() as i32 * g.zone.w() + hx.floor() as i32;
    if tile != g.flow_at { let mut f = [0f32; MT]; flow_from(&g.zone, hx, hy, 22., &mut f); g.flow = f; g.flow_at = tile; }
    step_horde(g, dt);
    let half = (g.t * 2.).floor() != ((g.t - dt as f64) * 2.).floor();
    for m in g.ids() { if g.mobs[m].hp > 0. && g.mobs[m].dead == 0 { step_mob(g, m, dt, half); } }
    // nobody stands inside anybody: awake foes push apart, and away from the hero
    let up: Vec<usize> = g.ids().into_iter().filter(|&m| g.mobs[m].awake != 0).collect();
    for i in 0..up.len() {
        let a = up[i];
        for &b in &up[i + 1..] {
            let (dx, dy) = (g.mobs[b].x - g.mobs[a].x, g.mobs[b].y - g.mobs[a].y);
            let d = { let d = hyp(dx, dy); if d > 0. { d } else { 0.01 } };
            let o = g.mobs[a].r + g.mobs[b].r - d;
            if o > 0. { let (px, py) = (dx / d * o / 2., dy / d * o / 2.); slide_mob(g, a, -px, -py); slide_mob(g, b, px, py); }
        }
        let (dx, dy) = (g.mobs[a].x - g.hero.x, g.mobs[a].y - g.hero.y);
        let d = { let d = hyp(dx, dy); if d > 0. { d } else { 0.01 } };
        let o = g.mobs[a].r + g.hero.r - d;
        if o > 0. { slide_mob(g, a, dx / d * o, dy / d * o); }
    }
    step_shots(g, dt);
    let mut i = 0;
    while i < g.npools as usize { // what lies on the ground
        g.pools[i].t -= dt;
        g.pools[i].next -= dt;
        if g.pools[i].next <= 0. {
            g.pools[i].next += g.pools[i].tick;
            let p = g.pools[i];
            for m in g.within(p.x, p.y, p.r) {
                let a = roll(g) * p.dmg;
                hit_mob(g, m, a, Blow { mark: p.mark, ..Blow::el(p.el) });
                if p.slow > 0. && g.mobs[m].hp > 0. { g.mobs[m].st.slow = g.mobs[m].st.slow.max(p.slow); }
            }
        }
        if g.pools[i].t <= 0. { g.pools.copy_within(i + 1..g.npools as usize, i); g.npools -= 1; } else { i += 1; }
    }
    let mut i = 0;
    while i < g.nsentries as usize {
        g.sentries[i].t -= dt;
        g.sentries[i].next -= dt;
        if g.sentries[i].next <= 0. {
            let s = g.sentries[i];
            let mut near: Vec<usize> = g.within(s.x, s.y, s.range).into_iter().filter(|&m| g.zone.clear_shot(s.x, s.y, g.mobs[m].x, g.mobs[m].y)).collect();
            g.by_dist(&mut near, s.x, s.y);
            g.sentries[i].next = if near.is_empty() { 0.2 } else { s.rate };
            if let Some(&m) = near.first() {
                let a = (g.mobs[m].y - s.y).atan2(g.mobs[m].x - s.x);
                let dmg = roll(g) * s.dmg;
                shoot(g, s.x, s.y, a, ShotSpec::new(true, 12., dmg, s.el, s.mark));
            }
        }
        if g.sentries[i].t <= 0. { g.sentries.copy_within(i + 1..g.nsentries as usize, i); g.nsentries -= 1; } else { i += 1; }
    }
    g.compact();
}
