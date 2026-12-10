// Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
// Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
// Copied from Lanternmarch 2 (https://github.com/bboxy450/lanternmarch2), src/cam.rs.
// Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.

//! The camera the host draws with, done the same way here: so a tap finds the tile under it and a label
//! sits over the foe it names. Mirrors bboxy450-wasm's renderer (an orbit camera, vertical fov).

#[derive(Clone, Copy)]
pub struct Cam { pub target: [f32; 3], pub yaw: f32, pub pitch: f32, pub dist: f32, pub fov: f32 }

type V = [f32; 3];
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: V) -> V { let l = dot(a, a).sqrt().max(1e-6); [a[0] / l, a[1] / l, a[2] / l] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }

impl Cam {
    pub fn set(&self) { bboxy450_wasm::guest::camera(self.target, self.yaw, self.pitch, self.dist, self.fov); }

    fn basis(&self) -> (V, V, V, V) {
        let (sy, cy, sp, cp) = (self.yaw.sin(), self.yaw.cos(), self.pitch.sin(), self.pitch.cos());
        let t = self.target;
        let eye = [t[0] + self.dist * cp * sy, t[1] + self.dist * sp, t[2] + self.dist * cp * cy];
        let f = norm(sub(t, eye));
        let s = norm(cross(f, [0., 1., 0.]));
        (eye, f, s, cross(s, f))
    }

    /// Where world point `p` lands on a `w` by `h` screen, in points.
    pub fn project(&self, p: V, w: f32, h: f32) -> (f32, f32) {
        let (eye, f, s, u) = self.basis();
        let d = sub(p, eye);
        let z = dot(d, f).max(1e-3);
        let th = (self.fov.to_radians() / 2.).tan();
        let x = dot(d, s) / (z * th * (w / h));
        let y = dot(d, u) / (z * th);
        ((x + 1.) / 2. * w, (1. - y) / 2. * h)
    }

    /// The ground point (y = 0) under screen point (`sx`, `sy`).
    pub fn ground(&self, sx: f32, sy: f32, w: f32, h: f32) -> Option<(f32, f32)> {
        let (eye, f, s, u) = self.basis();
        let th = (self.fov.to_radians() / 2.).tan();
        let (x, y) = (sx / w * 2. - 1., 1. - sy / h * 2.);
        let dir = [f[0] + s[0] * x * th * (w / h) + u[0] * y * th, f[1] + s[1] * x * th * (w / h) + u[1] * y * th, f[2] + s[2] * x * th * (w / h) + u[2] * y * th];
        if dir[1] >= -1e-4 { return None; }
        let t = -eye[1] / dir[1];
        Some((eye[0] + dir[0] * t, eye[2] + dir[2] * t))
    }
}
