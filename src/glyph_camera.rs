//! The four-ink arcade camera shared by the glyph reader and scenery check.
use crate::{Point, Round};

pub const GLYPH_WIDTH: usize = 96;
pub const GLYPH_HEIGHT: usize = 64;
pub const GLYPH_FEATURES: usize = 28;
pub const GLYPH_RANGE: f32 = 280.;
pub const GLYPH_FOV_DEGREES: f32 = 60.;
pub const GLYPH_PITCH: f32 = 0.11;
const N: usize = GLYPH_WIDTH * GLYPH_HEIGHT;
const RIM: u8 = 3;
const RANGE: f32 = GLYPH_RANGE;
const FOCAL: f32 = 83.13844; // 48 / tan(30 degrees)
const PITCH: f32 = GLYPH_PITCH;

#[derive(Clone, PartialEq, Eq)]
pub struct GlyphFrame {
    pub pixels: [u8; N],
}

struct Screen {
    frame: GlyphFrame,
    depth: [f32; N],
    eye: Point,
    yaw: (f32, f32),
}

impl Screen {
    fn view(&self, p: Point) -> Point {
        let (s, c) = self.yaw;
        let (x, z) = (p.x - self.eye.x, p.z - self.eye.z);
        let (ps, pc) = PITCH.sin_cos();
        let forward = s * x + c * z;
        let up = p.y - self.eye.y;
        Point::new(
            c * x - s * z,
            pc * up + ps * forward,
            pc * forward - ps * up,
        )
    }

    fn project(p: Point) -> (f32, f32) {
        (48. + FOCAL * p.x / p.z, 32. - FOCAL * p.y / p.z)
    }

    fn triangle(&mut self, corners: [Point; 3], ink: u8) {
        // Clip the game's flat faces before projecting so a foreground wall
        // still occludes the sign when its nearest corner is behind the eye.
        let p = corners.map(|p| self.view(p));
        if p.iter().all(|v| v.z > RANGE) {
            return;
        }
        let mut clipped = [Point::default(); 4];
        let mut len = 0;
        for i in 0..3 {
            let a = p[i];
            let b = p[(i + 1) % 3];
            if a.z >= 0.5 {
                clipped[len] = a;
                len += 1;
            }
            if (a.z >= 0.5) != (b.z >= 0.5) {
                let f = (0.5 - a.z) / (b.z - a.z);
                clipped[len] = Point::new(a.x + f * (b.x - a.x), a.y + f * (b.y - a.y), 0.5);
                len += 1;
            }
        }
        for i in 2..len {
            self.paint_face([clipped[0], clipped[i - 1], clipped[i]], ink);
        }
    }

    fn paint_face(&mut self, p: [Point; 3], ink: u8) {
        let [a, b, c] = p.map(Self::project);
        let edge = |a: (f32, f32), b: (f32, f32), x: f32, y: f32| {
            (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0)
        };
        let area = edge(a, b, c.0, c.1);
        if area.abs() < 0.001 {
            return;
        }
        let left = a.0.min(b.0).min(c.0).floor().max(0.) as usize;
        let right = a.0.max(b.0).max(c.0).ceil().clamp(0., GLYPH_WIDTH as f32) as usize;
        let top = a.1.min(b.1).min(c.1).floor().max(0.) as usize;
        let bottom = a.1.max(b.1).max(c.1).ceil().clamp(0., GLYPH_HEIGHT as f32) as usize;
        for y in top..bottom {
            for x in left..right {
                let (sx, sy) = (x as f32 + 0.5, y as f32 + 0.5);
                let u = edge(b, c, sx, sy) / area;
                let v = edge(c, a, sx, sy) / area;
                let w = 1. - u - v;
                if u < 0. || v < 0. || w < 0. {
                    continue;
                }
                let reciprocal = u / p[0].z + v / p[1].z + w / p[2].z;
                let i = y * GLYPH_WIDTH + x;
                if reciprocal >= 1. / RANGE && reciprocal > self.depth[i] {
                    self.depth[i] = reciprocal;
                    self.frame.pixels[i] = ink;
                }
            }
        }
    }

    fn quad(&mut self, c: [Point; 4], ink: u8) {
        self.triangle([c[0], c[1], c[2]], ink);
        self.triangle([c[0], c[2], c[3]], ink);
    }

    fn block(&mut self, x: f32, z: f32, w: f32, d: f32, h: f32, roof: bool, ink: u8) {
        let at = |u: f32, y: f32, v: f32| Point::new(x + u * w / 2., y, z + v * d / 2.);
        let bottom = [
            at(-1., 0., -1.),
            at(1., 0., -1.),
            at(1., 0., 1.),
            at(-1., 0., 1.),
        ];
        let top = bottom.map(|p| Point::new(p.x, h, p.z));
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.quad([bottom[i], bottom[j], top[j], top[i]], ink);
        }
        if roof {
            let near = at(0., h + 6., -1.);
            let far = at(0., h + 6., 1.);
            self.triangle([top[0], top[1], near], ink);
            self.triangle([top[2], top[3], far], ink);
            self.quad([top[0], near, far, top[3]], ink);
            self.quad([near, top[1], top[2], far], ink);
        } else {
            self.quad(top, ink);
        }
    }

    fn outline(&mut self, a: Point, b: Point, ink: u8) {
        let (mut a, mut b) = (self.view(a), self.view(b));
        if a.z < 0.5 && b.z < 0.5 {
            return;
        }
        if a.z < 0.5 {
            std::mem::swap(&mut a, &mut b);
        }
        if b.z < 0.5 {
            let f = (0.5 - a.z) / (b.z - a.z);
            b = Point::new(a.x + (b.x - a.x) * f, a.y + (b.y - a.y) * f, 0.5);
        }
        let (p, q) = (Self::project(a), Self::project(b));
        let count = (q.0 - p.0).abs().max((q.1 - p.1).abs()).ceil().max(1.) as usize;
        for i in 0..=count {
            let t = i as f32 / count as f32;
            let x = (p.0 + (q.0 - p.0) * t).floor() as isize;
            let y = (p.1 + (q.1 - p.1) * t).floor() as isize;
            if !(0..GLYPH_WIDTH as isize).contains(&x) || !(0..GLYPH_HEIGHT as isize).contains(&y) {
                continue;
            }
            let idx = y as usize * GLYPH_WIDTH + x as usize;
            let reciprocal = (1. - t) / a.z + t / b.z;
            // At a shared support/rim pixel the luminous rim is the top coat.
            // Interpolated depth at the pixel edges can differ slightly.
            let trim_joint =
                ink == RIM && self.frame.pixels[idx] == 2 && reciprocal * 1.02 >= self.depth[idx];
            if reciprocal >= 1. / RANGE && (reciprocal >= self.depth[idx] || trim_joint) {
                self.depth[idx] = reciprocal;
                self.frame.pixels[idx] = ink;
            }
        }
    }
}

impl GlyphFrame {
    /// Trees and buildings use ink 1. Check the travel horizon and the lower
    /// foreground so a distant roof behind a gate doesn't stop the player.
    pub fn scenery_ahead(&self) -> bool {
        let scenery = |y: usize| {
            self.pixels[y * GLYPH_WIDTH + 40..y * GLYPH_WIDTH + 56]
                .iter()
                .filter(|&&ink| ink == 1)
                .count()
        };
        scenery(20) + scenery(23) + scenery(26) >= 25 && scenery(46) >= 8
    }

    pub fn render(round: &Round) -> Self {
        let mut screen = Screen {
            frame: Self { pixels: [0; N] },
            depth: [0.; N],
            eye: round.p,
            yaw: round.yaw.sin_cos(),
        };
        for b in round.course.houses() {
            if round.p.ground_distance(b.x, b.z) <= RANGE + b.w.hypot(b.d) * 0.5 {
                screen.block(b.x, b.z, b.w, b.d, b.h, true, 1);
            }
        }
        for &(x, z) in round.course.trees() {
            if round.p.ground_distance(x, z) > RANGE + 9. {
                continue;
            }
            screen.block(x, z, 2., 2., 4., false, 1);
            let crown = [(-5.8, -5.8), (5.8, -5.8), (5.8, 5.8), (-5.8, 5.8)]
                .map(|(dx, dz)| Point::new(x + dx, 3.8, z + dz));
            screen.quad(crown, 1);
            for i in 0..4 {
                screen.triangle([crown[i], crown[(i + 1) % 4], Point::new(x, 15., z)], 1);
            }
        }
        for gate in round.gates_at(round.elapsed) {
            let center = gate.center;
            let distance = round
                .p
                .ground_distance(center.x, center.z)
                .hypot(round.p.y - center.y);
            if distance > RANGE {
                continue;
            }
            let lower = gate.carrier_hull(false);
            let upper = gate.carrier_hull(true);
            for i in 0..upper.len() {
                let j = (i + 1) % upper.len();
                screen.quad([lower[i], lower[j], upper[j], upper[i]], 2);
            }
            for i in 2..upper.len() {
                screen.triangle([upper[0], upper[i - 1], upper[i]], 2);
            }
            let outline = gate.outline();
            for (a, b) in gate.carrier_struts(&outline) {
                screen.outline(a, b, 2);
            }
            for (a, b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
                screen.outline(*a, *b, RIM);
            }
        }
        screen.frame
    }

    /// Only the cabinet's luminous stencil ink participates. The returned
    /// graphic has no screen position and no record of the object that drew it.
    pub fn features(&self) -> [i8; GLYPH_FEATURES] {
        let mut result = [0i8; GLYPH_FEATURES];
        let (mut left, mut top, mut right, mut bottom) = (GLYPH_WIDTH, GLYPH_HEIGHT, 0, 0);
        for (i, &v) in self.pixels.iter().enumerate() {
            if v != RIM {
                continue;
            }
            let (x, y) = (i % GLYPH_WIDTH, i / GLYPH_WIDTH);
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
        }
        if left > right {
            result[26] = 1;
            result[27] = 1;
            return result;
        }
        let (width, height) = (right - left + 1, bottom - top + 1);
        result[25] = i8::from(
            left == 0 || right + 1 == GLYPH_WIDTH || top == 0 || bottom + 1 == GLYPH_HEIGHT,
        );
        result[26] = i8::from(width < 5 || height < 5 || width * 5 < height || height * 5 < width);
        let mut bins = [0usize; 25];
        for y in top..=bottom {
            for x in left..=right {
                if self.pixels[y * GLYPH_WIDTH + x] == RIM {
                    let col = (x - left) * 5 / width;
                    let row = (y - top) * 5 / height;
                    bins[row * 5 + col] += 1;
                }
            }
        }
        // Length of an ink stroke relative to the size of its tile.
        for (i, count) in bins.into_iter().enumerate() {
            result[i] = (count * 40).div_ceil(width + height).min(4) as i8;
        }
        // Four-way paper fill: an intact outline encloses some untouched paper.
        // Work only on the fixed game stencil's bounding rectangle.
        let (w, h) = (width + 2, height + 2);
        let mut paper = vec![true; w * h];
        let mut free = w * h;
        for y in 0..height {
            for x in 0..width {
                if self.pixels[(top + y) * GLYPH_WIDTH + left + x] == RIM {
                    paper[(y + 1) * w + x + 1] = false;
                    free -= 1;
                }
            }
        }
        let mut todo = vec![0usize];
        paper[0] = false;
        let mut outside = 0;
        while let Some(i) = todo.pop() {
            outside += 1;
            let (x, y) = (i % w, i / w);
            let mut push = |n: usize| {
                if paper[n] {
                    paper[n] = false;
                    todo.push(n);
                }
            };
            if x > 0 {
                push(i - 1);
            }
            if x + 1 < w {
                push(i + 1);
            }
            if y > 0 {
                push(i - w);
            }
            if y + 1 < h {
                push(i + w);
            }
        }
        result[27] = i8::from(free - outside < 4);
        result
    }
}

/// Fixed comparison against drawings of three arcade glyphs. The baseline
/// reads exactly the same display as Forge and abstains on unreadable ink.
pub fn fixed_read(frame: &GlyphFrame) -> u8 {
    use std::sync::OnceLock;
    static TEMPLATES: OnceLock<Vec<(u8, [i8; GLYPH_FEATURES])>> = OnceLock::new();
    let features = frame.features();
    if features[25..].contains(&1) {
        return 3;
    }
    let templates = TEMPLATES.get_or_init(|| {
        let mut all = Vec::new();
        for class in 0..3 {
            let outline: Vec<(f32, f32)> = match class {
                0 => (0..32)
                    .map(|n| {
                        let (s, c) = (n as f32 * std::f32::consts::TAU / 32.).sin_cos();
                        (c, s)
                    })
                    .collect(),
                1 => vec![(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)],
                _ => vec![(-1., -1.), (1., -1.), (0., 1.)],
            };
            for rotation in 0..24 {
                let (s, c) = (rotation as f32 * std::f32::consts::TAU / 24.).sin_cos();
                for scale in [6., 11., 17.] {
                    let mut template = GlyphFrame { pixels: [0; N] };
                    let transform = |(x, y): (f32, f32)| {
                        (48. + scale * (c * x - s * y), 32. - scale * (s * x + c * y))
                    };
                    for (&a, &b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
                        let (a, b) = (transform(a), transform(b));
                        let steps =
                            (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.) as usize;
                        for t in 0..=steps {
                            let f = t as f32 / steps as f32;
                            let x = (a.0 + f * (b.0 - a.0)).floor() as usize;
                            let y = (a.1 + f * (b.1 - a.1)).floor() as usize;
                            template.pixels[y * GLYPH_WIDTH + x] = RIM;
                        }
                    }
                    all.push((class, template.features()));
                }
            }
        }
        all
    });
    templates
        .iter()
        .min_by_key(|(_, template)| {
            features[..25]
                .iter()
                .zip(&template[..25])
                .map(|(a, b)| (i32::from(*a) - i32::from(*b)).pow(2))
                .sum::<i32>()
        })
        .unwrap()
        .0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn displayed_cone_matches_the_raster_projection() {
        let half_angle = (GLYPH_FOV_DEGREES / 2.).to_radians();
        assert!((GLYPH_WIDTH as f32 / 2. / half_angle.tan() - FOCAL).abs() < 0.0001);
    }
    #[test]
    fn observer_reads_only_printed_rim_pixels() {
        let mut round = Round::for_gates(0);
        round.p = Point::new(120., 8.5, 112.);
        round.yaw = 0.;
        let picture = GlyphFrame::render(&round);
        assert!(picture.pixels.contains(&RIM));
        assert_eq!(fixed_read(&picture), 0);
        let mut recolored = picture.clone();
        for pixel in &mut recolored.pixels {
            if *pixel != RIM {
                *pixel = 2;
            }
        }
        assert_eq!(picture.features(), recolored.features());
        for yaw in [std::f32::consts::PI, std::f32::consts::FRAC_PI_2] {
            round.yaw = yaw;
            assert!(!GlyphFrame::render(&round).pixels.contains(&RIM));
        }
    }

    #[test]
    fn distant_gate_is_visible_up_to_the_extended_camera_range() {
        let mut round = Round::for_gates(0);
        let gate = round.gates_at(0.)[2].center;
        round.yaw = std::f32::consts::PI;
        round.p = Point::new(gate.x, gate.y, gate.z + 275.);
        assert!(GlyphFrame::render(&round).pixels.contains(&RIM));
        round.p.z = gate.z + 285.;
        assert!(!GlyphFrame::render(&round).pixels.contains(&RIM));
    }

    #[test]
    fn pond_park_tree_occludes_an_in_range_postcard() {
        let mut r = Round::for_gates(7);
        r.gate_layout = 1;
        let sign = r.gates_at(0.)[1].center;
        // One of Pond Park's printed trees sits between this station and the
        // broad side of the square. Looking the same way from past the tree
        // exposes the opening.
        r.p = Point::new(350.8166, 8.5, 330.12796);
        assert!(r.p.ground_distance(sign.x, sign.z) < 62.);
        r.yaw = (sign.x - r.p.x).atan2(sign.z - r.p.z);
        let blocked = GlyphFrame::render(&r);
        assert!(blocked.pixels.contains(&1));
        assert!(!blocked.pixels.contains(&RIM));
        let (s, c) = r.yaw.sin_cos();
        r.p.x += 18. * s;
        r.p.z += 18. * c;
        assert!(GlyphFrame::render(&r).pixels.contains(&RIM));
    }
}
