// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.

//! The cartridge, built for wasm32, run by the real host (bboxy450-wasm on wasmtime) with nobody at the keys:
//! the built-in player picks a hero after four idle seconds and plays. `PLAY_MINUTES=20 cargo test -- --nocapture`
//! plays longer and prints every level, warden and fall.

use bboxy450_wasm::{Cart, Input, Limits, Pad, Swap};
use std::process::Command;

fn build() -> Vec<u8> {
    let ok = Command::new("cargo")
        .args(["build", "--release", "--target", "wasm32-unknown-unknown", "--target-dir", "target/cart"])
        .status()
        .expect("cargo")
        .success();
    assert!(ok, "the cartridge builds");
    std::fs::read("target/cart/wasm32-unknown-unknown/release/lanterndelve2.wasm").unwrap()
}

/// Run `seconds` of game time at 60 frames a second; return every log line.
fn play(cart: &mut Cart, seconds: f32) -> Vec<String> {
    let input = Input { w: 960., h: 600., ..Default::default() };
    let mut log = vec![];
    for n in 0..(seconds * 60.) as u32 {
        let mut i = input.clone();
        i.t = f64::from(n) / 60.;
        cart.frame(1. / 60., &i).expect("a frame runs");
        log.extend(cart.take_log());
    }
    log
}

#[test]
fn the_built_in_player_fights_levels_and_meets_a_warden() {
    let wasm = build();
    let mut cart = Cart::new(&wasm, &[], Limits::default()).unwrap();
    cart.init().unwrap();
    let minutes: f32 = std::env::var("PLAY_MINUTES").ok().and_then(|m| m.parse().ok()).unwrap_or(3.);
    let log = play(&mut cart, minutes * 60.);
    for l in &log { println!("{l}"); }
    assert!(log.iter().any(|l| l.starts_with("begin ")), "the attract mode picks a hero");
    let levels = log.iter().filter(|l| l.starts_with("level ")).count();
    assert!(levels >= 5, "five levels in {minutes} minutes, got {levels}");
    assert!(log.iter().any(|l| l.starts_with("warden ")), "a warden comes");
}

#[test]
fn new_rules_swap_in_under_a_running_world() {
    let wasm = build();
    let mut cart = Cart::new(&wasm, &[], Limits::default()).unwrap();
    cart.init().unwrap();
    play(&mut cart, 20.);
    let before = cart.state().unwrap();
    assert_eq!(cart.swap(&wasm).unwrap(), Swap::Kept, "the same shape keeps the world");
    assert_eq!(cart.state().unwrap(), before);
    play(&mut cart, 5.);
}

/// A game pad alone starts a game, the way the hosts fold it in (`Input::pad`): Start opens the hero
/// choice, the right stick moves the pointer onto a card, A takes it.
#[test]
fn a_pad_alone_plays() {
    let wasm = build();
    let mut cart = Cart::new(&wasm, &[], Limits::default()).unwrap();
    cart.init().unwrap();
    let mut held = Input { w: 960., h: 600., x: 480., y: 300., ..Default::default() };
    let (mut was, mut log, mut t) = (Pad::default(), vec![], 0.);
    let mut go = |pad: Pad, frames: u32, cart: &mut Cart| -> Vec<String> {
        for _ in 0..frames {
            t += 1. / 60.;
            let mut i = Input { t, ..held.clone() };
            i.pad(pad, was, 1. / 60.);
            (held.x, held.y, was) = (i.x, i.y, pad);
            cart.frame(1. / 60., &i).expect("a frame runs");
            log.extend(cart.take_log());
        }
        log.clone()
    };
    let none = Pad::default();
    let button = |n: u32| Pad { buttons: 1 << n, ..none };
    go(none, 30, &mut cart);
    go(button(9), 2, &mut cart); // Start: who carries the lantern?
    go(none, 2, &mut cart);
    go(Pad { axes: [0., 0., -1., 0.], ..none }, 12, &mut cart); // the pointer onto the second card
    go(button(0), 2, &mut cart); // A
    let l = go(none, 120, &mut cart);
    assert!(l.iter().any(|l| l.starts_with("begin tide ")), "Start, the stick and A take the second hero: {l:?}");
}
