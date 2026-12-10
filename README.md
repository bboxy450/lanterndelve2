# Lanterndelve 2

[Lanterndelve](https://github.com/bboxy450/lanterndelve), the autobattler action RPG, rebuilt as one
wasm file on [bboxy450-wasm](https://github.com/bboxy450/bboxy450-wasm). You move; the hero strikes
and casts by itself.

**[Play it in the browser](https://bboxy450.github.io/lanternkit/?game=lanterndelve2)**, or natively on
a Mac or an iPhone with [Lanternkit](https://github.com/bboxy450/lanternkit).

- **Four heroes.** The Ember Warden soaks foes in Oil and lights it. The Tidecaller drenches them and
  calls lightning. The Rimeguard chills, freezes and shatters behind a Rime Aegis. The Duskblade throws
  knives, steps through foes and poisons. Four skills each, up to rank 10; all of them cast themselves.
- **Elements that react.** Oil, then Fire or Storm: an explosion. Wet, then Storm: double, and it arcs.
  Wet, then Frost (or Chill, then Water): frozen, and the next blow shatters for double. Fire on Wet:
  steam that weakens. Water on Burn: the rest of the Burn at once.
- **Three cards a level**: a new skill, another rank, or one of ten perks.
- **Seven lands, seven wardens.** Every two minutes a warden comes; it winds up rings of force (get out
  of the red) and throws fans of bolts. Beat it and the road goes on.
- **It plays itself** when nobody touches it for three seconds; tap or press a key to take over.

Move with W A S D, the arrows, or by holding the pointer where you want to go. `1` to `4` picks a hero,
`1` to `3` a card.

## The cartridge

Everything that must survive is `World` in `src/game.rs`: one block of plain numbers, no pointers. The
host keeps it, so it can rewind (hold Backspace) and swap new code under a running game: run
`lanternkit run .` beside this folder, change a number in `src/data.rs`, save, and the next frame plays by
it.

| Command | What it does |
|---|---|
| `cargo build --release --target wasm32-unknown-unknown` | the cartridge, about 80 KB |
| `cargo test --release` | build it and let the built-in player play three minutes on the real host (wasmtime), with no one at the keys; check it levels, meets a warden and survives a code swap. `PLAY_MINUTES=20` plays longer and prints the journey |

Not yet in this version: things to wear, the Keep and its shops, champions.
