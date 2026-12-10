// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve's src/data.js (https://github.com/bboxy450/lanterndelve): every hero, skill, foe,
// land, item and number, one to one.

//! All game content is data: heroes, skills, foes, items, lands. The rules (sim.rs) interpret it.

// --- elements and marks ------------------------------------------------------------------------------------
pub const FIRE: u8 = 0;
pub const WATER: u8 = 1;
pub const OIL: u8 = 2;
pub const FROST: u8 = 3;
pub const STORM: u8 = 4;
pub const EARTH: u8 = 5;
pub const AIR: u8 = 6;
pub const NONE: u8 = 255;
/// [name, colour, icon]
pub const ELEMENTS: [(&str, u32, &str); 7] = [
    ("Fire", 0xff8a3a, "flame"), ("Water", 0x4aa8ff, "drop"), ("Oil", 0xd9a92c, "oil"), ("Frost", 0x9fe8ff, "flake"),
    ("Storm", 0xc9a0ff, "bolt"), ("Earth", 0xa8c070, "stone"), ("Air", 0xe4ecff, "wind"),
];
pub fn el_color(el: u8) -> u32 { if (el as usize) < 7 { ELEMENTS[el as usize].1 } else { 0xffffff } }
/// What the elements do to each other. The rules themselves are touch() in sim.rs.
pub const REACTIONS: [(u8, u8, &str, &str); 7] = [
    (FIRE, OIL, "Explosion", "Fire or Storm on an Oiled foe: it blows up, and everything near it is caught in the blast."),
    (STORM, WATER, "Conduct", "Storm on a Wet foe hits twice as hard and arcs to every foe near it."),
    (FROST, WATER, "Freeze", "Frost on a Wet foe, or Water on a Chilled one: it is Frozen solid and cannot act."),
    (FROST, NONE, "Shatter", "The next blow on a Frozen foe deals double and breaks the ice."),
    (FIRE, WATER, "Steam", "Fire on a Wet foe: a cloud of steam Weakens every foe near it."),
    (WATER, FIRE, "Scald", "Water on a Burning foe: the rest of the Burn lands at once."),
    (FROST, FIRE, "Quench", "Frost puts out Burn. Fire melts Chill and ice."),
];
pub const BURN: u8 = 0;
pub const WET: u8 = 1;
pub const OILED: u8 = 2;
pub const CHILL: u8 = 3;
pub const POISON: u8 = 4;
pub const WEAK: u8 = 5;
pub const FROZEN: u8 = 6;
/// [name, text, colour, icon], in the order above.
pub const MARKS: [(&str, &str, u32, &str); 7] = [
    ("Burn", "Takes fire damage every half second.", 0xff9a3a, "flame"),
    ("Wet", "Storm conducts through it, Frost freezes it, Fire turns it to steam.", 0x4aa8ff, "drop"),
    ("Oiled", "Fire or Storm makes it explode.", 0xd9a92c, "oil"),
    ("Chill", "Slowed. Water freezes it.", 0x9fe8ff, "flake"),
    ("Poison", "Takes damage every half second, for a long time.", 0x9be07a, "skull"),
    ("Weakened", "Deals a quarter less.", 0x9ad0ff, "weak"),
    ("Frozen", "Cannot move or act. The next blow shatters it for double.", 0xffffff, "flake"),
];
/// The element a mark belongs to: a foe that shrugs off the element shrugs off its mark.
pub fn mark_el(m: u8) -> u8 { match m { BURN => FIRE, WET => WATER, OILED => OIL, CHILL => FROST, POISON => EARTH, _ => NONE } }
/// A mark and how much of it: `NONE` for none.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark(pub u8, pub f32);
pub const NO_MARK: Mark = Mark(NONE, 0.);

// --- skills ---------------------------------------------------------------------------------------------
// kind: bolt (things that fly), burst (lands at a point), nova (around you), cone (in front of you), chain,
// dash, buff, sentry. `dmg` is a multiple of your weapon's damage; `mark` is [mark, amount]; `at` is the
// level from which a level-up may offer it; `cd` the seconds between casts. Skills cast themselves (sim.rs autocast):
// the player only moves. Every rank after the first adds 15% damage.
pub const BOLT: u8 = 0;
pub const BURST: u8 = 1;
pub const NOVA: u8 = 2;
pub const CONE: u8 = 3;
pub const CHAIN: u8 = 4;
pub const DASH: u8 = 5;
pub const BUFF: u8 = 6;
pub const SENTRY: u8 = 7;
#[derive(Clone, Copy)]
pub struct Pool { pub dur: f32, pub tick: f32, pub dmg: f32, pub slow: f32 }
#[derive(Clone, Copy)]
pub struct Skill {
    pub name: &'static str, pub el: u8, pub kind: u8, pub art: &'static str, pub at: u32, pub cd: f32, pub text: &'static str,
    pub dmg: f32, pub r: f32, pub range: f32, pub mark: Mark, pub speed: f32, pub n: u32, pub spread: f32, pub pierce: i32,
    pub splash: f32, pub arc: f32, pub hops: u32, pub fall: f32, pub dur: f32, pub rate: f32, pub freeze: f32, pub hits: u32,
    pub haste: f32, pub zone: Option<Pool>, pub poison: f32,
}
const fn sk(name: &'static str, el: u8, kind: u8, art: &'static str, at: u32, cd: f32, text: &'static str) -> Skill {
    Skill { name, el, kind, art, at, cd, text, dmg: 0., r: 0., range: 0., mark: NO_MARK, speed: 0., n: 1, spread: 0., pierce: 0, splash: 0., arc: 0., hops: 0, fall: 0., dur: 0., rate: 0., freeze: 0., hits: 1, haste: 0., zone: None, poison: 0. }
}
pub const FLASK: usize = 0;
pub const WAVE: usize = 1;
pub const FLAMESENTRY: usize = 2;
pub const WILDFIRE: usize = 3;
pub const SPLASH: usize = 4;
pub const CHAINL: usize = 5;
pub const DOWNPOUR: usize = 6;
pub const THUNDERHEAD: usize = 7;
pub const SHARDS: usize = 8;
pub const AEGIS: usize = 9;
pub const BLIZZARD: usize = 10;
pub const SLAM: usize = 11;
pub const KNIVES: usize = 12;
pub const STEP: usize = 13;
pub const VENOM: usize = 14;
pub const WHIRL: usize = 15;
/// Thunderhead's cloud: a strike every `every` seconds at `dmg` times a blow, at a foe within `range`.
pub const STORM_EVERY: f32 = 0.6;
pub const STORM_DMG: f32 = 1.3;
pub const STORM_RANGE: f32 = 6.5;
/// Rime Aegis: cast, you take `ward` as much and Chill what strikes you; learned, `guard` [first, per rank] less.
pub const AEGIS_WARD: f32 = 0.4;
pub const AEGIS_CHILL: f32 = 3.;
pub const AEGIS_GUARD: [f32; 2] = [8., 2.];
pub const SKILLS: [Skill; 16] = [
    Skill { dmg: 0.4, r: 2.1, range: 8., mark: Mark(OILED, 3.), ..sk("Oil Flask", OIL, BURST, "barrel", 1, 1.2, "Throw a flask that soaks everything where it lands in Oil.") },
    Skill { dmg: 1.3, r: 3.6, arc: 0.9, mark: Mark(BURN, 3.), ..sk("Flame Wave", FIRE, CONE, "fire", 2, 1.6, "A sheet of fire in front of you. It lights Oil.") },
    Skill { dmg: 0.55, range: 7., dur: 12., rate: 0.7, mark: Mark(BURN, 1.), ..sk("Flame Sentry", FIRE, SENTRY, "totem", 6, 6., "Set a brazier that spits fire at whatever comes near, for 12 seconds.") },
    Skill { dmg: 1.9, r: 4.4, mark: Mark(BURN, 5.), ..sk("Wildfire", FIRE, NOVA, "burst", 10, 7., "Fire rolls out from you in a ring.") },
    Skill { dmg: 1.0, speed: 11., splash: 1.6, mark: Mark(WET, 5.), ..sk("Splash", WATER, BOLT, "drop", 1, 0.7, "A ball of water that bursts and leaves foes Wet.") },
    Skill { dmg: 1.5, hops: 5, fall: 0.8, range: 8., ..sk("Chain Lightning", STORM, CHAIN, "chain", 2, 1.4, "Lightning that leaps from foe to foe, fading with each leap.") },
    Skill { dmg: 0.2, r: 3.4, range: 9., mark: Mark(WET, 3.), zone: Some(Pool { dur: 5., tick: 0.5, dmg: 0.2, slow: 2. }), ..sk("Downpour", WATER, BURST, "cloud", 6, 6., "Rain over a wide patch of ground for 5 seconds: foes in it are Wet and slowed.") },
    Skill { dur: 10., ..sk("Thunderhead", STORM, BUFF, "bolt", 10, 14., "For 10 seconds a cloud follows you and strikes a foe near you again and again.") },
    Skill { dmg: 0.9, speed: 12., n: 3, spread: 0.2, mark: Mark(CHILL, 3.), ..sk("Ice Shards", FROST, BOLT, "flake", 1, 0.8, "Three shards of ice in a fan. They Chill what they hit.") },
    Skill { dur: 8., ..sk("Rime Aegis", FROST, BUFF, "shield", 2, 10., "Learned, it hardens you: you always take 10% less, and 2% less again with every rank. Cast, for 8 seconds you take 60% less, and whatever strikes you is Chilled.") },
    Skill { dmg: 0.3, r: 3.4, range: 9., mark: Mark(CHILL, 2.), zone: Some(Pool { dur: 5., tick: 0.5, dmg: 0.4, slow: 0. }), ..sk("Blizzard", FROST, BURST, "cloud", 6, 7., "A storm of ice over a patch of ground for 5 seconds.") },
    Skill { dmg: 1.7, r: 3.4, freeze: 2.2, ..sk("Glacial Slam", FROST, NOVA, "crack", 10, 9., "Strike the ground. Everything near you is hurt and Frozen.") },
    Skill { dmg: 0.65, speed: 15., n: 3, spread: 0.16, pierce: 1, ..sk("Throwing Knives", AIR, BOLT, "fan", 1, 0.5, "Three knives in a fan. Each passes through the first foe it meets.") },
    Skill { dmg: 1.3, range: 6.5, haste: 3., ..sk("Shadowstep", AIR, DASH, "hood", 2, 3., "When foes are near, you blink ahead the way you are running, cutting everything on the way, and run faster for 3 seconds.") },
    Skill { dur: 10., poison: 2., ..sk("Venom Coat", EARTH, BUFF, "vine", 6, 12., "For 10 seconds every blow you land Poisons.") },
    Skill { dmg: 0.75, r: 2.5, hits: 3, ..sk("Whirling Steel", AIR, NOVA, "daggers", 10, 5., "Spin with both blades: three quick cuts at everything near you.") },
];

// Heroes. `basic` is the plain attack, struck by itself whenever a foe is in reach: a blade cuts every foe in a ring
// `range` around you, a bolt (`shot`) flies at the nearest. `grow` is the life a level adds.
// POWER multiplies every hero's damage: a hero here fights hordes, not packs.
pub const POWER: f32 = 1.3;
#[derive(Clone, Copy)]
pub struct Basic { pub range: f32, pub aps: f32, pub el: u8, pub mark: Mark, pub shot: f32, pub dmg: f32 }
#[derive(Clone, Copy)]
pub struct Hero {
    pub key: &'static str, pub name: &'static str, pub blurb: &'static str, pub els: [u8; 2], pub life: f32, pub grow: f32,
    pub basic: Basic, pub skills: [usize; 4], pub sig: &'static str,
    /// tunic, dark, cloak, hood, light: how the hero looks.
    pub look: [u32; 5],
}
pub const EMBER: usize = 0;
pub const TIDE: usize = 1;
pub const RIME: usize = 2;
pub const DUSK: usize = 3;
pub const HEROES: [Hero; 4] = [
    Hero { key: "ember", name: "Ember Warden", blurb: "Soaks foes in oil and sets them alight.", els: [FIRE, OIL], life: 70., grow: 9., basic: Basic { range: 2.0, aps: 1.25, el: FIRE, mark: Mark(BURN, 1.), shot: 0., dmg: 1. }, skills: [FLASK, WAVE, FLAMESENTRY, WILDFIRE], sig: "A lantern on a staff: your blows leave Burn.", look: [0x2f6aa8, 0x234f80, 0x1d3f6b, 0x285a92, 0xffd060] },
    Hero { key: "tide", name: "Tidecaller", blurb: "Drenches the field, then calls the lightning.", els: [WATER, STORM], life: 52., grow: 6., basic: Basic { range: 7.5, aps: 1.2, el: STORM, mark: NO_MARK, shot: 13., dmg: 1. }, skills: [SPLASH, CHAINL, DOWNPOUR, THUNDERHEAD], sig: "A storm glass: your plain attack is a bolt of lightning.", look: [0x1f8f8a, 0x176b68, 0x145a66, 0x23a09a, 0x7fe8ff] },
    Hero { key: "rime", name: "Rimeguard", blurb: "Stands behind a wall of ice and freezes what comes.", els: [FROST, WATER], life: 84., grow: 11., basic: Basic { range: 2.3, aps: 1.2, el: FROST, mark: Mark(CHILL, 1.5), shot: 0., dmg: 1. }, skills: [SHARDS, AEGIS, BLIZZARD, SLAM], sig: "An ice spear: long reach, and your blows Chill.", look: [0xb8c8dc, 0x8498b4, 0x35558a, 0xdde8f4, 0xbff2ff] },
    Hero { key: "dusk", name: "Duskblade", blurb: "Strikes fast and often, and is gone before the answer comes.", els: [AIR, EARTH], life: 60., grow: 7., basic: Basic { range: 1.8, aps: 1.9, el: AIR, mark: NO_MARK, shot: 0., dmg: 0.72 }, skills: [KNIVES, STEP, VENOM, WHIRL], sig: "A blade in each hand: quick blows, each a little lighter.", look: [0x3a3048, 0x26203a, 0x1a1626, 0x2f2840, 0xc9ffb0] },
];

// --- the numbers a hero is made of ------------------------------------------------------------------------------
pub const DMGFLAT: usize = 0;
pub const DMGPCT: usize = 1;
pub const APSPCT: usize = 2;
pub const ARMOR: usize = 3;
pub const LIFE: usize = 4;
pub const CDPCT: usize = 5;
pub const MOVEPCT: usize = 6;
pub const FINDPCT: usize = 7;
pub const GOLDPCT: usize = 8;
pub const CRIT: usize = 9;
pub const LIFEREGEN: usize = 10;
pub const LIFEONHIT: usize = 11;
pub const THORNS: usize = 12;
pub const LIFEONKILL: usize = 13;
/// FIREPCT + an element: that element's bonus, in element order (fire, water, oil, frost, storm, earth, air).
pub const FIREPCT: usize = 14;
pub const RESALL: usize = 21;
pub const SKILLSUP: usize = 22;
pub const AREA: usize = 23;
pub const BOLTS: usize = 24;
pub const MAGNET: usize = 25;
pub const GUARD: usize = 26;
pub const XPPCT: usize = 27;
pub const NSTAT: usize = 28;
pub const fn el_pct(el: u8) -> usize { FIREPCT + el as usize }
/// What each number reads as on an item. `{n}` is the number.
pub const STAT_TEXT: [&str; NSTAT] = [
    "+{n} damage", "+{n}% damage", "+{n}% attack speed", "+{n} armour", "+{n} life", "skills ready {n}% sooner", "+{n}% movement",
    "+{n}% better finds", "+{n}% gold", "+{n}% chance of a double blow", "+{n} life a second", "+{n} life with every blow", "attackers take {n}",
    "+{n} life for every kill", "+{n}% Fire damage", "+{n}% Water damage", "+{n}% Oil damage", "+{n}% Frost damage", "+{n}% Storm damage",
    "+{n}% Earth damage", "+{n}% Air damage", "{n}% less damage from elements", "+{n} to every skill", "+{n}% area", "+{n} bolts", "+{n}% reach for gold",
    "{n}% less damage", "+{n}% experience",
];
/// Percentages: they do not grow with the item's level.
pub const fn is_pct(k: usize) -> bool { matches!(k, CDPCT | DMGPCT | APSPCT | MOVEPCT | FINDPCT | GOLDPCT | CRIT | RESALL | SKILLSUP) || (k >= FIREPCT && k < FIREPCT + 7) }
/// One number for "is this better": what the built-in player and the green arrow both go by.
pub const WORTH: [f32; NSTAT] = [3., 0.7, 0.8, 0.7, 0.5, 1.5, 0.6, 0.15, 0.05, 1.2, 5., 4., 0.8, 1., 0.2, 0.2, 0.2, 0.2, 0.2, 0.2, 0.2, 1.2, 14., 0., 0., 0., 0., 0.];

// Perks: what a level can offer besides a skill. Each card adds `n` to the hero's `stat` once more, up to `max` times.
#[derive(Clone, Copy)]
pub struct Perk { pub key: &'static str, pub name: &'static str, pub art: &'static str, pub stat: usize, pub n: f32, pub text: &'static str, pub max: u8 }
const fn pk(key: &'static str, name: &'static str, art: &'static str, stat: usize, n: f32, text: &'static str, max: u8) -> Perk { Perk { key, name, art, stat, n, text, max } }
pub const PERKS: [Perk; 12] = [
    pk("edge", "Whetstone", "sword", DMGPCT, 12., "+12% damage", 5),
    pk("haste", "Quick Hands", "daggers", APSPCT, 10., "+10% attack speed", 5),
    pk("focus", "Clear Mind", "hourglass", CDPCT, 7., "Skills ready 7% sooner", 5),
    pk("reach", "Wide Lantern", "lantern", AREA, 15., "Rings, bursts, waves and splashes reach 15% further", 5),
    pk("volley", "Spare Quiver", "fan", BOLTS, 1., "One more bolt in every throw", 3),
    pk("heart", "Stout Heart", "heart", LIFE, 25., "+25 life", 5),
    pk("mend", "Mending", "vine", LIFEREGEN, 1., "+1 life a second", 5),
    pk("guard", "Iron Skin", "helm", GUARD, 6., "You take 6% less", 5),
    pk("luck", "Keen Eye", "star", CRIT, 6., "+6% chance of a double blow", 5),
    pk("stride", "Fleet Foot", "boot", MOVEPCT, 8., "+8% movement", 5),
    pk("magnet", "Lodestone", "coin", MAGNET, 40., "Gold and draughts come to you from 40% further", 5),
    pk("lore", "Lantern Lore", "crown", XPPCT, 12., "Kills teach you 12% more", 5),
];
pub fn perk(key: &str) -> usize { PERKS.iter().position(|p| p.key == key).unwrap() }
/// Forging a worn item makes it this much more of everything it gives.
pub const FORGE: f32 = 0.2;
pub fn xp_to_next(level: u32) -> f32 { (60. * (level as f64).powf(1.85)).round() as f32 }
pub const MAX_RANK: u8 = 10;

// --- foes -------------------------------------------------------------------------------------------------
// ai: melee (walk up and hit), ranged (keep away and shoot), charge (run at you from afar), caster (shoot and
// hex). hp, dmg and spd are for a foe of level 1; `tier` sets what it is worth.
pub const MELEE: u8 = 0;
pub const RANGED: u8 = 1;
pub const CHARGE: u8 = 2;
pub const CASTER: u8 = 3;
/// A warden's moves besides its plain blow, and the acts every foe winds up to.
pub const HIT: u8 = 1;
pub const SHOT: u8 = 2;
pub const HEX: u8 = 3;
pub const MNOVA: u8 = 4;
pub const VOLLEY: u8 = 5;
pub const SUMMON: u8 = 6;
#[derive(Clone, Copy)]
pub struct Foe {
    pub key: &'static str, pub name: &'static str, pub tier: u32, pub hp: f32, pub dmg: f32, pub spd: f32, pub ai: u8,
    pub weak: u8, pub resist: u8, pub shot: u8, pub mark: Mark, pub el: u8, pub armor: f32, pub size: f32, pub regen: f32,
    pub leech: f32, pub hex: bool, pub boss: bool, pub moves: &'static [u8], pub brood: &'static str,
    /// Body, second colour, eye or glow: how it looks.
    pub look: [u32; 3],
}
const fn fo(key: &'static str, name: &'static str, tier: u32, hp: f32, dmg: f32, spd: f32, ai: u8, look: [u32; 3]) -> Foe {
    Foe { key, name, tier, hp, dmg, spd, ai, weak: NONE, resist: NONE, shot: NONE, mark: NO_MARK, el: NONE, armor: 0., size: 0., regen: 0., leech: 0., hex: false, boss: false, moves: &[], brood: "", look }
}
pub const FOES: [Foe; 31] = [
    Foe { weak: STORM, ..fo("slime", "Gloom Slime", 1, 14., 3., 1.5, MELEE, [0x5a8a4a, 0x7fbf5a, 0xd8ff8a]) },
    fo("rattler", "Bone Rattler", 1, 16., 4., 2.2, MELEE, [0xe9e2cc, 0xb9b097, 0xff8a2a]),
    Foe { weak: STORM, ..fo("bat", "Dusk Bat", 1, 8., 3., 3.6, CHARGE, [0x3a2a4a, 0x5a4470, 0xff4a3a]) },
    fo("wolf", "Mire Wolf", 1, 15., 4., 3.3, CHARGE, [0x5a5048, 0x3e3630, 0xffd060]),
    Foe { weak: FIRE, shot: EARTH, mark: Mark(POISON, 1.), ..fo("spore", "Sporeling", 1, 12., 3., 1.6, RANGED, [0xc0a070, 0xb4472e, 0x9be07a]) },
    Foe { weak: FIRE, size: 0.6, ..fo("spiderling", "Spiderling", 1, 7., 2., 3.2, MELEE, [0x2a2430, 0x4a3e50, 0xff4a3a]) },
    Foe { weak: STORM, armor: 0.3, ..fo("knight", "Rust Knight", 2, 34., 6., 1.9, MELEE, [0x7f8696, 0x565c6c, 0xa9632e]) },
    Foe { weak: FIRE, mark: Mark(POISON, 1.), ..fo("spider", "Cave Spider", 2, 22., 5., 2.9, MELEE, [0x3a3040, 0x5a4a60, 0x9be07a]) },
    Foe { shot: NONE, ..fo("cultist", "Gloom Acolyte", 2, 20., 5., 2.0, CASTER, [0x4a1f5e, 0x2a1438, 0xb264ff]) },
    Foe { weak: FIRE, resist: FROST, mark: Mark(CHILL, 2.), el: FROST, ..fo("wraith", "Wraith", 2, 20., 5., 2.4, MELEE, [0xa8c8d8, 0x6a8aa0, 0x9fe8ff]) },
    Foe { weak: WATER, resist: STORM, armor: 0.4, ..fo("golem", "Stone Golem", 2, 44., 8., 1.4, MELEE, [0x8b8a96, 0x5f5e6c, 0x5fe6ff]) },
    Foe { weak: FIRE, mark: Mark(OILED, 2.), ..fo("tarslime", "Tar Slime", 2, 24., 5., 1.6, MELEE, [0x2a2420, 0x4a3e30, 0xd9a92c]) },
    Foe { weak: STORM, shot: WATER, mark: Mark(WET, 3.), ..fo("boghag", "Bog Hag", 2, 20., 5., 1.9, CASTER, [0x4a6a48, 0x2e4a30, 0x4aa8ff]) },
    Foe { weak: FIRE, armor: 0.3, el: FROST, mark: Mark(CHILL, 2.), ..fo("graveknight", "Grave Knight", 2, 36., 7., 2.0, MELEE, [0x4a5868, 0x2e3846, 0x9fe8ff]) },
    Foe { weak: FROST, resist: FIRE, shot: FIRE, mark: Mark(BURN, 2.), ..fo("cinderimp", "Cinder Imp", 2, 13., 4., 3.0, RANGED, [0xb4472e, 0x5a1f1a, 0xffd060]) },
    Foe { weak: FIRE, resist: FROST, el: FROST, mark: Mark(CHILL, 2.), ..fo("frosthound", "Frost Hound", 2, 20., 5., 3.4, CHARGE, [0xc8d8e4, 0x8a9cb0, 0x9fe8ff]) },
    Foe { weak: FROST, resist: STORM, shot: STORM, ..fo("stormcrow", "Storm Crow", 2, 12., 4., 3.6, RANGED, [0x2a2840, 0x44406a, 0xc9a0ff]) },
    Foe { weak: FIRE, regen: 0.03, ..fo("troll", "Bog Troll", 3, 60., 9., 1.8, MELEE, [0x5a7a4a, 0x3e5a34, 0xffd060]) },
    Foe { weak: FROST, resist: FIRE, shot: FIRE, mark: Mark(BURN, 3.), ..fo("drakeling", "Ember Drakeling", 3, 44., 7., 2.2, RANGED, [0xb4472e, 0x7c2c20, 0xff8a2a]) },
    Foe { weak: STORM, shot: NONE, hex: true, ..fo("mage", "Dread Mage", 3, 30., 7., 1.9, CASTER, [0x2a1c3a, 0x6a4a9a, 0xb264ff]) },
    Foe { weak: WATER, resist: FIRE, armor: 0.4, el: FIRE, mark: Mark(BURN, 3.), ..fo("magmagolem", "Magma Golem", 3, 56., 9., 1.4, MELEE, [0x3a2a28, 0x5a3a30, 0xff8a2a]) },
    Foe { weak: FIRE, resist: FROST, armor: 0.35, el: FROST, mark: Mark(CHILL, 2.), ..fo("rimeknight", "Rime Knight", 3, 48., 8., 2.0, MELEE, [0x9ab8d0, 0x5a7890, 0x9fe8ff]) },
    Foe { weak: WATER, resist: STORM, armor: 0.4, el: STORM, ..fo("thundergolem", "Thunder Golem", 3, 54., 9., 1.5, MELEE, [0x4a4a6a, 0x2e2e4a, 0xffe08a]) },
    Foe { weak: STORM, armor: 0.35, ..fo("gloomknight", "Gloom Knight", 3, 54., 9., 2.1, MELEE, [0x39344a, 0x231f30, 0xb264ff]) },
    Foe { weak: FIRE, leech: 0.5, ..fo("shade", "Shade", 3, 32., 8., 2.8, CHARGE, [0x1a1626, 0x2c2638, 0xb264ff]) },
    // wardens: one holds the way out of each land. `moves` are what it does besides its plain blow.
    Foe { boss: true, weak: FIRE, size: 1.5, moves: &[SUMMON, VOLLEY], brood: "spiderling", shot: EARTH, mark: Mark(POISON, 2.), ..fo("broodmother", "Mother of Webs", 4, 200., 9., 2.3, MELEE, [0x2a2430, 0x5a2a4a, 0x9be07a]) },
    Foe { boss: true, weak: FROST, size: 1.6, moves: &[MNOVA, SUMMON], brood: "rattler", ..fo("colossus", "The Bone Colossus", 4, 260., 11., 1.7, MELEE, [0xe9e2cc, 0x8a8270, 0xff8a2a]) },
    Foe { boss: true, weak: WATER, resist: FIRE, size: 1.6, moves: &[VOLLEY, MNOVA], shot: FIRE, el: FIRE, mark: Mark(BURN, 4.), ..fo("ashdrake", "The Ashen Drake", 4, 250., 11., 2.2, MELEE, [0x3a2a28, 0xb4472e, 0xff8a2a]) },
    Foe { boss: true, weak: FIRE, resist: FROST, size: 1.6, moves: &[MNOVA, VOLLEY], shot: FROST, el: FROST, mark: Mark(CHILL, 3.), ..fo("rimewyrm", "The Rime Wyrm", 4, 270., 11., 2.2, MELEE, [0xc8e0f0, 0x6a9ac0, 0x9fe8ff]) },
    Foe { boss: true, weak: FROST, resist: STORM, size: 1.5, moves: &[VOLLEY, SUMMON, MNOVA], brood: "stormcrow", shot: STORM, el: STORM, ..fo("tempest", "The Tempest Seer", 4, 230., 10., 2.5, RANGED, [0x3a2a5a, 0x6a4a9a, 0xc9a0ff]) },
    Foe { boss: true, size: 1.8, moves: &[MNOVA, VOLLEY, SUMMON], brood: "shade", shot: NONE, ..fo("king", "The Gloom King", 5, 440., 13., 2.4, MELEE, [0x2c2638, 0x41385a, 0xb264ff]) },
];
pub fn foe(key: &str) -> u8 { FOES.iter().position(|f| f.key == key).unwrap_or_else(|| panic!("no foe {key}")) as u8 }
pub const FLOATING: [&str; 6] = ["bat", "wraith", "cinderimp", "stormcrow", "shade", "tempest"];
/// What makes a champion: a pack leader with a name of its own.
pub const SWIFT: u8 = 0;
pub const STOUT: u8 = 1;
pub const BURNING: u8 = 2;
pub const FROSTBOUND: u8 = 3;
pub const VOLATILE: u8 = 4;
pub const LEECHING: u8 = 5;
pub const CHAMPS: [(&str, &str); 6] = [
    ("Swift", "Runs and strikes half again as fast."), ("Stout", "Has three times the health."), ("Burning", "Its blows set you alight."),
    ("Frostbound", "Its blows Chill you."), ("Volatile", "Bursts when it dies."), ("Leeching", "Heals with every blow it lands."),
];

// --- lands --------------------------------------------------------------------------------------------------
// The Keep is home. Every other land is crossed from its gate to its way out, which its warden holds.
// `lvl` is the level of what lives there; `land` is how it lies: [water below, rock above, trees above, dirt below].
#[derive(Clone, Copy)]
pub struct Land { pub key: &'static str, pub name: &'static str, pub safe: bool, pub lvl: u32, pub land: [f64; 4], pub groups: &'static [&'static [&'static str]], pub boss: &'static str }
pub const KEEP: u8 = 0;
pub const VALE: u8 = 1;
pub const HOLLOW: u8 = 7;
/// The keep, then every land in the order they are walked: `ORDER` in the original is indices 1 to 7.
pub const LANDS: [Land; 8] = [
    Land { key: "keep", name: "Wardens' Keep", safe: true, lvl: 1, land: [0.2, 0.74, 0.7, 0.3], groups: &[], boss: "" },
    Land { key: "vale", name: "The Lantern Vale", safe: false, lvl: 1, land: [0.3, 0.7, 0.62, 0.36], groups: &[&["slime", "slime"], &["rattler", "rattler"], &["bat", "bat", "bat"], &["wolf", "wolf"], &["spore", "slime"], &["rattler", "bat"]], boss: "" },
    Land { key: "mire", name: "The Drowned Mire", safe: false, lvl: 4, land: [0.36, 0.74, 0.56, 0.3], groups: &[&["spider", "spiderling", "spiderling"], &["tarslime", "slime"], &["boghag", "spore"], &["wolf", "wolf", "wolf"], &["tarslime", "spiderling"]], boss: "broodmother" },
    Land { key: "barrow", name: "The Bone Barrows", safe: false, lvl: 7, land: [0.28, 0.7, 0.72, 0.5], groups: &[&["knight", "rattler"], &["cultist", "rattler", "rattler"], &["wraith", "bat"], &["graveknight"], &["wraith", "rattler"], &["golem"]], boss: "colossus" },
    Land { key: "ash", name: "The Cinder Marches", safe: false, lvl: 11, land: [0.3, 0.66, 0.74, 0.54], groups: &[&["drakeling", "cinderimp"], &["magmagolem"], &["troll", "cinderimp"], &["cinderimp", "cinderimp", "cinderimp"], &["mage", "cinderimp"]], boss: "ashdrake" },
    Land { key: "frost", name: "The Rimewaste", safe: false, lvl: 15, land: [0.3, 0.68, 0.64, 0.3], groups: &[&["rimeknight"], &["frosthound", "frosthound", "frosthound"], &["wraith", "frosthound"], &["rimeknight", "wraith"], &["troll", "frosthound"], &["mage", "wraith"]], boss: "rimewyrm" },
    Land { key: "storm", name: "The Thunder Steps", safe: false, lvl: 19, land: [0.28, 0.64, 0.7, 0.42], groups: &[&["thundergolem"], &["stormcrow", "stormcrow", "stormcrow"], &["mage", "stormcrow"], &["thundergolem", "stormcrow"], &["knight", "mage"], &["troll", "stormcrow"]], boss: "tempest" },
    Land { key: "hollow", name: "The Hollow", safe: false, lvl: 23, land: [0.28, 0.66, 0.76, 0.52], groups: &[&["gloomknight", "shade"], &["shade", "shade"], &["gloomknight", "mage"], &["troll", "shade"], &["mage", "wraith", "shade"]], boss: "king" },
];
pub fn land(key: &str) -> u8 { LANDS.iter().position(|l| l.key == key).unwrap() as u8 }
/// Each time the King falls the Gloom goes deeper: every foe is this many levels higher.
pub const DEPTH_LEVELS: u32 = 26;

// --- items ------------------------------------------------------------------------------------------------------
pub const WEAPON: u8 = 0;
pub const OFFHAND: u8 = 1;
pub const HEAD: u8 = 2;
pub const BODY: u8 = 3;
pub const FEET: u8 = 4;
pub const CHARM: u8 = 5;
pub const EMPTY: u8 = 255;
/// What a hero wears: slot -> [name, how many, icon].
pub const SLOTS: [(&str, usize, &str); 6] = [("Weapon", 1, "sword"), ("Off hand", 1, "shield"), ("Head", 1, "helm"), ("Body", 1, "pouch"), ("Feet", 1, "boot"), ("Charm", 2, "gem")];
/// The places to wear things: weapon, offhand, head, body, feet, charm0, charm1. `WORN_SLOT[k]` is the slot each takes.
pub const WORN: usize = 7;
pub const WORN_SLOT: [u8; WORN] = [WEAPON, OFFHAND, HEAD, BODY, FEET, CHARM, CHARM];
// Every weapon from a chest carries an element: [word in its name, what its blows do, the mark they leave].
// It also gives +15% damage of that element. Air leaves no mark but strikes faster; Storm throws a spark instead.
pub const WEAPON_EL: [(&str, &str, u8); 7] = [
    ("Burning", "Your blows Burn.", BURN), ("Tidal", "Your blows leave foes Wet.", WET), ("Tarred", "Your blows leave foes Oiled.", OILED),
    ("Rime", "Your blows Chill.", CHILL), ("Charged", "Your blows throw a spark at a foe nearby.", NONE), ("Venom", "Your blows Poison.", POISON),
    ("Gale", "Your blows come 12% faster.", NONE),
];
/// Base items: [name, art, damage, blows a second, what it always gives at item level 1]. Damage and armour grow with
/// the item's level.
#[derive(Clone, Copy)]
pub struct Base { pub name: &'static str, pub art: &'static str, pub dmg: [f32; 2], pub aps: f32, pub stats: &'static [(usize, f32)] }
const fn ba(name: &'static str, art: &'static str, dmg: [f32; 2], aps: f32, stats: &'static [(usize, f32)]) -> Base { Base { name, art, dmg, aps, stats } }
pub const BASES: [&[Base]; 6] = [
    &[ba("Shortsword", "sword", [3., 6.], 1., &[]), ba("War Axe", "axe", [5., 9.], 0.8, &[]), ba("Twin Daggers", "daggers", [2., 4.], 1.3, &[]), ba("Mace", "mace", [4., 7.], 0.9, &[]), ba("Maul", "hammer", [7., 11.], 0.68, &[]), ba("Scythe", "scythe", [4., 8.], 0.95, &[])],
    &[ba("Buckler", "shield", [0.; 2], 0., &[(ARMOR, 5.)]), ba("Spiked Shield", "shieldspike", [0.; 2], 0., &[(ARMOR, 4.), (THORNS, 2.)]), ba("Lantern", "lantern", [0.; 2], 0., &[(CDPCT, 6.)]), ba("Orb", "orb", [0.; 2], 0., &[(CDPCT, 4.), (CRIT, 2.)])],
    &[ba("Hood", "hood", [0.; 2], 0., &[(ARMOR, 3.)]), ba("Helm", "helm", [0.; 2], 0., &[(ARMOR, 5.)]), ba("Circlet", "crown", [0.; 2], 0., &[(ARMOR, 2.), (CDPCT, 4.)])],
    &[ba("Leather Coat", "pouch", [0.; 2], 0., &[(ARMOR, 6.)]), ba("Mail", "wall", [0.; 2], 0., &[(ARMOR, 9.)]), ba("Robe", "feather", [0.; 2], 0., &[(ARMOR, 4.), (CDPCT, 6.)])],
    &[ba("Boots", "boot", [0.; 2], 0., &[(ARMOR, 3.)]), ba("Treads", "stone", [0.; 2], 0., &[(ARMOR, 5.)])],
    &[ba("Ring", "rings", [0.; 2], 0., &[]), ba("Amulet", "star", [0.; 2], 0., &[]), ba("Idol", "skull", [0.; 2], 0., &[]), ba("Charm", "thorn", [0.; 2], 0., &[])],
];
// Affixes: [word, stat, least, most at item level 1, where it fits (a bit per slot), prefix?]. Values grow with the
// item's level unless the stat is a percentage.
const ARMOUR: u8 = 0b011110;
const ANY: u8 = 0b111111;
const fn on(slots: &[u8]) -> u8 { let mut m = 0; let mut i = 0; while i < slots.len() { m |= 1 << slots[i]; i += 1; } m }
pub const AFFIXES: [(&str, usize, f32, f32, u8, bool); 22] = [
    ("Keen", DMGFLAT, 1., 3., on(&[WEAPON, CHARM]), true), ("Cruel", DMGPCT, 8., 20., on(&[WEAPON, CHARM]), true), ("Quick", APSPCT, 5., 12., on(&[WEAPON, CHARM, FEET]), true), ("Stout", ARMOR, 3., 6., ARMOUR, true),
    ("Hale", LIFE, 6., 12., ANY, true), ("Wise", CDPCT, 3., 7., ANY, true), ("Fleet", MOVEPCT, 5., 10., on(&[FEET, CHARM]), true), ("Lucky", FINDPCT, 8., 20., ANY, true), ("Gilded", GOLDPCT, 10., 30., ANY, true), ("Deadly", CRIT, 3., 7., on(&[WEAPON, CHARM, HEAD]), true),
    ("of Mending", LIFEREGEN, 0.4, 0.9, ANY, false), ("of the Leech", LIFEONHIT, 1., 2., on(&[WEAPON, CHARM]), false), ("of Thorns", THORNS, 2., 4., ARMOUR, false), ("of Harvest", LIFEONKILL, 1., 3., ANY, false),
    ("of Embers", FIREPCT, 10., 25., ANY, false), ("of Tides", FIREPCT + 1, 10., 25., ANY, false), ("of Rime", FIREPCT + 3, 10., 25., ANY, false), ("of Storms", FIREPCT + 4, 10., 25., ANY, false), ("of Gales", FIREPCT + 6, 10., 25., ANY, false), ("of Tar", FIREPCT + 2, 10., 25., ANY, false),
    ("of Warding", RESALL, 4., 8., ANY, false), ("of Mastery", SKILLSUP, 1., 1., on(&[WEAPON, OFFHAND, HEAD, CHARM]), false),
];
// Uniques: one of a kind, each with a rule of its own (`u`, read by sim.rs) on top of its numbers.
pub const ROD: u8 = 0;
pub const FLINT: u8 = 1;
pub const PICK: u8 = 2;
pub const CLEAVER: u8 = 3;
pub const WISP: u8 = 4;
pub const CIRCLET: u8 = 5;
pub const SPURS: u8 = 6;
pub const HOURGLASS: u8 = 7;
pub const IDOL: u8 = 8;
pub const THORNMAIL: u8 = 9;
#[derive(Clone, Copy)]
pub struct Unique { pub slot: u8, pub name: &'static str, pub art: &'static str, pub dmg: [f32; 2], pub aps: f32, pub base: &'static [(usize, f32)], pub stats: &'static [(usize, f32)], pub el: u8, pub text: &'static str }
pub const UNIQUES: [Unique; 10] = [
    Unique { slot: WEAPON, name: "Copper Rod", art: "bolt", dmg: [4., 7.], aps: 1.1, base: &[], stats: &[(FIREPCT + 4, 30.), (CDPCT, 8.)], el: STORM, text: "Conducted lightning arcs at full strength, not half." },
    Unique { slot: WEAPON, name: "Flint and Steel", art: "burst", dmg: [4., 8.], aps: 1., base: &[], stats: &[(FIREPCT, 25.), (FIREPCT + 2, 25.)], el: FIRE, text: "Explosions are half again as big and as deadly." },
    Unique { slot: WEAPON, name: "Ice Pick", art: "flake", dmg: [3., 7.], aps: 1.2, base: &[], stats: &[(FIREPCT + 3, 30.)], el: FROST, text: "Shattering a Frozen foe deals triple, not double." },
    Unique { slot: WEAPON, name: "Butcher's Cleaver", art: "axe", dmg: [6., 10.], aps: 0.85, base: &[], stats: &[(DMGPCT, 20.), (LIFEONHIT, 2.)], el: NONE, text: "Every kill gives back a tenth of your life." },
    Unique { slot: OFFHAND, name: "Wisp Jar", art: "lantern", dmg: [0.; 2], aps: 0., base: &[(CDPCT, 6.)], stats: &[(LIFEREGEN, 0.8)], el: NONE, text: "A wisp flies with you and strikes what you strike." },
    Unique { slot: HEAD, name: "Seer's Circlet", art: "crown", dmg: [0.; 2], aps: 0., base: &[(ARMOR, 3.), (CDPCT, 5.)], stats: &[(SKILLSUP, 1.)], el: NONE, text: "Every mark you leave lasts half again as long." },
    Unique { slot: FEET, name: "Silver Spurs", art: "boot", dmg: [0.; 2], aps: 0., base: &[(ARMOR, 4.)], stats: &[(MOVEPCT, 15.)], el: NONE, text: "A kill makes you run faster for 3 seconds." },
    Unique { slot: CHARM, name: "Hourglass", art: "hourglass", dmg: [0.; 2], aps: 0., base: &[], stats: &[(APSPCT, 8.)], el: NONE, text: "Your skills are ready a quarter sooner." },
    Unique { slot: CHARM, name: "Golden Idol", art: "coin", dmg: [0.; 2], aps: 0., base: &[], stats: &[(GOLDPCT, 60.), (FINDPCT, 25.)], el: NONE, text: "Gold you pick up mends you a little." },
    Unique { slot: BODY, name: "Thornmail", art: "thorn", dmg: [0.; 2], aps: 0., base: &[(ARMOR, 10.)], stats: &[(THORNS, 6.), (LIFE, 20.)], el: NONE, text: "What strikes you is Poisoned." },
];
pub const PLAIN: u8 = 0;
pub const MAGIC: u8 = 1;
pub const RARE: u8 = 2;
pub const UNIQUE: u8 = 3;
pub const RARITY: [(&str, u32); 4] = [("", 0xe9e2d0), ("Magic", 0x7fb4ff), ("Rare", 0xffe08a), ("Unique", 0xff9a3a)];
/// The red draught: [name, colour, what it does].
pub const POTION: (&str, u32, &str) = ("Red Draught", 0xff5a4a, "Mends 45% of your life.");
pub const POTION_MAX: u32 = 6;
// Shrines: stand at one and it lends you something for a minute.
pub const ATK: u8 = 0;
pub const DEF: u8 = 1;
pub const LORE: u8 = 2;
pub const SHRINES: [(&str, u32, &str, &str); 3] = [
    ("Shrine of Blades", 0xff8a5a, "Your blows are half again as hard.", "sword"),
    ("Shrine of Stone", 0x7fc4ff, "You take a third less.", "shield"),
    ("Shrine of Lore", 0xc08aff, "Everything teaches you half again as much.", "star"),
];

// How each land looks. `ground` is three shades for each terrain, in the order of zone.rs T.
#[derive(Clone, Copy)]
pub struct Look { pub ground: [[u32; 3]; 6], pub water: [u32; 3], pub glow: f32, pub tree: [u32; 2], pub mote: u32, pub fire: u32, pub map: u32, pub sky: u32 }
pub const LOOKS: [Look; 7] = [
    Look { ground: [[0x3f7040, 0x4a7d44, 0x386838], [0x8a8474, 0x9a9482, 0x736e60], [0x6f563a, 0x7c6242, 0x644d33], [0x1c3550, 0x1c3550, 0x1c3550], [0x5a5866, 0x64626f, 0x504e5c], [0x2c5332, 0x33603a, 0x284c2e]], water: [0x183a5c, 0x1d4468, 0x3f7fb0], glow: 0., tree: [0x2a5a32, 0x5a4028], mote: 0xd8ff8a, fire: 0xff8a30, map: 0x4a7d44, sky: 0x0d1418 },
    Look { ground: [[0x35603f, 0x3d6b45, 0x2e5538], [0x6f6a58, 0x7a7562, 0x5e5a4a], [0x4f4a34, 0x5a543a, 0x45402c], [0x1e3a34, 0x1e3a34, 0x1e3a34], [0x4a5a48, 0x546450, 0x404e3e], [0x24483a, 0x2a5242, 0x1f3f32]], water: [0x1e3a34, 0x25483c, 0x4f8a6a], glow: 0., tree: [0x24483a, 0x4a3a28], mote: 0x8dffb0, fire: 0x8dffb0, map: 0x3d6b45, sky: 0x0b1412 },
    Look { ground: [[0x5a6248, 0x646c50, 0x50583f], [0x8a8474, 0x9a9482, 0x736e60], [0x6a5a48, 0x766650, 0x5e4f40], [0x24323a, 0x24323a, 0x24323a], [0x6a6870, 0x74727a, 0x5e5c66], [0x485038, 0x505a40, 0x3f4630]], water: [0x24323a, 0x2c3c46, 0x5a7a86], glow: 0., tree: [0x4a4a38, 0x4a3e30], mote: 0xcfe8d8, fire: 0x8dffb0, map: 0x646c50, sky: 0x101214 },
    Look { ground: [[0x3a3230, 0x443a36, 0x302a28], [0x5a5450, 0x66605a, 0x4c4642], [0x4a3028, 0x56382c, 0x3e2822], [0x2a1410, 0x2a1410, 0x2a1410], [0x2e2626, 0x383030, 0x241e1e], [0x2a2422, 0x322a28, 0x221c1c]], water: [0xff5a10, 0xff7a20, 0xffc040], glow: 1.5, tree: [0x2a2220, 0x3a2a24], mote: 0xff8a2a, fire: 0xff5a2a, map: 0x4a3a34, sky: 0x140c0a },
    Look { ground: [[0xc8d8e4, 0xd8e4ee, 0xb8cad8], [0x9aa4ae, 0xa8b2bc, 0x8a949e], [0x8a98a8, 0x98a6b4, 0x7c8a9a], [0x6aa0c0, 0x6aa0c0, 0x6aa0c0], [0x8a94a4, 0x98a2b0, 0x7c8696], [0xa8bccc, 0xb6c8d6, 0x9aaebe]], water: [0x7fb8d8, 0x9fd0e8, 0xdff4ff], glow: 0., tree: [0x5a7a6a, 0x4a3a30], mote: 0xffffff, fire: 0x9fe8ff, map: 0xc8d8e4, sky: 0x1a2028 },
    Look { ground: [[0x4a4a6a, 0x54547a, 0x40405e], [0x7a7488, 0x868096, 0x6a6478], [0x5a5068, 0x665a76, 0x4e445c], [0x1c2850, 0x1c2850, 0x1c2850], [0x5a5480, 0x66608c, 0x4e4872], [0x363654, 0x3e3e60, 0x2e2e4a]], water: [0x1c2850, 0x24346a, 0x6a7ae0], glow: 0., tree: [0x2e3a4a, 0x3a3040], mote: 0xc9a0ff, fire: 0xc9a0ff, map: 0x54547a, sky: 0x0c0c1a },
    Look { ground: [[0x2c2638, 0x352e44, 0x241f2e], [0x4a4458, 0x565064, 0x3e394a], [0x3a3040, 0x44384c, 0x302836], [0x1a1030, 0x1a1030, 0x1a1030], [0x342a50, 0x3e325c, 0x2a2242], [0x241f2e, 0x2c2638, 0x1c1826]], water: [0x241640, 0x3a2266, 0x8a4ad0], glow: 0.7, tree: [0x2a2236, 0x2c2430], mote: 0xb264ff, fire: 0xb264ff, map: 0x41385a, sky: 0x08060e },
];
/// Which look each land wears: the keep wears the vale's.
pub const LAND_LOOK: [usize; 8] = [0, 0, 1, 2, 3, 4, 5, 6];
