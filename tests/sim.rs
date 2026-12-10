// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Translated from Lanterndelve's test/sim.mjs (https://github.com/bboxy450/lanterndelve): the same checks, one to one.

//! The rules, checked natively: content tables, generated lands, items, every element reaction, the pack, and whole
//! journeys ridden by the built-in player with the invariants checked after every step.
//!   cargo test --release --test sim                          the checks
//!   JOURNEY_MINUTES=40 cargo test --release --test sim -- --nocapture   longer journeys, and how each hero fared

use lanterndelve2::bot::bot_think;
use lanterndelve2::data::*;
use lanterndelve2::sim::*;
use lanterndelve2::zone::*;

const DT: f32 = 1. / 30.;
fn fin(n: f32) -> bool { n.is_finite() }

/// What must hold after every step, whatever was asked for.
fn invariants(g: &Game) -> Result<(), String> {
    let h = &g.hero;
    let z = &g.zone;
    if !(fin(h.life) && h.life >= 0. && h.life <= h.d.life + 1e-4) { return Err(format!("life {} of {}", h.life, h.d.life)); }
    if !(fin(h.x) && fin(h.y) && z.fits(h.x, h.y, h.r)) { return Err(format!("hero in a wall at {}, {} in {}", h.x, h.y, LANDS[z.key as usize].key)); }
    if h.ninv as usize > INV { return Err("pack over full".into()); }
    if !(h.gold >= 0 && (h.xp as f32) < xp_to_next(h.level)) { return Err("gold and experience".into()); }
    if (h.dead != 0) != (h.life <= 0.) { return Err("dead exactly when life is gone".into()); }
    for m in g.mobs() {
        if !(m.hp > 0. && m.hp <= m.max_hp) { return Err(format!("{} hp {}/{}", m.def().key, m.hp, m.max_hp)); }
        if !(fin(m.x) && fin(m.y) && z.fits(m.x, m.y, m.r.min(0.45))) { return Err(format!("{} in a wall at {}, {}", m.def().key, m.x, m.y)); }
    }
    for s in g.shots() { if !(fin(s.x) && fin(s.y) && fin(s.dmg)) { return Err("shot".into()); } }
    if z.safe != 0 && g.live() != 0 { return Err("foes at home".into()); }
    Ok(())
}
fn check(g: &Game) { if let Err(e) = invariants(g) { panic!("{e}"); } }
fn steps(g: &mut Game, n: usize) { for _ in 0..n { step(g, DT); } }

/// A foe to test on: asleep, in the open, next to the hero, with as much health as asked.
struct Arena { g: Box<Game>, key: u8, hp: f32 }
impl Arena {
    fn new(cls: usize, key: &str, hp: f32) -> (Arena, usize) {
        let mut g = new_game(11, cls);
        travel(&mut g, KEEP);
        g.found |= 1 << VALE;
        travel(&mut g, VALE);
        g.nmobs = 0;
        g.hero.d.s[CRIT] = 0.;
        g.wave = f32::INFINITY; // no hordes in the arena,
        g.hero.atk = f32::INFINITY;
        g.hero.ranks = [0; 4]; // and a hero who strikes and casts nothing unless a check asks
        let mut a = Arena { g, key: foe(key), hp };
        let m = a.put(None, 1.5);
        (a, m)
    }
    fn put(&mut self, k: Option<&str>, dx: f32) -> usize {
        let g = &mut self.g;
        let key = k.map_or(self.key, foe);
        let id = g.next_id;
        g.next_id += 1;
        let i = g.nmobs as usize;
        g.mobs[i] = Mob {
            id, key, champ: NONE, boss: 0, horde: 0, awake: 0, act: 0, dead: 0, _p: 0, lvl: 1, brood: 0, casts: 0,
            x: g.hero.x + dx, y: g.hero.y, r: 0.3, face: 0., hp: self.hp, max_hp: self.hp, dmg: 1., spd: 0., cd: 9., wind: 0.,
            move_at: 99., dash: 0., dash_cd: 99., dash_a: 0., reach: 0., st: Marks::default(),
        };
        g.nmobs += 1;
        i
    }
}
fn lost(g: &Game, m: usize) -> f32 { g.mobs[m].max_hp - g.mobs[m].hp }
fn reacted(g: &Game, kind: u8) -> bool { g.ev().iter().any(|e| e.t == E_REACT && e.kind == kind) }
fn blow(el: u8, mark: Mark) -> Blow { Blow { mark, ..Blow::el(el) } }

#[test]
fn content_holds_together() {
    // every land has foes that exist, every warden is a foe, and lands get harder in order
    for k in 1..LANDS.len() {
        let l = &LANDS[k];
        for grp in l.groups { for f in grp.iter() { foe(f); } }
        if !l.boss.is_empty() { assert!(FOES[foe(l.boss) as usize].boss); }
        assert!(LANDS[k].lvl >= LANDS[k - 1].lvl || k == 1);
    }
    for f in FOES.iter() { assert!(f.hp > 0. && f.dmg > 0. && f.spd > 0., "{}", f.key); if !f.brood.is_empty() { foe(f.brood); } if f.boss { assert!(!f.moves.is_empty()); } }
    // four heroes, each with four skills, learned at levels 1, 2, 6 and 10, none shared
    let mut all = vec![];
    for h in HEROES.iter() { assert_eq!(h.skills.map(|s| SKILLS[s].at), [1, 2, 6, 10], "{}", h.key); all.extend(h.skills); }
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 16, "no skill is shared");
    for (s, list) in BASES.iter().enumerate() { assert!(s < SLOTS.len() && !list.is_empty()); }
    for a in AFFIXES.iter() { assert!(a.2 <= a.3 && a.4 != 0); }
    assert_eq!(CHAMPS.len(), 6);
    assert_eq!(MARKS.len(), 7);
}

#[test]
fn lands_can_be_walked_and_hold_their_packs() {
    let (mut packs, mut n) = (0, 0);
    for seed in 1..=15u32 {
        for key in 0..LANDS.len() as u8 {
            let (z, ps) = gen_zone(key, seed * 977, seed % 3);
            let out = z.objects().iter().find(|o| o.kind == O_EXIT).unwrap();
            assert!(z.fits(z.spawn[0], z.spawn[1], 0.3), "{key} {seed}: spawn in a wall");
            let path = find_path(&z, z.spawn[0], z.spawn[1], out.x as f32 + 0.5, out.y as f32 + 0.5).unwrap();
            let end = *path.last().unwrap() as i32;
            let (ex, ey) = ((end % z.w()) as f32 + 0.5, (end / z.w()) as f32 + 0.5);
            assert!(((ex - out.x as f32 - 0.5) as f64).hypot((ey - out.y as f32 - 0.5) as f64) < 1.6, "{key} {seed}: the way on cannot be reached");
            assert!(z.objects().iter().any(|o| o.kind == O_GATE), "{key} {seed}: no waygate");
            if key == KEEP { assert!(z.safe != 0 && ps.is_empty() && z.objects().iter().any(|o| o.kind == O_MERCHANT)); continue; }
            assert!(ps.len() >= 14, "{key} {seed}: only {} packs", ps.len());
            for p in &ps { assert!(!z.blocked(p.x.floor() as i32, p.y.floor() as i32)); }
            assert_eq!(z.boss_key != NONE, !LANDS[key as usize].boss.is_empty());
            assert_eq!(z.lvl, LANDS[key as usize].lvl + (seed % 3) * 26);
            packs += ps.len();
            n += 1;
        }
    }
    println!("      {:.1} packs a land", packs as f32 / n as f32);
}

#[test]
fn one_seed_one_land() {
    let ash = land("ash");
    let (a, pa) = gen_zone(ash, 42, 0);
    let (b, pb) = gen_zone(ash, 42, 0);
    let (c, _) = gen_zone(ash, 43, 0);
    assert!(a.ty == b.ty && pa == pb);
    assert!(a.ty != c.ty);
}

#[test]
fn items_are_sound_and_in_proportion() {
    let mut rng = Rng::new(5);
    let mut n = [0; 4];
    for i in 0..4000 {
        let it = make_item(&mut rng, 1 + (i % 30), 0., PLAIN, None);
        n[it.rarity as usize] += 1;
        assert!((it.slot as usize) < SLOTS.len() && it.nlen > 0);
        if it.slot == WEAPON { assert!(it.dmg[0] >= 1. && it.dmg[1] > it.dmg[0] && it.aps > 0., "{}", it.name()); }
        for (_, v) in it.stats() { assert!(fin(v) && v > 0.); }
        assert!(it.ns > 0 || it.rarity == PLAIN, "{}", it.name());
        assert_eq!(it.rarity == UNIQUE, it.u != NONE);
        assert!(fin(item_score(&it)) && sell_price(&it) > 0);
    }
    assert!(n[0] > n[1] && n[1] > n[2] && n[2] > n[3] && n[3] > 0, "{n:?}");
    println!("      plain {} magic {} rare {} unique {}", n[0], n[1], n[2], n[3]);
    // a deeper item of the same kind is stronger, and better finds mean more rares
    let avg = |ilvl| { let mut rng = Rng::new(9); (0..400).map(|_| item_score(&make_item(&mut rng, ilvl, 0., PLAIN, Some(WEAPON)))).sum::<f32>() / 400. };
    assert!(avg(20) > avg(10) * 1.5 && avg(10) > avg(1) * 1.5);
    let rares = |find| { let mut rng = Rng::new(9); (0..2000).filter(|_| make_item(&mut rng, 5, find, PLAIN, None).rarity >= RARE).count() };
    assert!(rares(100.) as f32 > rares(0.) as f32 * 1.5);
}

#[test]
fn the_pack_never_loses_or_copies() {
    let (mut a, _) = Arena::new(EMBER, "golem", 100000.);
    let g = &mut a.g;
    let mut rng = Rng::new(3);
    let count = |g: &Game| g.hero.ninv as usize + g.hero.eq.iter().filter(|i| i.is()).count() + g.drops().iter().filter(|d| d.item.is()).count();
    for _ in 0..12 { let it = make_item(&mut rng, 4, 0., PLAIN, None); let n = g.hero.ninv as usize; g.hero.inv[n] = it; g.hero.ninv += 1; }
    let n = count(g);
    for _ in 0..300 {
        match rng.int(3) {
            0 => { let i = rng.int((g.hero.ninv as usize).max(1)); equip(g, i); }
            1 => { let k = rng.int(WORN); unequip(g, k); }
            _ => { let i = rng.int((g.hero.ninv as usize).max(1)); drop_item(g, i); }
        }
        assert_eq!(count(g), n);
        assert!(fin(g.hero.d.avg) && g.hero.d.life > 0.);
    }
    for k in slot_keys() { if g.hero.eq[k].is() { assert_eq!(g.hero.eq[k].slot, WORN_SLOT[k]); } }
    travel(g, KEEP);
    let (gold, had) = (g.hero.gold, g.hero.ninv);
    if had > 0 { assert!(sell(g, 0) > 0); assert!(g.hero.gold > gold && g.hero.ninv == had - 1); }
}

#[test]
fn what_is_worn_is_what_the_hero_is() {
    let (mut a, _) = Arena::new(EMBER, "golem", 100000.);
    let g = &mut a.g;
    let base = g.hero.d;
    g.hero.ranks[0] = 1;
    let mut body = Item { slot: BODY, rarity: RARE, ilvl: 1, nb: 1, bk: [ARMOR as u8, 0], bv: [10., 0.], ns: 3, ..Item::EMPTY };
    body.sk[..3].copy_from_slice(&[LIFE as u8, DMGPCT as u8, SKILLSUP as u8]);
    body.sv[..3].copy_from_slice(&[20., 50., 1.]);
    g.hero.eq[3] = body;
    refresh(g);
    assert_eq!(g.hero.d.s[ARMOR], base.s[ARMOR] + 10.);
    assert_eq!(g.hero.d.life, base.life + 20.);
    assert!(g.hero.d.avg > base.avg * 1.3);
    assert_eq!(rank_of(g, FLASK), 2);
    assert_eq!(rank_of(g, WILDFIRE), 0, "a skill not yet learned stays unlearned");
    g.hero.eq[5] = Item { slot: CHARM, rarity: UNIQUE, ilvl: 1, u: IDOL, ..Item::EMPTY };
    refresh(g);
    assert!(g.hero.d.has(IDOL));
}

#[test]
fn blows_and_elements() {
    let (mut a, m) = Arena::new(EMBER, "troll", 100000.);
    hit_mob(&mut a.g, m, 100., Blow::PLAIN);
    assert_eq!(lost(&a.g, m), 100.);
    hit_mob(&mut a.g, m, 100., Blow::el(FIRE));
    assert_eq!(lost(&a.g, m), 250.);
    let (mut b, bm) = Arena::new(EMBER, "cinderimp", 100000.);
    hit_mob(&mut b.g, bm, 100., Blow::el(FIRE));
    assert_eq!(lost(&b.g, bm), 50.);
    let (mut c, cm) = Arena::new(EMBER, "golem", 100000.);
    hit_mob(&mut c.g, cm, 100., Blow::PLAIN);
    assert_eq!(lost(&c.g, cm), 60., "armour takes its share");
    hit_mob(&mut c.g, cm, 100., Blow::el(WATER));
    assert_eq!(lost(&c.g, cm), 210., "but not from what it is weak to");
}

#[test]
fn oil_then_fire_explodes() {
    let (mut a, m) = Arena::new(EMBER, "troll", 100000.);
    let near = a.put(None, 2.5);
    let far = a.put(None, 9.);
    let g = &mut a.g;
    hit_mob(g, m, 1., blow(OIL, Mark(OILED, 3.)));
    assert_eq!(g.mobs[m].st.oil, 3.);
    let before = lost(g, m);
    hit_mob(g, m, 1., Blow::el(FIRE));
    assert_eq!(g.mobs[m].st.oil, 0.);
    assert!(lost(g, m) - before > 3. * g.hero.d.avg * 0.8, "the blast");
    assert!(lost(g, near) > 0. && g.mobs[near].st.burn > 0.);
    assert_eq!(lost(g, far), 0.);
    assert!(reacted(g, R_EXPLODE));
    // Oil on a foe already burning goes up at once; Storm sets Oil off too
    let (mut a, m) = Arena::new(EMBER, "troll", 100000.);
    hit_mob(&mut a.g, m, 1., blow(FIRE, Mark(BURN, 5.)));
    let b = lost(&a.g, m);
    hit_mob(&mut a.g, m, 1., blow(OIL, Mark(OILED, 2.)));
    assert!(a.g.mobs[m].st.oil == 0. && lost(&a.g, m) > b + 2.);
    let (mut s, sm) = Arena::new(TIDE, "troll", 100000.);
    hit_mob(&mut s.g, sm, 1., blow(OIL, Mark(OILED, 2.)));
    hit_mob(&mut s.g, sm, 1., Blow::el(STORM));
    assert_eq!(s.g.mobs[sm].st.oil, 0.);
}

#[test]
fn wet_then_storm_conducts() {
    let (mut a, m) = Arena::new(TIDE, "troll", 100000.);
    let near = a.put(None, 3.);
    let g = &mut a.g;
    hit_mob(g, m, 1., blow(WATER, Mark(WET, 5.)));
    let b = lost(g, m);
    hit_mob(g, m, 100., Blow::el(STORM));
    assert_eq!(lost(g, m) - b, 200.);
    assert_eq!(g.mobs[m].st.wet, 0.);
    assert_eq!(lost(g, near), 100.);
    g.hero.d.u |= 1 << ROD;
    hit_mob(g, m, 1., blow(WATER, Mark(WET, 5.)));
    let n0 = lost(g, near);
    hit_mob(g, m, 100., Blow::el(STORM));
    assert_eq!(lost(g, near) - n0, 200.);
}

#[test]
fn wet_then_frost_freezes_and_shatters() {
    let (mut a, m) = Arena::new(RIME, "troll", 100000.);
    let g = &mut a.g;
    hit_mob(g, m, 1., blow(WATER, Mark(WET, 5.)));
    hit_mob(g, m, 1., Blow::el(FROST));
    assert!(g.mobs[m].st.frozen > 2. && g.mobs[m].st.wet == 0.);
    let b = lost(g, m);
    hit_mob(g, m, 100., Blow::PLAIN);
    assert_eq!(lost(g, m) - b, 200.);
    assert_eq!(g.mobs[m].st.frozen, 0.);
    hit_mob(g, m, 1., blow(WATER, Mark(WET, 5.)));
    hit_mob(g, m, 1., Blow::el(FROST));
    assert_eq!(g.mobs[m].st.frozen, 0., "still shaking off the last one");
    assert!(g.mobs[m].st.chill > 0.);
    let (mut p, pm) = Arena::new(RIME, "troll", 100000.);
    p.g.hero.d.u |= 1 << PICK;
    hit_mob(&mut p.g, pm, 1., blow(FROST, Mark(CHILL, 3.)));
    hit_mob(&mut p.g, pm, 1., Blow::el(WATER));
    assert!(p.g.mobs[pm].st.frozen > 0., "Water on Chill freezes too");
    let pb = lost(&p.g, pm);
    hit_mob(&mut p.g, pm, 100., Blow::PLAIN);
    assert_eq!(lost(&p.g, pm) - pb, 300.);
}

#[test]
fn a_frozen_foe_does_nothing_and_a_warden_thaws_sooner() {
    let (mut a, m) = Arena::new(RIME, "troll", 100000.);
    let g = &mut a.g;
    g.mobs[m].awake = 1; g.mobs[m].cd = 0.; g.mobs[m].spd = 3.; g.mobs[m].x = g.hero.x + 1.;
    hit_mob(g, m, 1., blow(WATER, Mark(WET, 5.)));
    hit_mob(g, m, 1., Blow::el(FROST));
    let (life, x) = (g.hero.life, g.mobs[m].x);
    steps(g, 60);
    assert!(g.hero.life >= life);
    assert_eq!(g.mobs[m].x, x);
    let (mut b, bm) = Arena::new(RIME, "colossus", 100000.);
    b.g.mobs[bm].boss = 1;
    hit_mob(&mut b.g, bm, 1., blow(WATER, Mark(WET, 5.)));
    hit_mob(&mut b.g, bm, 1., Blow::el(FROST));
    assert!(b.g.mobs[bm].st.frozen > 0. && b.g.mobs[bm].st.frozen < 1.2);
}

#[test]
fn burn_scald_and_quench() {
    let (mut a, m) = Arena::new(EMBER, "rattler", 100000.);
    let g = &mut a.g;
    hit_mob(g, m, 1., blow(FIRE, Mark(BURN, 10.)));
    let b = lost(g, m);
    steps(g, 30 * 6);
    assert!(lost(g, m) - b >= 35. && lost(g, m) - b <= 45., "burned {}", lost(g, m) - b);
    assert_eq!(g.mobs[m].st.burn, 0.);
    hit_mob(g, m, 1., blow(FIRE, Mark(BURN, 10.)));
    let c = lost(g, m);
    hit_mob(g, m, 1., Blow::el(WATER));
    assert!(lost(g, m) - c >= 40. && g.mobs[m].st.burn == 0.);
    hit_mob(g, m, 1., blow(FIRE, Mark(BURN, 10.)));
    hit_mob(g, m, 1., Blow::el(FROST));
    assert_eq!(g.mobs[m].st.burn, 0.);
}

#[test]
fn steam_weakens_and_a_foe_shrugs_off_its_own_element() {
    let (mut a, m) = Arena::new(EMBER, "troll", 100000.);
    let near = a.put(None, 2.);
    let g = &mut a.g;
    hit_mob(g, m, 1., blow(WATER, Mark(WET, 5.)));
    hit_mob(g, m, 1., Blow::el(FIRE));
    assert!(g.mobs[m].st.wet == 0. && g.mobs[m].st.weak > 0. && g.mobs[near].st.weak > 0.);
    let (mut i, im) = Arena::new(EMBER, "cinderimp", 100000.);
    hit_mob(&mut i.g, im, 1., blow(FIRE, Mark(BURN, 5.)));
    assert_eq!(i.g.mobs[im].st.burn, 0.);
    assert!(reacted(&i.g, R_IMMUNE));
}

#[test]
fn every_skill_casts_itself_waits_and_hurts() {
    for (cls, who) in HEROES.iter().enumerate() {
        for (slot, &id) in who.skills.iter().enumerate() {
            let (mut a, m) = Arena::new(cls, "rattler", 100000.);
            a.put(Some("rattler"), 2.2);
            let g = &mut a.g;
            g.hero.ranks = [0; 4];
            g.hero.ranks[slot] = 1;
            if id == STEP { g.hero.has_dir = 1; g.hero.dir = [1., 0.]; }
            if id == VENOM { g.hero.atk = 0.; } // venom rides on the plain blow
            let mut casts = 0;
            for i in 0..30 * 16 {
                step(g, DT);
                casts += g.ev().iter().filter(|e| e.t == E_CAST && e.id == id as u32).count();
                g.nev = 0;
                check(g);
                if g.hero.has_dir != 0 && i == 2 { g.hero.dir = [-1., 0.]; }
            }
            assert!(casts >= 2 && casts as f32 <= 16. / SKILLS[id].cd + 1., "{} cast {casts} times in 16s", SKILLS[id].name);
            assert!(lost(g, m) > 0. || id == AEGIS, "{} did nothing", SKILLS[id].name);
            if id == VENOM { assert!(g.mobs[m].st.poison > 0.); }
        }
    }
}

#[test]
fn nothing_casts_at_home_nor_at_nothing_nor_unlearned() {
    let (mut a, m) = Arena::new(EMBER, "golem", 100000.);
    let g = &mut a.g;
    g.hero.ranks[0] = 1;
    g.mobs[m].x = g.hero.x + 30.;
    steps(g, 60);
    assert!(!(g.hero.cds[0] > 0.), "nothing near");
    g.mobs[m].x = g.hero.x + 2.;
    steps(g, 60);
    assert!(g.hero.cds[0] > 0. && !(g.hero.cds[3] > 0.), "learned and near, and only that");
    travel(g, KEEP);
    g.hero.cds = [0.; 4];
    steps(g, 60);
    assert!(!(g.hero.cds[0] > 0.), "at home");
}

#[test]
fn the_plain_blow_strikes_by_itself() {
    let (mut a, m) = Arena::new(EMBER, "slime", 9.);
    let side = a.put(Some("slime"), 0.2);
    let back = a.put(Some("slime"), -1.6);
    let g = &mut a.g;
    g.hero.atk = 0.;
    g.mobs[side].y += 1.;
    g.mobs[m].x = g.hero.x + 1.2;
    step(g, DT);
    for f in [m, side, back] { assert!(g.mobs[f].hp < 9., "one blow, all three, the one behind too"); }
    let mut i = 0;
    while i < 30 * 8 && g.live() > 0 { step(g, DT); check(g); i += 1; }
    assert_eq!(g.live(), 0);
    assert!(g.hero.xp > 0 && g.hero.kills == 3);
    let (mut t, tm) = Arena::new(TIDE, "slime", 9.);
    let g = &mut t.g;
    g.hero.atk = 0.;
    g.mobs[tm].x = g.hero.x + 5.;
    let mut shots = 0;
    let mut i = 0;
    while i < 30 * 8 && g.live() > 0 { step(g, DT); shots = shots.max(g.nshots); i += 1; }
    assert!(shots > 0 && g.live() == 0 && ((g.hero.x - g.zone.spawn[0]) as f64).hypot((g.hero.y - g.zone.spawn[1]) as f64) < 1., "she shoots from where she stands");
    let (mut f, fm) = Arena::new(EMBER, "slime", 9.);
    f.g.hero.atk = 0.;
    f.g.mobs[fm].x = f.g.hero.x + 4.;
    steps(&mut f.g, 90);
    assert_eq!(lost(&f.g, fm), 0., "out of reach is out of reach");
}

#[test]
fn hordes_come_from_beyond_sight_and_stay_behind() {
    let mut g = new_game(5, RIME);
    g.found |= 1 << VALE;
    travel(&mut g, VALE);
    let packs = g.live();
    let (mut most, mut first): (usize, Option<f32>) = (0, None);
    for _ in 0..30 * 150 {
        step(&mut g, DT);
        g.nev = 0;
        check(&g);
        g.hero.life = g.hero.d.life;
        let hs: Vec<f32> = g.mobs().filter(|m| m.horde != 0).map(|m| ((m.x - g.hero.x) as f64).hypot((m.y - g.hero.y) as f64) as f32).collect();
        most = most.max(hs.len());
        if first.is_none() && !hs.is_empty() { first = Some(hs.iter().copied().fold(f32::INFINITY, f32::min)); }
    }
    assert!(first.unwrap() > 7., "they come from beyond sight");
    assert!(most > 10 && most <= HORDE_CAP + 14, "at most {most}");
    let lvl = g.zone.lvl;
    assert!(g.waves > 30 && g.mobs().any(|m| m.horde != 0 && m.lvl >= lvl + 2), "later ones are older");
    recall(&mut g);
    assert_eq!(g.live(), 0);
    recall(&mut g);
    assert!(!g.mobs().any(|m| m.horde != 0) && g.live() <= packs, "the land as it was, without its horde");
    travel(&mut g, KEEP);
    steps(&mut g, 300);
    assert_eq!(g.live(), 0, "never at home");
}

#[test]
fn a_chest_weapon_carries_an_element() {
    let mut rng = Rng::new(5);
    let mut n = 0;
    for _ in 0..300 {
        let it = make_item(&mut rng, 5, 0., PLAIN, Some(WEAPON));
        if it.u != NONE { continue; }
        n += 1;
        assert!(it.el != NONE, "{}", it.name());
        if it.rarity != RARE { assert!(it.name().contains(WEAPON_EL[it.el as usize].0), "{}", it.name()); }
    }
    assert!(n > 250);
    let (mut a, m) = Arena::new(RIME, "golem", 100000.);
    let g = &mut a.g;
    g.hero.eq[0].el = WATER;
    refresh(g);
    assert_eq!(g.hero.d.s[el_pct(WATER)], 15.);
    g.hero.atk = 0.;
    step(g, DT);
    assert!(g.mobs[m].st.wet > 0., "the Tidal blow leaves it Wet");
    g.hero.atk = 0.;
    step(g, DT);
    assert!(g.mobs[m].st.frozen > 0., "and the Rimeguard's frost then freezes it");
    let (mut f, _) = Arena::new(EMBER, "golem", 100000.);
    f.g.hero.eq[0].el = AIR;
    refresh(&mut f.g);
    let aps = f.g.hero.d.aps;
    f.g.hero.eq[0].el = NONE;
    refresh(&mut f.g);
    assert!(aps > f.g.hero.d.aps * 1.1, "Gale strikes faster");
}

#[test]
fn rime_aegis_learned_keeps_the_rimeguard_harder() {
    let (mut a, _) = Arena::new(RIME, "golem", 100000.);
    let g = &mut a.g;
    refresh(g);
    let g0 = g.hero.d.s[GUARD];
    g.hero.ranks[1] = 1;
    refresh(g);
    let g1 = g.hero.d.s[GUARD];
    g.hero.ranks[1] = 6;
    refresh(g);
    assert!(g0 == 0. && g1 == 10. && g.hero.d.s[GUARD] == 20., "{g0} {g1} {}", g.hero.d.s[GUARD]);
}

#[test]
fn foes_wake_come_and_hurt_and_the_dead_wake_at_home() {
    let run = |armor: f32, aegis: bool| {
        let (mut a, m) = Arena::new(RIME, "wolf", 100000.);
        let g = &mut a.g;
        g.mobs[m].awake = 1; g.mobs[m].spd = 3.; g.mobs[m].dmg = 10.; g.mobs[m].cd = 0.;
        g.hero.d.s[ARMOR] = armor;
        if aegis { g.hero.buffs[B_AEGIS] = 99.; }
        let l = g.hero.life;
        steps(g, 30 * 5);
        l - g.hero.life + g.hero.d.s[LIFEREGEN] * 5.
    };
    let (bare, clad, warded) = (run(0., false), run(60., false), run(0., true));
    assert!(bare > 20. && clad < bare * 0.8 && warded < bare * 0.7, "{bare} {clad} {warded}");
    let (mut a, m) = Arena::new(DUSK, "wolf", 100000.);
    let g = &mut a.g;
    g.mobs[m].awake = 1; g.mobs[m].spd = 3.; g.mobs[m].dmg = 500.; g.mobs[m].cd = 0.;
    g.hero.gold = 100;
    let mut i = 0;
    while i < 30 * 5 && g.hero.dead == 0 { step(g, DT); check(g); i += 1; }
    assert!(g.hero.dead != 0 && g.hero.life == 0.);
    order(g, O_MOVE, 1., 1., 0);
    assert_eq!(g.hero.order, O_NONE, "the dead take no orders");
    assert_eq!(respawn(g), 10);
    assert!(g.zone.safe != 0 && g.hero.gold == 90 && g.hero.life == g.hero.d.life && g.hero.dead == 0);
}

#[test]
fn levels_deal_three_different_cards() {
    let mut g = new_game(3, TIDE);
    assert_eq!(g.hero.ranks, [1, 0, 0, 0]);
    assert!(offer(&mut g).is_none());
    gain_xp(&mut g, xp_to_next(1) as f64);
    assert!(g.hero.level == 2 && g.hero.noffers == 1 && g.hero.ranks[1] == 0, "a level alone teaches nothing");
    let o = offer(&mut g).unwrap();
    assert_eq!(o.n, 3);
    assert!(o.cards[0].t == C_LEARN && o.cards[0].id == 1);
    let keys: Vec<(u8, u8)> = o.cards.iter().map(|c| (c.t, c.id)).collect();
    assert!(keys[0] != keys[1] && keys[1] != keys[2] && keys[0] != keys[2]);
    assert!(choose(&mut g, 0) && g.hero.ranks[1] == 1 && g.hero.noffers == 0 && !choose(&mut g, 0), "chosen, and gone");
    while g.hero.level < 10 { let need = xp_to_next(g.hero.level) as f64 - g.hero.xp as f64; gain_xp(&mut g, need); }
    assert_eq!(g.hero.noffers, 8);
    while let Some(o) = offer(&mut g) {
        for c in &o.cards[..o.n as usize] {
            match c.t {
                C_LEARN => assert!(g.hero.ranks[c.id as usize] == 0 && SKILLS[HEROES[TIDE].skills[c.id as usize]].at <= g.hero.level),
                C_RANK => assert!(g.hero.ranks[c.id as usize] > 0 && g.hero.ranks[c.id as usize] < MAX_RANK),
                C_PERK => assert!(g.hero.perks[c.id as usize] < PERKS[c.id as usize].max),
                _ => panic!("a level deals no things"),
            }
        }
        choose(&mut g, 0);
    }
    assert!(g.hero.ranks.iter().all(|&r| r > 0), "every due skill was offered first");
    assert!(g.hero.d.life > HEROES[TIDE].life && g.hero.life == g.hero.d.life);
}

#[test]
fn perks_add_their_share() {
    let (mut a, m) = Arena::new(DUSK, "troll", 100000.);
    let g = &mut a.g;
    let before = g.hero.d;
    for (k, p) in PERKS.iter().enumerate() { g.hero.perks[k] = p.max; }
    refresh(g);
    for p in PERKS.iter() { assert!(g.hero.d.s[p.stat] > before.s[p.stat], "{}", p.key); }
    assert!(g.hero.d.avg >= before.avg * 1.45 && g.hero.d.life == before.life + 125.);
    g.hero.ranks[0] = 1;
    let (mx, my) = (g.mobs[m].x, g.mobs[m].y);
    cast(g, KNIVES, mx, my);
    assert_eq!(g.nshots, 3 + 3, "three knives and three spare");
    g.hero.ranks[3] = 1;
    let e = g.nev as usize;
    cast(g, WHIRL, mx, my);
    assert!(g.ev()[e..].iter().find(|x| x.t == E_CAST).unwrap().r > SKILLS[WHIRL].r * 1.7);
    let hurt = |guard: u8| {
        let (mut a, m) = Arena::new(RIME, "wolf", 100000.);
        let g = &mut a.g;
        g.hero.perks[perk("guard")] = guard;
        refresh(g);
        let l = g.hero.life;
        g.mobs[m].awake = 1; g.mobs[m].spd = 3.; g.mobs[m].dmg = 30.; g.mobs[m].cd = 0.;
        steps(g, 90);
        l - g.hero.life
    };
    assert!(hurt(5) < hurt(0) * 0.8, "Iron Skin");
}

#[test]
fn chests_champions_and_wardens_deal_things_to_wear() {
    let (mut a, _) = Arena::new(EMBER, "golem", 100000.);
    let g = &mut a.g;
    let chest = *g.zone.objects().iter().find(|o| o.kind == O_CHEST).unwrap();
    g.hero.x = chest.x as f32 + 0.5;
    g.hero.y = chest.y as f32 + 1.6;
    order(g, O_USE, 0., 0., chest.id as u32);
    let mut i = 0;
    while i < 90 && g.hero.noffers == 0 { step(g, DT); i += 1; }
    let o = offer(g).unwrap();
    assert!(g.zone.objects[chest.id as usize].used != 0 && o.kind == K_CHEST);
    assert_eq!(o.cards.map(|c| c.t), [C_ITEM, C_ITEM, C_FORGE]);
    assert_ne!(o.cards[0].item.slot, o.cards[1].item.slot);
    for c in &o.cards[..2] { assert!(c.item.rarity != PLAIN && c.item.ilvl == g.zone.lvl + 1); }
    let old = g.hero.eq[0];
    match o.cards[..2].iter().position(|c| c.item.slot == WEAPON) {
        Some(w) => { let want = o.cards[w].item; choose(g, w); assert!(g.hero.eq[0] == want && g.hero.inv().contains(&old), "worn, and the old one in the pack"); }
        None => { choose(g, 0); }
    }
    let (dmg, avg) = (g.hero.eq[0].dmg, g.hero.d.avg);
    g.hero.offers[0] = Offer { kind: K_CHEST, least: MAGIC, from: NONE, drawn: 0, n: 0, _p: [0; 3], lvl: 3, cards: o.cards };
    g.hero.noffers = 1;
    let f = offer(g).unwrap().cards.iter().position(|c| c.t == C_FORGE).unwrap();
    g.hero.offers[0].cards[f].id = 0;
    choose(g, f);
    let w = g.hero.eq[0];
    assert!(w.dmg[0] > dmg[0] && w.dmg[1] > dmg[1] && w.name().ends_with(" +1") && g.hero.d.avg > avg, "forged: {}", w.name());
    forge(&mut g.hero.eq[0]);
    assert!(g.hero.eq[0].name().ends_with(" +2") && !g.hero.eq[0].name().contains("+1"));
    for k in slot_keys() { while g.hero.eq[k].is() && g.hero.eq[k].plus < MAX_FORGE { forge(&mut g.hero.eq[k]); } }
    g.hero.offers[0] = Offer { drawn: 0, ..g.hero.offers[0] };
    g.hero.noffers = 1;
    assert_eq!(offer(g).unwrap().cards.map(|c| c.t), [C_ITEM; 3], "all forged to the top: three things to wear instead");
    g.hero.noffers = 0;
    let mut rng = Rng::new(1);
    while (g.hero.ninv as usize) < INV { let it = make_item(&mut rng, 2, 0., PLAIN, Some(HEAD)); let n = g.hero.ninv as usize; g.hero.inv[n] = it; g.hero.ninv += 1; }
    g.hero.offers[0] = Offer { drawn: 0, ..g.hero.offers[0] };
    g.hero.noffers = 1;
    let all = |g: &Game| g.hero.ninv as usize + g.drops().iter().filter(|d| d.item.is()).count() + g.hero.eq.iter().filter(|i| i.is()).count();
    let n = all(g);
    choose(g, 0);
    assert!(g.hero.ninv as usize <= INV && all(g) == n + 1, "a full pack drops what is replaced at your feet: one more thing, none lost");
    let (mut c, cm) = Arena::new(EMBER, "troll", 5.);
    let g = &mut c.g;
    g.mobs[cm].champ = STOUT;
    g.hero.atk = 0.;
    g.mobs[cm].x = g.hero.x + 1.;
    let mut i = 0;
    while i < 300 && g.live() > 0 { step(g, DT); i += 1; }
    assert!(g.hero.offers().iter().any(|o| o.kind == K_CHEST && o.least == MAGIC), "a champion leaves a choice");
    assert_eq!(g.drops().iter().filter(|d| d.item.is()).count(), 0, "and nothing to wear lies on the ground");
}

#[test]
fn draughts_and_the_quartermaster() {
    let (mut a, _) = Arena::new(EMBER, "golem", 100000.);
    let g = &mut a.g;
    assert!(!drink(g), "whole");
    g.hero.life = 10.;
    assert!(drink(g));
    assert!(g.hero.life > 30. && g.hero.potions == 2);
    g.hero.life = 10.;
    assert!(!drink(g), "too soon");
    g.hero.gold = 1000;
    assert!(!buy_potion(g) && gamble(g).is_none(), "no shop out here");
    travel(g, KEEP);
    assert!(buy_potion(g) && g.hero.gold < 1000);
    let it = gamble(g).unwrap();
    assert!(it.rarity != PLAIN && g.hero.inv().contains(&it));
}

#[test]
fn the_way_on_is_sealed_while_the_warden_lives() {
    let mut g = new_game(21, EMBER);
    let mire = land("mire");
    g.found |= 1 << VALE | 1 << mire;
    travel(&mut g, mire);
    let out = *g.zone.objects().iter().find(|o| o.kind == O_EXIT).unwrap();
    let boss = g.mobs().find(|m| m.boss != 0).unwrap().id;
    assert!(is_sealed(&g));
    g.hero.x = out.x as f32 + 0.5;
    g.hero.y = out.y as f32 + 1.5;
    order(&mut g, O_USE, 0., 0., out.id as u32);
    step(&mut g, DT);
    assert_eq!(g.zone_key, mire);
    assert!(g.ev().iter().any(|e| e.t == E_SEALED));
    let n = g.live();
    let five: Vec<usize> = (0..g.nmobs as usize).filter(|&i| g.mobs[i].dead == 0).take(5).collect();
    for m in five { if g.mobs[m].boss == 0 { hit_mob(&mut g, m, 1e6, Blow::PLAIN); } }
    let spot = (g.hero.x, g.hero.y);
    assert!(recall(&mut g) && g.zone.safe != 0);
    assert!(recall(&mut g));
    assert_eq!(g.zone_key, mire);
    assert!(g.live() < n && g.mob(boss).is_some(), "as it was left");
    assert_eq!((g.hero.x, g.hero.y), spot, "and to the very spot");
    let b = g.mob(boss).unwrap();
    hit_mob(&mut g, b, 1e7, Blow::PLAIN);
    assert!(!is_sealed(&g) && g.opened(mire) && g.hero.offers().iter().any(|o| o.kind == K_CHEST && o.least == RARE) && g.ev().iter().any(|e| e.t == E_SIGIL));
    order(&mut g, O_USE, 0., 0., out.id as u32);
    step(&mut g, DT);
    assert_eq!(g.zone_key, land("barrow"));
    assert!(g.found(land("barrow")));
    travel(&mut g, mire);
    assert!(g.live() > n - 6, "a land left behind for another fills again");
}

#[test]
fn past_the_king_the_journey_goes_deeper() {
    let mut g = new_game(22, EMBER);
    g.found = 0xff;
    travel(&mut g, HOLLOW);
    let king = (0..g.nmobs as usize).find(|&i| FOES[g.mobs[i].key as usize].key == "king").unwrap();
    let lvl = g.zone.lvl;
    hit_mob(&mut g, king, 1e8, Blow::PLAIN);
    let out = *g.zone.objects().iter().find(|o| o.kind == O_EXIT).unwrap();
    g.hero.x = out.x as f32 + 0.5;
    g.hero.y = out.y as f32 + 1.5;
    order(&mut g, O_USE, 0., 0., out.id as u32);
    step(&mut g, DT);
    assert!(g.depth == 1 && g.zone.safe != 0 && g.found == 1 << KEEP && g.opened == 0);
    g.found |= 1 << VALE;
    travel(&mut g, VALE);
    assert_eq!(g.zone.lvl, 27);
    assert!(lvl < 27);
}

#[test]
fn the_checks_can_fail() {
    let bad = |spoil: &dyn Fn(&mut Game)| { let (mut a, _) = Arena::new(EMBER, "golem", 100000.); spoil(&mut a.g); assert!(invariants(&a.g).is_err()); };
    bad(&|g| { g.hero.x = 0.5; g.hero.y = 0.5; });
    bad(&|g| g.hero.life = g.hero.d.life + 5.);
    bad(&|g| g.hero.gold = -1);
    bad(&|g| g.mobs[0].hp = 0.);
    bad(&|g| g.hero.ninv = INV as u8 + 1);
}

#[test]
fn twenty_thousand_steps_of_random_orders() {
    let mut g = new_game(77, TIDE);
    let mut rng = Rng::new(77);
    let mire = land("mire");
    g.found |= 1 << VALE | 1 << mire;
    travel(&mut g, mire);
    g.hero.d.life = 1e6;
    g.hero.life = 1e6;
    for i in 0..20000 {
        if i % 20 == 0 {
            let k = rng.int(6);
            let (w, h) = (g.zone.w as f32, g.zone.h as f32);
            if k < 2 { let (x, y) = (rng.f() * w, rng.f() * h); order(&mut g, O_MOVE, x, y, 0); }
            else if k == 2 { drink(&mut g); }
            else if k == 3 { let id = HEROES[TIDE].skills[rng.int(4)]; let (x, y) = (g.hero.x + rng.range(-6, 6) as f32, g.hero.y + rng.range(-6, 6) as f32); cast(&mut g, id, x, y); }
            else if k == 4 { if rng.chance(0.5) { g.hero.has_dir = 1; g.hero.dir = [rng.range(-1, 1) as f32, rng.range(-1, 1) as f32]; } else { g.hero.has_dir = 0; } }
            else if g.ndrops > 0 { let d = g.drops[rng.int(g.ndrops as usize)].id; order(&mut g, O_PICK, 0., 0., d); }
        }
        step(&mut g, DT);
        g.nev = 0;
        check(&g);
    }
}

#[test]
fn four_journeys_by_the_built_in_player() {
    let minutes: usize = std::env::var("JOURNEY_MINUTES").ok().and_then(|m| m.parse().ok()).unwrap_or(12);
    for (cls, who) in HEROES.iter().enumerate() {
        let mut g = new_game(7, cls);
        let (mut stuck, mut at, mut worst) = (0, String::new(), 0);
        for i in 0..30 * 60 * minutes {
            if i % 4 == 0 { bot_think(&mut g); }
            step(&mut g, DT);
            g.nev = 0;
            if let Err(e) = invariants(&g) { panic!("{}: {e} after {:.0}s", who.key, i as f32 / 30.); }
            if i % 300 == 0 {
                let hp: f32 = g.mobs().map(|m| m.hp).sum();
                let now = format!("{} {:.0} {:.0} {} {} {}", g.zone_key, g.hero.x, g.hero.y, g.hero.kills, g.hero.deaths, hp);
                stuck = if now == at { stuck + 10 } else { 0 };
                at = now;
                worst = worst.max(stuck);
            }
        }
        let lands = (1..LANDS.len() as u8).filter(|&k| g.found(k)).count();
        println!("      {:6} level {:2} deaths {:2} kills {:5} gold {:6} lands {} depth {} longest stall {worst}s", who.key, g.hero.level, g.hero.deaths, g.hero.kills, g.hero.gold, lands, g.depth);
        assert!(g.hero.level >= 5 && (g.depth > 0 || g.found(land("mire"))), "{} only reached level {}, lands {:b}", who.key, g.hero.level, g.found);
        assert!(worst < 90, "{} stood still for {worst}s at {at}", who.key);
    }
}
