// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Copied from Lanternmarch 2 (https://github.com/bboxy450/lanternmarch2), src/cam.rs.
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.

//! The camera the host draws with, done the same way here: so a tap finds the tile under it and a label
//! sits over the foe it names. Mirrors bboxy450-wasm's renderer (an orbit camera; fov 0 is orthographic,
//! `dist` then the height of the view).

#[derive(Clone, Copy)]
pub struct Cam { pub target: [f32; 3], pub yaw: f32, pub pitch: f32, pub dist: f32, pub fov: f32 }

type V = [f32; 3];
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: V) -> V { let l = dot(a, a).sqrt().max(1e-6); [a[0] / l, a[1] / l, a[2] / l] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }

impl Cam {
    pub fn set(&self) { bboxy450_wasm::guest::camera(self.target, self.yaw, self.pitch, self.dist, self.fov); }

    /// The eye, and which way is forward, right and up. Orthographic (fov 0): the eye stands 72 back.
    fn basis(&self) -> (V, V, V, V) {
        let (sy, cy, sp, cp) = (self.yaw.sin(), self.yaw.cos(), self.pitch.sin(), self.pitch.cos());
        let t = self.target;
        let back = if self.fov > 0. { self.dist } else { 72. };
        let eye = [t[0] + back * cp * sy, t[1] + back * sp, t[2] + back * cp * cy];
        let f = norm(sub(t, eye));
        let s = norm(cross(f, [0., 1., 0.]));
        (eye, f, s, cross(s, f))
    }

    /// Where world point `p` lands on a `w` by `h` screen, in points.
    pub fn project(&self, p: V, w: f32, h: f32) -> (f32, f32) {
        let (eye, f, s, u) = self.basis();
        let d = sub(p, eye);
        let (x, y) = if self.fov > 0. {
            let z = dot(d, f).max(1e-3);
            let th = (self.fov.to_radians() / 2.).tan();
            (dot(d, s) / (z * th * (w / h)), dot(d, u) / (z * th))
        } else {
            let hh = self.dist / 2.;
            (dot(d, s) / (hh * w / h), dot(d, u) / hh)
        };
        ((x + 1.) / 2. * w, (1. - y) / 2. * h)
    }

    /// The ray through screen point (`sx`, `sy`): where it starts and which way it goes.
    pub fn ray(&self, sx: f32, sy: f32, w: f32, h: f32) -> (V, V) {
        let (eye, f, s, u) = self.basis();
        let (x, y) = (sx / w * 2. - 1., 1. - sy / h * 2.);
        if self.fov > 0. {
            let th = (self.fov.to_radians() / 2.).tan();
            let dir = [f[0] + s[0] * x * th * (w / h) + u[0] * y * th, f[1] + s[1] * x * th * (w / h) + u[1] * y * th, f[2] + s[2] * x * th * (w / h) + u[2] * y * th];
            (eye, norm(dir))
        } else {
            let (hw, hh) = (self.dist / 2. * w / h, self.dist / 2.);
            ([eye[0] + s[0] * x * hw + u[0] * y * hh, eye[1] + s[1] * x * hw + u[1] * y * hh, eye[2] + s[2] * x * hw + u[2] * y * hh], f)
        }
    }

}
