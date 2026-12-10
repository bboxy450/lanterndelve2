// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve (https://github.com/bboxy450/lanterndelve), src/sim.js: auto-cast, ring melee,
// element reactions and hordes, retold as a bboxy450-wasm cartridge.

//! Lanterndelve 2: the autobattler action RPG as a wasm cartridge. You move (W A S D, the arrows, or hold
//! the pointer where you want to go); the hero strikes and casts by itself. Every level deals three cards.
//!
//! The whole game is WORLD, one block of plain numbers: the host rewinds it, keeps it, and swaps new code
//! under it. Change a rule and save: the running game takes it. Change WORLD's shape and it starts over.

pub mod bot;
pub mod data;
pub mod sim;
pub mod zone;
#[cfg(target_arch = "wasm32")]
mod cam;
#[cfg(target_arch = "wasm32")]
mod game;
#[cfg(target_arch = "wasm32")]
mod view;
#[cfg(target_arch = "wasm32")]
mod models;
#[cfg(target_arch = "wasm32")]
mod scene;
#[cfg(target_arch = "wasm32")]
mod font;
#[cfg(target_arch = "wasm32")]
mod glyphs;
#[cfg(target_arch = "wasm32")]
mod icon;
