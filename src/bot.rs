// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve's src/bot.js (https://github.com/bboxy450/lanterndelve).

//! A plain player with no hands: it only moves, as a person does (sim.rs fights by itself), a few times a second.
//! The tests ride whole journeys with it, and the title screen lets it play.
//! Its rule: step back from what is too close and from what flies at it, close in on what is in reach of its own
//! blows, pick up what falls, wear what scores higher, open what can be opened, then walk to the way on. At home
//! it sells, stocks up on draughts and goes back to the deepest land it is strong enough for.

use crate::data::*;
use crate::sim::*;
use crate::zone::*;

/// Which card: a due skill first, then the newest skill, then perks in a fixed liking; from a chest, whatever adds
/// most to what is worn (an item against the worst worn in its slot, forging as a fifth of what is forged).
const LIKE: [&str; 12] = ["edge", "reach", "volley", "haste", "focus", "heart", "guard", "mend", "luck", "stride", "lore", "magnet"];
fn worth(g: &Game, c: &Card) -> f32 {
    let h = &g.hero;
    match c.t {
        C_LEARN => 1000.,
        C_RANK => 40. + SKILLS[HEROES[h.cls as usize].skills[c.id as usize]].at as f32,
        C_PERK => 39. - LIKE.iter().position(|&k| k == PERKS[c.id as usize].key).unwrap() as f32 * 3. - h.perks[c.id as usize] as f32 * 2.,
        C_ITEM => item_score(&c.item) - keys_for(c.item.slot).iter().map(|&k| item_score(&h.eq[k])).fold(f32::INFINITY, f32::min),
        _ => item_score(&h.eq[c.id as usize]) * 0.2,
    }
}
fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 { ((ax - bx) as f64).hypot((ay - by) as f64) as f32 }

/// One thought: what it does now, in a word.
pub fn bot_think(g: &mut Game) -> &'static str {
    if g.hero.dead != 0 { respawn(g); return "respawn"; }
    g.hero.has_dir = 0;
    if g.hero.life < g.hero.d.life * 0.45 { drink(g); }
    // wear anything better
    for i in (0..g.hero.ninv as usize).rev() {
        if i >= g.hero.ninv as usize { continue; }
        let it = g.hero.inv[i];
        let worn: Vec<f32> = keys_for(it.slot).iter().filter(|&&k| g.hero.eq[k].is()).map(|&k| item_score(&g.hero.eq[k])).collect();
        if worn.len() < if it.slot == CHARM { 2 } else { 1 } || item_score(&it) > worn.iter().copied().fold(f32::INFINITY, f32::min) { equip(g, i); }
    }
    while let Some(o) = offer(g) {
        let w: Vec<f32> = o.cards[..o.n as usize].iter().map(|c| worth(g, c)).collect();
        let best = w.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if !choose(g, w.iter().position(|&x| x == best).unwrap_or(0)) { break; }
    }
    let h = &g.hero;
    let (hx, hy, level) = (h.x, h.y, h.level);
    if g.zone.safe != 0 {
        while g.hero.ninv > 0 { sell(g, 0); }
        while g.hero.potions < 5 && g.hero.gold >= potion_price(g) { buy_potion(g); }
        while g.hero.gold >= gamble_price(g) * 2 && (g.hero.ninv as usize) < INV - 2 { gamble(g); }
        let ok: Vec<u8> = (1..LANDS.len() as u8).filter(|&k| g.found(k) && LANDS[k as usize].lvl + g.depth * DEPTH_LEVELS <= g.hero.level + 2).collect();
        if let Some(&k) = ok.last() { travel(g, k); return "travel"; }
        let out = g.zone.objects().iter().find(|o| o.kind == O_EXIT).unwrap().id;
        order(g, O_USE, 0., 0., out as u32);
        return "leave";
    }
    if g.hero.ninv as usize >= INV - 1 || (g.hero.potions == 0 && g.hero.life < g.hero.d.life * 0.5 && g.hero.gold >= potion_price(g) * 2) { travel(g, KEEP); return "home"; }
    // dodge: away from every foe pressing in and every shot about to land, the nearest pushing hardest
    let who = &HEROES[g.hero.cls as usize];
    let reach = who.basic.range;
    let keep = if who.basic.shot > 0. { 3.2 } else { 0.9 + if g.hero.life < g.hero.d.life * 0.5 { 1.2 } else { 0. } };
    let (mut px, mut py) = (0f32, 0f32);
    for m in g.mobs() {
        let d = dist(m.x, m.y, hx, hy);
        if m.awake != 0 && d < keep + m.r && d > 1e-4 { px += (hx - m.x) / d / d; py += (hy - m.y) / d / d; }
    }
    for s in g.shots().iter().filter(|s| s.hero == 0 && s.gone == 0) {
        let d = dist(s.x, s.y, hx, hy);
        let ahead = (hx - s.x) * s.vx + (hy - s.y) * s.vy > 0.;
        if ahead && d < 3. && d > 1e-4 { px += -s.vy / 9. / d; py += s.vx / 9. / d; } // step aside, across its line
    }
    if dist(px, py, 0., 0.) > 0.05 { g.hero.has_dir = 1; g.hero.dir = [px, py]; return "dodge"; }
    // close in on the nearest foe, to just inside the reach of a blow
    let mut foes: Vec<&Mob> = g.mobs().filter(|m| { let d = dist(m.x, m.y, hx, hy); d < 8.5 && (m.awake != 0 || d < 7.) }).collect();
    foes.sort_by(|a, b| dist(a.x, a.y, hx, hy).partial_cmp(&dist(b.x, b.y, hx, hy)).unwrap());
    if let Some(m) = foes.first() {
        let (mx, my, mr) = (m.x, m.y, m.r);
        if dist(mx, my, hx, hy) > reach + mr { order(g, O_MOVE, mx, my, 0); } else { order(g, O_MOVE, hx, hy, 0); }
        return "fight";
    }
    if g.hero.order != O_NONE && g.hero.order != O_MOVE { return "busy"; } // finish what was begun: the way there may lead away first
    let mut loot: Vec<&Drop> = g.drops().iter().filter(|d| d.item.is() && d.far == 0. && dist(d.x, d.y, hx, hy) < 9.).collect();
    loot.sort_by(|a, b| dist(a.x, a.y, hx, hy).partial_cmp(&dist(b.x, b.y, hx, hy)).unwrap());
    if let Some(d) = loot.first() && (g.hero.ninv as usize) < INV { let id = d.id; order(g, O_PICK, 0., 0., id); return "pick"; }
    let life_low = g.hero.life < g.hero.d.life * 0.7;
    let mut things: Vec<&Obj> = g.zone.objects().iter().filter(|o| o.used == 0 && matches!(o.kind, O_CHEST | O_STONE | O_SPRING) && o.far == 0.
        && dist(o.x as f32 + 0.5, o.y as f32 + 0.5, hx, hy) < 9. && (o.kind != O_SPRING || life_low)).collect();
    things.sort_by(|a, b| dist(a.x as f32 + 0.5, a.y as f32 + 0.5, hx, hy).partial_cmp(&dist(b.x as f32 + 0.5, b.y as f32 + 0.5, hx, hy)).unwrap());
    if let Some(o) = things.first() { let id = o.id; order(g, O_USE, 0., 0., id as u32); return "use"; }
    let out = *g.zone.objects().iter().find(|o| o.kind == O_EXIT).unwrap();
    let next = &LANDS[out.to as usize];
    // not yet strong enough for the next land: hunt here first
    if !next.safe && level + 1 < next.lvl + g.depth * DEPTH_LEVELS {
        let mut prey: Vec<&Mob> = g.mobs().filter(|x| x.boss == 0).collect();
        prey.sort_by(|a, b| dist(a.x, a.y, hx, hy).partial_cmp(&dist(b.x, b.y, hx, hy)).unwrap());
        if let Some(p) = prey.first() { let (x, y) = (p.x, p.y); order(g, O_MOVE, x, y, 0); return "hunt"; }
        if g.zone_key > VALE { travel(g, g.zone_key - 1); return "back"; }
    }
    if is_sealed(g) { let b = g.mob(g.boss_id).unwrap(); let (x, y) = (g.mobs[b].x, g.mobs[b].y); order(g, O_MOVE, x, y, 0); return "boss"; }
    order(g, O_USE, 0., 0., out.id as u32);
    "on"
}
