# Lanterndelve 2

[Lanterndelve](https://github.com/bboxy450/lanterndelve), the autobattler action RPG, rebuilt as one
wasm file on [bboxy450-wasm](https://github.com/bboxy450/bboxy450-wasm). You move; the hero strikes
and casts by itself.

**[Play it in the browser](https://bboxy450.github.io/lanternkit/?game=lanterndelve2)**, or natively on
a Mac or an iPhone with [Lanternkit](https://github.com/bboxy450/lanternkit).

The whole of the original, ported rule for rule (the rng is the same mulberry32, and its checks are ported
to `tests/sim.rs`):

- **Four heroes.** The Ember Warden soaks foes in Oil and lights it. The Tidecaller drenches them and
  calls lightning. The Rimeguard chills, freezes and shatters behind a Rime Aegis. The Duskblade throws
  knives, steps through foes and poisons. Four skills each, up to rank 10; all of them cast themselves.
- **Elements that react.** Oil, then Fire or Storm: an explosion. Wet, then Storm: double, and it arcs.
  Wet, then Frost (or Chill, then Water): frozen, and the next blow shatters for double. Fire on Wet:
  steam that weakens. Water on Burn: the rest of the Burn at once. Frost and Fire quench each other.
- **Three cards a level**: a new skill, another rank, or one of twelve perks. Chests, champions and
  wardens deal cards too: things to wear, or a forge that makes something you wear a fifth stronger.
- **Things to wear**: seven places, magic and rare affixes, ten uniques that change a rule, weapons that
  carry an element. The pack holds 24; compare, wear, drop.
- **The Keep**: a quartermaster who buys, sells draughts and gambles a crate; a waygate to every land
  you have found; you wake there when you fall, a tenth of your gold left behind.
- **Seven generated lands** with roads, water, rock and woods, chests, shrines, springs and camps; packs
  of foes with champions (swift, armoured, burning, frostbound, vampiric, leeching), hordes from beyond
  the light, and a warden holding each way on. Past the Gloom King the journey goes deeper.
- **It plays itself** when nobody touches it for four seconds; press a movement key, or B, to take over.

Enter starts, `1` to `4` picks a hero. W A S D, the arrows, or the pointer walk; click a chest, a stone or
a door to use it. Q drinks, I the pack, K skills and perks, L the elements, T home, + and - zoom, `1` to
`3` choose a card. Hover anything for what it is.

**With a game pad** (web or Mac): the left stick or the cross walks, the right stick moves a pointer and A
clicks with it. Start starts (and rises after a fall), B closes, X drinks, Y the pack, LB skills, RB the
elements, Back home, LT and RT zoom, pressing the right stick hands the lantern to the built-in player.

## The cartridge

Everything that must survive is `World` in `src/game.rs`: one block of plain numbers, no pointers. The
host keeps it, so it can rewind (hold Backspace) and swap new code under a running game: run
`lanternkit run .` beside this folder, change a number in `src/data.rs`, save, and the next frame plays by
it.

| Command | What it does |
|---|---|
| `cargo build --release --target wasm32-unknown-unknown` | the cartridge, about 520 KB |
| `cargo test --release` | the rules, natively: every check of the original (reactions, items, the pack, the Keep, wardens, hordes, four 12-minute journeys of the built-in player); then build it and let the built-in player play three minutes on the real host (wasmtime), with no one at the keys; check it levels, meets a warden and survives a code swap. `PLAY_MINUTES=20` plays longer and prints the journey |
| `node tools/models.mjs` | regenerate `src/models.rs` from the original's `src/models.js` (beside this folder): every model as the boxes its code builds, items and skills included |
| `python3 tools/fonts.py` | regenerate `src/glyphs.rs` from the original's two pixel fonts (Silkscreen, Pixelify Sans; Pillow) |
| `python3 tools/parity.py [scene ...]` | the same game (seed, hero, land) shot from the original in headless Chrome and from this cartridge in Lanternkit, side by side in `target/parity/`, with how far apart they are. Scenes: `title`, `pick`, a land (`vale`), a land with the interface (`vale+ui`), with a key pressed (`keep+i`, `keep+k`) or with the built-in player fighting (`mire+bot`) |

## The picture

`src/scene.rs` is the original's `view.js` and `gfx.js`, rule for rule, drawn with bboxy450-wasm's `Look`
(the same "3D pixel art" finish: small, HDR, tilt-shift, bloom, dithered levels, hard pixels). The land is
built once per zone from the zone's types and heights: ground cells a quarter tile wide with the original's
palette, noise and slope light, the cut edge in strata, water or lava, and the trees, mountains, reeds and
stones its seeded hashes place. Every model (heroes, 31 foes, the Keep, chests, shrines) is the original's
boxes, generated from its `models.js`. The moon lights and shadows it; lamps on things and the hero's lantern
are point lights; the fog of war lifts as the lantern passes; motes drift in each land's air.

`tools/parity.py` keeps it honest: with the windows hidden, the seven lands and the Keep differ from the
original by 1 to 3 levels in 255 on average (blurred to an eighth, so noise and moving sparks count little).

## The interface

The windows, bar and top row follow the original's stylesheet pixel for pixel: its two fonts (Silkscreen for
labels, Pixelify Sans for text, baked to bitmaps by `tools/fonts.py` and drawn as runs of pixels by
`src/font.rs`), its stepped panels and gold buttons, a 96-pixel life block, six 64-pixel slots, the whole
land on the minimap. The pictures in the slots, cards, pack and book are the models themselves, drawn small
on the CPU by `src/icon.rs` as the original's `renderIcon` does (the same camera, three lights and 14-level
dither), once each. With the interface shown, the parity scenes differ by 2 to 6 levels in 255; the title by 6.

