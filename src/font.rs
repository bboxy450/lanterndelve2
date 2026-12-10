// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.

//! Text in the original's pixel fonts (glyphs.rs): every run of lit pixels in a glyph row is one rect. A font
//! drawn at `px` other than its em is scaled, each font pixel snapped to whole screen pixels as a browser does.

pub use crate::glyphs::*;
use bboxy450_wasm::guest::rect;

fn glyph(f: &Font, c: char) -> &Glyph {
    let i = match c { ' '..='~' => c as usize - 32, '—' => 95, '·' => 96, _ => '?' as usize - 32 };
    &f.glyphs[i]
}

/// How wide `s` is in `f` at `px` pixels to the em.
pub fn width(f: &Font, s: &str, px: f32) -> f32 {
    let k = px / f.em;
    s.chars().map(|c| glyph(f, c).adv).sum::<f32>() * k
}

/// Draw `s` with the top of its line at `y`.
pub fn draw(f: &Font, x: f32, y: f32, s: &str, px: f32, rgb: u32, alpha: f32) {
    let k = px / f.em;
    let (x, y) = (x.round(), y.round());
    let snap = |v: f32| (v * k).round();
    let mut pen: f32 = 0.;
    for c in s.chars() {
        let g = glyph(f, c);
        let gx = pen.round() + g.x as f32;
        for (r, &bits) in g.rows.iter().enumerate() {
            let (y0, y1) = (snap(g.y as f32 + r as f32), snap(g.y as f32 + r as f32 + 1.));
            let mut b = bits as u32;
            let mut i = 0;
            while b != 0 {
                let skip = b.trailing_zeros();
                b >>= skip;
                i += skip;
                let run = b.trailing_ones();
                let (x0, x1) = (snap(gx + i as f32), snap(gx + (i + run) as f32));
                rect(x + x0, y + y0, x1 - x0, y1 - y0, rgb, alpha);
                b = b.checked_shr(run).unwrap_or(0);
                i += run;
            }
        }
        pen += g.adv;
    }
}

/// Draw `s` with a hard drop shadow `d` pixels down and right, as the original's text-shadow.
pub fn shadowed(f: &Font, x: f32, y: f32, s: &str, px: f32, rgb: u32, d: f32) {
    draw(f, x + d, y + d, s, px, 0x000000, 1.);
    draw(f, x, y, s, px, rgb, 1.);
}
