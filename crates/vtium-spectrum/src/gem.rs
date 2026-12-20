//! Orthographic rays through the flat faces of a cushion-cut stone.
use super::{Color, mix, spectrum};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
struct V(f32, f32, f32);
impl V {
    fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    fn scale(self, k: f32) -> Self {
        Self(self.0 * k, self.1 * k, self.2 * k)
    }
    fn advance(self, d: Self, k: f32) -> Self {
        Self(self.0 + k * d.0, self.1 + k * d.1, self.2 + k * d.2)
    }
    fn reflect(self, n: Self) -> Self {
        self.advance(n, -2. * self.dot(n))
    }
    fn refract(self, n: Self, eta: f32) -> Option<Self> {
        let cos = -self.dot(n);
        let disc = 1. - eta * eta * (1. - cos * cos);
        (disc >= 0.).then(|| self.scale(eta).advance(n, eta * cos - disc.sqrt()))
    }
    fn pose(self, turn: f32) -> Self {
        let (s, c) = 0.38_f32.sin_cos();
        let (x, y, z) = (self.0, c * self.1 - s * self.2, s * self.1 + c * self.2);
        let (s, c) = turn.sin_cos();
        let (x, z) = (x * c + z * s, z * c - x * s);
        let (s, c) = (-0.26_f32).sin_cos();
        Self(x * c - y * s, x * s + y * c, z)
    }
}

pub struct Stone(Vec<(V, f32)>);
impl Stone {
    pub fn new(turn: f32) -> Self {
        // Each ring is tangent to a rounded square. Stagger adjacent
        // rings by half a facet so their corners cut triangular faces.
        let mut planes = vec![
            (V(0., 0., 1.).pose(turn), 0.62),
            (V(0., 0., -1.).pose(turn), 0.87),
        ];
        for (count, offset, slope, distance) in [
            (16, 0., 0., 1.),
            (16, 0.5, 0.48, 1.053),
            (8, 0., 1.07, 1.243),
            (8, 0.5, 2.15, 1.70),
            (16, 0.5, -0.46, 1.025),
            (8, 0., -1.05, 1.09),
            (8, 0.5, -1.62, 1.365),
        ] {
            for i in 0..count {
                let (s, c) = (TAU * (i as f32 + offset) / count as f32).sin_cos();
                let h = (c.abs().powf(1.5) + s.abs().powf(1.5)).powf(2. / 3.);
                let n = V(c / h, s / h, slope);
                let k = 1. / n.dot(n).sqrt();
                planes.push((n.scale(k).pose(turn), distance * k));
            }
        }
        Self(planes)
    }

    // Intersect the convex solid by clipping a ray to every half space.
    fn hit(&self, p: V, d: V) -> Option<(V, V, f32)> {
        let (mut near, mut far) = (-100., 100.);
        let mut normal = d;
        for &(n, h) in &self.0 {
            let a = h - n.dot(p);
            let b = n.dot(d);
            if b.abs() < 1e-6 {
                if a < 0. {
                    return None;
                }
                continue;
            }
            let t = a / b;
            if b < 0. && t > near {
                near = t;
                normal = n;
            }
            if b > 0. && t < far {
                far = t;
            }
            if far <= near {
                return None;
            }
        }
        Some((p.advance(d, near), normal, far - near))
    }
    fn through(&self, mut p: V, mut d: V, eta: f32) -> Color {
        for _ in 0..8 {
            let mut t = 100.;
            let mut face = d;
            for &(n, h) in &self.0 {
                let cos = n.dot(d);
                if cos > 1e-5 {
                    let u = (h - n.dot(p)) / cos;
                    if u < t {
                        t = u;
                        face = n;
                    }
                }
            }
            if let Some(exit) = d.refract(face.scale(-1.), eta) {
                return studio(exit);
            }
            p = p.advance(d, t);
            d = d.reflect(face);
        }
        [7., 19., 50.]
    }
    pub fn sample(&self, x: f32, y: f32) -> Option<Color> {
        let incoming = V(0., 0., -1.);
        let (p, n, length) = self.hit(V(x, y, 3.), incoming)?;
        let mirror = studio(incoming.reflect(n));
        let mut glass = [0.; 3];
        for (channel, eta) in [1.65, 1.68, 1.71].into_iter().enumerate() {
            let d = incoming.refract(n, 1. / eta)?;
            glass[channel] = self.through(p, d, eta)[channel];
        }
        let mut rgb = mix(glass, mirror, 0.13 + 0.71 * (1. - n.2).powi(3));
        let rim = (1. - length * 4.).max(0.);
        for i in 0..3 {
            rgb[i] = rgb[i] * [0.90, 1.03, 1.1][i] + [4., 12., 24.][i] + rim * 145.;
        }
        Some(rgb)
    }
}

// A dark studio, two broad softboxes and a ribbon of colored light.
fn studio(V(x, y, z): V) -> Color {
    let angle = (x.atan2(z) / TAU + 0.5).fract();
    let mut c = mix([4., 9., 32.], [28., 146., 204.], (y + 0.18).clamp(0., 1.));
    if (y + 0.24 * x).abs() < 0.31 {
        c = spectrum(angle).map(|v| v * 0.94);
    }
    if (x + 0.32 * z).abs() < 0.073 || (y - 0.55 * x - 0.31).abs() < 0.075 || y > 0.93 {
        c = [186., 236., 272.];
    } else if (y + 0.63).abs() < 0.07 {
        c = [66., 220., 254.];
    } else if (x - 0.4 * z).abs() < 0.17 {
        c = [26., 29., 95.];
    }
    c
}
