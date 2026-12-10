// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
// Translated from Lanterndelve's renderIcon (src/gfx.js) and litMaterial's grain (https://github.com/bboxy450/lanterndelve).

//! The pictures on the bar, the cards, the pack and the book: a model's boxes drawn small, on the CPU, the way the
//! original's renderIcon does on the GPU. An orthographic camera from (3.2, 3, 5) fits the model; a sky-and-ground
//! light, a warm key from the upper left and a blue rim from behind light it (Lambert, three.js units); the picture
//! is cut to 14 levels a channel through a 4 by 4 Bayer matrix. Each is made once and kept as runs of one colour.

use crate::models::{model, VBox};
use bboxy450_wasm::guest::rect;

pub struct Pic { runs: Vec<(u16, u16, u16, u32)> } // x, y, length, colour

type V = [f32; 3];
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn norm(a: V) -> V { let l = dot(a, a).sqrt(); [a[0] / l, a[1] / l, a[2] / l] }
fn lin(h: u32) -> V {
    let f = |c: u32| { let c = c as f32 / 255.; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } };
    [f(h >> 16 & 255), f(h >> 8 & 255), f(h & 255)]
}
fn srgb8(c: f32) -> f32 { let c = c.clamp(0., 1.); (if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1. / 2.4) - 0.055 }) * 255. }
/// The shader's hash13, for the grain on every voxel.
fn hash13(p: V) -> f32 {
    let fr = |x: f32| x - x.floor();
    let mut p = [fr(p[0] * 0.1031), fr(p[1] * 0.1031), fr(p[2] * 0.1031)];
    let d = dot(p, [p[2] + 31.32, p[1] + 31.32, p[0] + 31.32]);
    p = [p[0] + d, p[1] + d, p[2] + d];
    fr((p[0] + p[1]) * p[2])
}
const B4: [f32; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];

fn render(boxes: &[VBox], w: usize, h: usize, bg: u32, zoom: f32) -> Vec<u32> {
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for b in boxes {
        let (a, z) = ([b.p[0] - b.s[0] / 2., b.p[1], b.p[2] - b.s[2] / 2.], [b.p[0] + b.s[0] / 2., b.p[1] + b.s[1], b.p[2] + b.s[2] / 2.]);
        for k in 0..3 { lo[k] = lo[k].min(a[k]); hi[k] = hi[k].max(z[k]); }
    }
    let c = [(lo[0] + hi[0]) / 2., (lo[1] + hi[1]) / 2., (lo[2] + hi[2]) / 2.];
    let half = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(hi[2] - lo[2]) * 0.62 / zoom;
    let aspect = w as f32 / h as f32;
    let f = norm([-3.2, -3., -5.]);
    let r = norm(cross(f, [0., 1., 0.]));
    let u = cross(r, f);
    let (sky, ground) = (lin(0x8fa8ff), lin(0x2a1c18));
    let (key, kd) = (lin(0xffd9a0), norm([-3., 5., 4.]));
    let (rim, rd) = (lin(0x5f7dff), norm([4., 2., -4.]));
    let px = |v: V| [(dot(v, r) / (half * aspect) + 1.) / 2. * w as f32, (1. - dot(v, u) / half) / 2. * h as f32];
    let pv = |v: V| [dot(v, r) / (half * aspect) / 2. * w as f32, -dot(v, u) / half / 2. * h as f32];
    let mut depth = vec![f32::MAX; w * h];
    let mut col = vec![lin(bg); w * h];
    for b in boxes {
        let o = [b.p[0] - b.s[0] / 2. - c[0], b.p[1] - c[1], b.p[2] - b.s[2] / 2. - c[2]];
        let s = b.s;
        // the three faces the camera sees: +x, +y, +z
        for (n, org, e1, e2) in [
            ([1., 0., 0.], [o[0] + s[0], o[1], o[2]], [0., s[1], 0.], [0., 0., s[2]]),
            ([0., 1., 0.], [o[0], o[1] + s[1], o[2]], [s[0], 0., 0.], [0., 0., s[2]]),
            ([0., 0., 1.], [o[0], o[1], o[2] + s[2]], [s[0], 0., 0.], [0., s[1], 0.]),
        ] {
            let (q, a, bb) = (px(org), pv(e1), pv(e2));
            let det = a[0] * bb[1] - a[1] * bb[0];
            if det.abs() < 1e-6 { continue; }
            let xs = [q[0], q[0] + a[0], q[0] + bb[0], q[0] + a[0] + bb[0]];
            let ys = [q[1], q[1] + a[1], q[1] + bb[1], q[1] + a[1] + bb[1]];
            let x0 = xs.iter().cloned().fold(f32::MAX, f32::min).floor().max(0.) as usize;
            let x1 = (xs.iter().cloned().fold(f32::MIN, f32::max).ceil() as usize).min(w);
            let y0 = ys.iter().cloned().fold(f32::MAX, f32::min).floor().max(0.) as usize;
            let y1 = (ys.iter().cloned().fold(f32::MIN, f32::max).ceil() as usize).min(h);
            let (d0, d1, d2) = (dot(org, f), dot(e1, f), dot(e2, f));
            // the light on this face does not change across it; only the grain does
            let wy = 0.5 * n[1] + 0.5;
            let (lk, lr) = (dot(n, kd).max(0.) * 3.2, dot(n, rd).max(0.) * 1.6);
            let light: V = core::array::from_fn(|k| (ground[k] + (sky[k] - ground[k]) * wy) * 1.3 + key[k] * lk + rim[k] * lr);
            for y in y0..y1 {
                for x in x0..x1 {
                    let (dx, dy) = (x as f32 + 0.5 - q[0], y as f32 + 0.5 - q[1]);
                    let al = (dx * bb[1] - dy * bb[0]) / det;
                    let be = (a[0] * dy - a[1] * dx) / det;
                    if !(0. ..=1.).contains(&al) || !(0. ..=1.).contains(&be) { continue; }
                    let d = d0 + al * d1 + be * d2;
                    let i = y * w + x;
                    if d >= depth[i] { continue; }
                    depth[i] = d;
                    col[i] = if b.glow > 0. {
                        let g = lin(b.rgb);
                        core::array::from_fn(|k| g[k] * b.glow * 0.25)
                    } else {
                        let p: V = core::array::from_fn(|k| org[k] + al * e1[k] + be * e2[k] + c[k] - n[k] * 0.01);
                        let gr = hash13([p[0].floor(), p[1].floor(), p[2].floor()]) * 0.65 + hash13([(p[0] * 0.25).floor() + 7., (p[1] * 0.25).floor() + 7., (p[2] * 0.25).floor() + 7.]) * 0.35;
                        let alb = lin(b.rgb);
                        let k_ = 1. + (gr - 0.5) * 0.16 * 2.;
                        core::array::from_fn(|k| alb[k] * k_ * light[k] / core::f32::consts::PI)
                    };
                }
            }
        }
    }
    (0..w * h).map(|i| {
        let t = (B4[((i / w) & 3) * 4 + ((i % w) & 3)] + 0.5) / 16.;
        let q = |v: f32| (((srgb8(v).round() / 255. * 14. + t).floor() / 14. * 255.).min(255.)) as u32;
        q(col[i][0]) << 16 | q(col[i][1]) << 8 | q(col[i][2])
    }).collect()
}

static mut CACHE: Vec<(String, u16, u16, u32, bool, Pic)> = Vec::new();

/// The picture of model `name` at w by h on `bg`, made the first time it is asked for. `off`: greyed and darkened
/// (the original's `grayscale(0.9) brightness(0.5)` on a slot that cannot act).
pub fn pic(name: &str, w: u16, h: u16, bg: u32, zoom: f32, off: bool) -> &'static Pic {
    let cache = unsafe { &mut *core::ptr::addr_of_mut!(CACHE) };
    if let Some(k) = cache.iter().position(|e| e.0 == name && e.1 == w && e.2 == h && e.3 == bg && e.4 == off) { return &cache[k].5; }
    let mut px = render(model(name), w as usize, h as usize, bg, zoom);
    if off {
        for c in px.iter_mut() {
            let ch = |s: u32| (*c >> s & 255) as f32;
            let l = 0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0);
            let f = |s: u32| ((ch(s) + (l - ch(s)) * 0.9) * 0.5) as u32;
            *c = f(16) << 16 | f(8) << 8 | f(0);
        }
    }
    let mut runs = vec![];
    for y in 0..h as usize {
        let mut x = 0;
        while x < w as usize {
            let c = px[y * w as usize + x];
            let mut e = x + 1;
            while e < w as usize && px[y * w as usize + e] == c { e += 1; }
            runs.push((x as u16, y as u16, (e - x) as u16, c));
            x = e;
        }
    }
    cache.push((name.to_string(), w, h, bg, off, Pic { runs }));
    &cache.last().unwrap().5
}

/// Draw the columns `cut..cut + cols` of `p` at (x, y), each pixel `k` screen pixels (snapped).
pub fn draw(p: &Pic, x: f32, y: f32, k: f32, cut: u16, cols: u16, alpha: f32) {
    let s = |v: f32| (v * k).round();
    for &(rx, ry, len, c) in &p.runs {
        let (a, b) = (rx.max(cut), (rx + len).min(cut + cols));
        if a >= b { continue; }
        let (x0, x1) = (s((a - cut) as f32), s((b - cut) as f32));
        let (y0, y1) = (s(ry as f32), s(ry as f32 + 1.));
        rect(x + x0, y + y0, x1 - x0, y1 - y0, c, alpha);
    }
}

/// `object-fit: cover` of a 3:2 picture in a `size` square, as the original shows art in a slot.
/// False (and nothing drawn) when there is no such model.
pub fn cover(name: &str, x: f32, y: f32, size: f32, bg: u32, off: bool) -> bool {
    if model(name).is_empty() { return false; }
    let h = size as u16;
    let w = (size * 1.5).round() as u16;
    let p = pic(name, w, h, bg, 1., off);
    draw(p, x, y, 1., (w - h) / 2, h, 1.);
    true
}
