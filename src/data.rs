// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve (https://github.com/bboxy450/lanterndelve), src/data.js: its heroes, skills, perks,
// foes, lands and element reactions, cut to what this cartridge plays.

//! All game content is data: the rules in lib.rs interpret it. Change a number here while the game runs
//! (`lanternkit run .`) and the next frame plays by it.

// Elements. NONE marks a plain blow.
pub const FIRE: u8 = 0;
pub const WATER: u8 = 1;
pub const OIL: u8 = 2;
pub const FROST: u8 = 3;
pub const STORM: u8 = 4;
pub const EARTH: u8 = 5;
pub const AIR: u8 = 6;
pub const NONE: u8 = 255;
pub const EL_COLOR: [u32; 7] = [0xff8a3a, 0x4aa8ff, 0xd9a92c, 0x9fe8ff, 0xc9a0ff, 0x9be07a, 0xe4ecff];

// Marks a foe can carry: each is seconds left.
pub const BURN: usize = 0;
pub const WET: usize = 1;
pub const OILED: usize = 2;
pub const CHILL: usize = 3;
pub const FROZEN: usize = 4;
pub const POISON: usize = 5;
pub const WEAK: usize = 6;
pub const MARKS: usize = 7;
pub const MARK_COLOR: [u32; MARKS] = [0xff9a3a, 0x4aa8ff, 0xd9a92c, 0x9fe8ff, 0xffffff, 0x9be07a, 0x9ad0ff];
pub const NO_MARK: u8 = 255;

/// How a skill reaches its foes.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Things that fly at the nearest foe: `n` in a fan.
    Bolt { n: u32, speed: f32, spread: f32, pierce: u32, splash: f32 },
    /// Lands where the foes are thickest; `zone` seconds of more after it.
    Burst { r: f32, range: f32, zone: f32 },
    /// Everything around you, `hits` times; `freeze` seconds of ice.
    Nova { r: f32, hits: u32, freeze: f32 },
    /// A sheet in front of you.
    Cone { r: f32, arc: f32 },
    /// Leaps from foe to foe.
    Chain { hops: u32, fall: f32, range: f32 },
    /// Blink ahead through foes and run faster.
    Dash { range: f32, haste: f32 },
    /// A brazier that spits at what comes near.
    Sentry { dur: f32, rate: f32, range: f32 },
    /// Rime Aegis: take less for `dur` seconds.
    Ward { dur: f32 },
    /// Thunderhead: strike a foe near you every `every` seconds for `dur`.
    Cloud { dur: f32, every: f32, range: f32 },
    /// Venom Coat: every blow poisons for `dur` seconds.
    Venom { dur: f32 },
}

pub struct Skill {
    pub name: &'static str,
    pub el: u8,
    /// Level from which a level-up may deal it.
    pub at: u32,
    pub cd: f32,
    /// A multiple of the hero's power.
    pub dmg: f32,
    pub mark: (u8, f32),
    pub kind: Kind,
    pub text: &'static str,
}

const fn s(name: &'static str, el: u8, at: u32, cd: f32, dmg: f32, mark: (u8, f32), kind: Kind, text: &'static str) -> Skill {
    Skill { name, el, at, cd, dmg, mark, kind, text }
}
const NM: (u8, f32) = (NO_MARK, 0.);

pub const SKILLS: [[Skill; 4]; 4] = [
    [
        s("Oil Flask", OIL, 1, 1.2, 0.4, (OILED as u8, 3.), Kind::Burst { r: 2.1, range: 8., zone: 0. }, "Soaks a patch in Oil"),
        s("Flame Wave", FIRE, 2, 1.6, 1.3, (BURN as u8, 3.), Kind::Cone { r: 3.6, arc: 0.9 }, "Fire in front of you; lights Oil"),
        s("Flame Sentry", FIRE, 6, 6., 0.55, (BURN as u8, 1.), Kind::Sentry { dur: 12., rate: 0.7, range: 7. }, "A brazier that spits fire"),
        s("Wildfire", FIRE, 10, 7., 1.9, (BURN as u8, 5.), Kind::Nova { r: 4.4, hits: 1, freeze: 0. }, "Fire rolls out in a ring"),
    ],
    [
        s("Splash", WATER, 1, 0.7, 1.0, (WET as u8, 5.), Kind::Bolt { n: 1, speed: 11., spread: 0., pierce: 0, splash: 1.6 }, "Water that bursts; foes are Wet"),
        s("Chain Lightning", STORM, 2, 1.4, 1.5, NM, Kind::Chain { hops: 5, fall: 0.8, range: 8. }, "Leaps from foe to foe"),
        s("Downpour", WATER, 6, 6., 0.2, (WET as u8, 3.), Kind::Burst { r: 3.4, range: 9., zone: 5. }, "Rain: foes in it stay Wet"),
        s("Thunderhead", STORM, 10, 14., 1.3, NM, Kind::Cloud { dur: 10., every: 0.6, range: 6.5 }, "A cloud that strikes and strikes"),
    ],
    [
        s("Ice Shards", FROST, 1, 0.8, 0.9, (CHILL as u8, 3.), Kind::Bolt { n: 3, speed: 12., spread: 0.2, pierce: 0, splash: 0. }, "Three shards that Chill"),
        s("Rime Aegis", FROST, 2, 10., 0., NM, Kind::Ward { dur: 8. }, "Always 10% less; cast, 60% less"),
        s("Blizzard", FROST, 6, 7., 0.3, (CHILL as u8, 2.), Kind::Burst { r: 3.4, range: 9., zone: 5. }, "A storm of ice on the ground"),
        s("Glacial Slam", FROST, 10, 9., 1.7, NM, Kind::Nova { r: 3.4, hits: 1, freeze: 2.2 }, "Everything near is Frozen"),
    ],
    [
        s("Throwing Knives", AIR, 1, 0.5, 0.65, NM, Kind::Bolt { n: 3, speed: 15., spread: 0.16, pierce: 1, splash: 0. }, "Three knives that pass through"),
        s("Shadowstep", AIR, 2, 3., 1.3, NM, Kind::Dash { range: 6.5, haste: 3. }, "Blink through foes, run faster"),
        s("Venom Coat", EARTH, 6, 12., 0., NM, Kind::Venom { dur: 10. }, "Every blow Poisons"),
        s("Whirling Steel", AIR, 10, 5., 0.75, NM, Kind::Nova { r: 2.5, hits: 3, freeze: 0. }, "Three cuts at everything near"),
    ],
];

pub struct Hero {
    pub name: &'static str,
    pub blurb: &'static str,
    pub life: f32,
    pub grow: f32,
    /// The plain attack: a ring of `range` around you, or a bolt at the nearest foe if `shot`.
    pub range: f32,
    pub aps: f32,
    pub el: u8,
    pub mark: (u8, f32),
    pub shot: bool,
    pub dmg: f32,
    pub body: u32,
    pub trim: u32,
}

pub const HEROES: [Hero; 4] = [
    Hero { name: "Ember Warden", blurb: "Oil, then fire", life: 70., grow: 9., range: 2.0, aps: 1.25, el: FIRE, mark: (BURN as u8, 1.), shot: false, dmg: 1., body: 0x8a3a2a, trim: 0xffb060 },
    Hero { name: "Tidecaller", blurb: "Wet, then lightning", life: 52., grow: 6., range: 7.5, aps: 1.2, el: STORM, mark: NM, shot: true, dmg: 1., body: 0x2a5a8a, trim: 0x9ad8ff },
    Hero { name: "Rimeguard", blurb: "Chill, freeze, shatter", life: 84., grow: 11., range: 2.3, aps: 1.2, el: FROST, mark: (CHILL as u8, 1.5), shot: false, dmg: 1., body: 0x6a8aa0, trim: 0xd8f4ff },
    Hero { name: "Duskblade", blurb: "Quick blades, poison", life: 60., grow: 7., range: 1.8, aps: 1.9, el: AIR, mark: NM, shot: false, dmg: 0.72, body: 0x3a2a4a, trim: 0x9be07a },
];
/// Every hero's damage is multiplied by this: a hero here fights hordes.
pub const POWER: f32 = 7.8;
pub const MAX_RANK: u32 = 10;

pub struct Perk { pub name: &'static str, pub text: &'static str, pub max: u32 }
pub const PERKS: [Perk; 10] = [
    Perk { name: "Whetstone", text: "+12% damage", max: 5 },
    Perk { name: "Quick Hands", text: "+10% attack speed", max: 5 },
    Perk { name: "Clear Mind", text: "Skills 7% sooner", max: 5 },
    Perk { name: "Wide Lantern", text: "Areas 15% wider", max: 5 },
    Perk { name: "Spare Quiver", text: "One more bolt", max: 3 },
    Perk { name: "Stout Heart", text: "+25 life", max: 5 },
    Perk { name: "Mending", text: "+1 life a second", max: 5 },
    Perk { name: "Iron Skin", text: "You take 6% less", max: 5 },
    Perk { name: "Keen Eye", text: "+6% double blows", max: 5 },
    Perk { name: "Fleet Foot", text: "+8% movement", max: 5 },
];
pub const EDGE: usize = 0;
pub const HASTE: usize = 1;
pub const FOCUS: usize = 2;
pub const REACH: usize = 3;
pub const VOLLEY: usize = 4;
pub const HEART: usize = 5;
pub const MEND: usize = 6;
pub const GUARD: usize = 7;
pub const LUCK: usize = 8;
pub const STRIDE: usize = 9;

pub fn xp_to_next(level: u32) -> f32 { 24. * (level as f32).powf(1.6) }

#[derive(Clone, Copy, PartialEq)]
pub enum Ai { Melee, Charge, Ranged, Warden }

pub struct Foe {
    pub name: &'static str,
    pub tier: u32,
    pub hp: f32,
    pub dmg: f32,
    pub spd: f32,
    pub ai: Ai,
    pub weak: u8,
    pub resist: u8,
    pub armor: f32,
    /// What its shots are, or what its blows leave on you.
    pub el: u8,
    pub size: f32,
    pub color: u32,
    pub fly: bool,
}
const fn f(name: &'static str, tier: u32, hp: f32, dmg: f32, spd: f32, ai: Ai, weak: u8, resist: u8, armor: f32, el: u8, size: f32, color: u32, fly: bool) -> Foe {
    Foe { name, tier, hp, dmg, spd, ai, weak, resist, armor, el, size, color, fly }
}
pub const FOES: [Foe; 21] = [
    f("Gloom Slime", 1, 14., 3., 1.5, Ai::Melee, STORM, NONE, 0., NONE, 0.55, 0x5a8a3a, false),
    f("Bone Rattler", 1, 16., 4., 2.2, Ai::Melee, NONE, NONE, 0., NONE, 0.55, 0xd8d0b8, false),
    f("Dusk Bat", 1, 8., 3., 3.6, Ai::Charge, STORM, NONE, 0., NONE, 0.4, 0x5a4a6a, true),
    f("Mire Wolf", 1, 15., 4., 3.3, Ai::Charge, NONE, NONE, 0., NONE, 0.6, 0x6a6a72, false),
    f("Sporeling", 1, 12., 3., 1.6, Ai::Ranged, FIRE, NONE, 0., EARTH, 0.5, 0xb07a9a, false),
    f("Tar Slime", 2, 24., 5., 1.6, Ai::Melee, FIRE, NONE, 0., OIL, 0.65, 0x2e2a26, false),
    f("Bog Hag", 2, 20., 5., 1.9, Ai::Ranged, STORM, NONE, 0., WATER, 0.6, 0x5a7a5a, false),
    f("Rust Knight", 2, 34., 6., 1.9, Ai::Melee, STORM, NONE, 0.3, NONE, 0.7, 0x8a6a4a, false),
    f("Wraith", 2, 20., 5., 2.4, Ai::Melee, FIRE, FROST, 0., FROST, 0.55, 0x9ad0e0, true),
    f("Stone Golem", 2, 44., 8., 1.4, Ai::Melee, WATER, STORM, 0.4, NONE, 0.85, 0x7a7468, false),
    f("Cinder Imp", 2, 13., 4., 3.0, Ai::Ranged, FROST, FIRE, 0., FIRE, 0.45, 0xe05a2a, true),
    f("Frost Hound", 2, 20., 5., 3.4, Ai::Charge, FIRE, FROST, 0., FROST, 0.6, 0xb0e0ff, false),
    f("Storm Crow", 2, 12., 4., 3.6, Ai::Ranged, FROST, STORM, 0., STORM, 0.45, 0x5a5aa0, true),
    f("Bog Troll", 3, 60., 9., 1.8, Ai::Melee, FIRE, NONE, 0., NONE, 0.95, 0x4a6a4a, false),
    f("Magma Golem", 3, 56., 9., 1.4, Ai::Melee, WATER, FIRE, 0.4, FIRE, 0.9, 0x8a3a1a, false),
    f("Shade", 3, 32., 8., 2.8, Ai::Charge, FIRE, NONE, 0., NONE, 0.6, 0x2a1a3a, true),
    // Wardens: one holds the way on out of each land.
    f("Mother of Webs", 4, 200., 9., 2.3, Ai::Warden, FIRE, NONE, 0., EARTH, 1.5, 0x3a2a2a, false),
    f("The Bone Colossus", 4, 260., 11., 1.7, Ai::Warden, FROST, NONE, 0., NONE, 1.6, 0xe0d8c0, false),
    f("The Ashen Drake", 4, 250., 11., 2.2, Ai::Warden, WATER, FIRE, 0., FIRE, 1.6, 0x6a2a1a, false),
    f("The Tempest Seer", 4, 230., 10., 2.5, Ai::Warden, FROST, STORM, 0., STORM, 1.5, 0x4a4aa0, false),
    f("The Gloom King", 5, 440., 13., 2.4, Ai::Warden, NONE, NONE, 0., NONE, 1.8, 0x1a1020, false),
];

pub struct Land {
    pub name: &'static str,
    pub level: f32,
    pub ground: [u32; 2],
    pub rock: u32,
    pub sky: u32,
    pub foes: &'static [usize],
    pub warden: usize,
}
pub const LANDS: [Land; 7] = [
    Land { name: "The Lantern Vale", level: 1., ground: [0x2a3a2c, 0x243326], rock: 0x5a5866, sky: 0x0d0b16, foes: &[0, 1, 2, 3, 4], warden: 16 },
    Land { name: "The Drowned Mire", level: 4., ground: [0x223a36, 0x1c302c], rock: 0x3a4a44, sky: 0x08121a, foes: &[0, 3, 4, 5, 6], warden: 16 },
    Land { name: "The Bone Barrows", level: 7., ground: [0x3a3630, 0x322e2a], rock: 0x8a8478, sky: 0x100c14, foes: &[1, 2, 7, 8, 9], warden: 17 },
    Land { name: "The Cinder Marches", level: 11., ground: [0x3a2620, 0x30201a], rock: 0x5a3020, sky: 0x1a0a08, foes: &[10, 13, 14, 10, 9], warden: 18 },
    Land { name: "The Rimewaste", level: 15., ground: [0x5a6a78, 0x52626e], rock: 0xa8c0d0, sky: 0x101828, foes: &[11, 8, 13, 11, 7], warden: 17 },
    Land { name: "The Thunder Steps", level: 19., ground: [0x343048, 0x2c2a40], rock: 0x5a5a7a, sky: 0x0a0a1a, foes: &[12, 9, 7, 12, 15], warden: 19 },
    Land { name: "The Hollow", level: 23., ground: [0x241c2a, 0x1e1824], rock: 0x3a2a4a, sky: 0x050308, foes: &[15, 13, 8, 15, 7], warden: 20 },
];
/// Seconds in a land before its warden comes for you.
pub const WARDEN_AFTER: f32 = 120.;
