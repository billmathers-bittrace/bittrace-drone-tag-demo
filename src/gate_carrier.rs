//! Small arcade rovers. The simulation supplies the ground pose and the scored hoop.
use super::*;

const PAINT: [u32; 3] = [0x85d994, 0x9ae6a5, 0x75cd87];
const TOP: u32 = 0x193826;
const SIDE: u32 = 0x10241a;
pub(super) struct Carrier {
    base: Point,
    heading: (f32, f32),
    rim: Vec<Point>,
    struts: [(Point, Point); 2],
    top: [Point; 6],
    bottom: [Point; 6],
    paint: u32,
    ring_ink: u32,
}

impl Carrier {
    pub(super) fn new(gate: Gate, shape: usize, cleared: bool, requested: bool) -> Self {
        let base = gate.bot_center();
        let rim = gate.outline();
        let struts = gate.carrier_struts(&rim);
        Self {
            base,
            heading: gate.heading.sin_cos(),
            rim,
            struts,
            top: gate.carrier_hull(true),
            bottom: gate.carrier_hull(false),
            paint: PAINT[shape],
            ring_ink: if cleared {
                0x507665
            } else if requested {
                AMBER
            } else {
                RING
            },
        }
    }

    fn at(&self, x: f32, y: f32, z: f32) -> Point {
        let (s, c) = self.heading;
        Point::new(self.base.x + c * x + s * z, y, self.base.z - s * x + c * z)
    }

    pub(super) fn draw_solids(&self, scene: &mut Scene, cam: Camera) {
        // A low sloping shell, with the same dark faces and phosphor edges as the town.
        let bottom = &self.bottom;
        let top = &self.top;
        for i in 0..top.len() {
            let j = (i + 1) % top.len();
            quad(scene, cam, [bottom[i], bottom[j], top[j], top[i]], SIDE);
        }
        for i in 1..top.len() - 1 {
            face(scene, cam, [top[0], top[i], top[i + 1]], TOP);
        }
    }

    pub(super) fn draw_details(&self, scene: &mut Scene, cam: Camera, view: View) {
        let top = &self.top;
        let bottom = &self.bottom;
        for i in 0..top.len() {
            let j = (i + 1) % top.len();
            world_line(scene, cam, top[i], top[j], self.paint);
            world_line(scene, cam, bottom[i], bottom[j], MID);
            world_line(scene, cam, top[i], bottom[i], MID);
        }
        // The struts meet the sloped deck underneath and the true scored rim above.
        for (foot, tip) in self.struts {
            world_line(scene, cam, foot, tip, self.paint);
        }
        for (&a, &b) in self.rim.iter().zip(self.rim.iter().cycle().skip(1)) {
            world_line(scene, cam, a, b, self.ring_ink);
        }
        if view == View::Overview {
            self.overview_mark(scene, cam);
        }
    }

    // Draw a small oriented wedge at map scale and depth-test it like the world geometry.
    fn overview_mark(&self, scene: &mut Scene, cam: Camera) {
        let (cx, cy, z) = project(cam, cam.coordinates(self.at(0., 1.30, 0.)));
        let axis = |p: Point| {
            let (x, y, _) = project(cam, cam.coordinates(p));
            let len = (x - cx).hypot(y - cy);
            ((x - cx) / len, (y - cy) / len)
        };
        let (rx, ry) = axis(self.at(1., 1.30, 0.));
        let (fx, fy) = axis(self.at(0., 1.30, 1.));
        for (dx, dy, color) in [
            (-2., -1., self.paint),
            (-1., -1., self.paint),
            (0., -1., self.paint),
            (1., -1., self.paint),
            (2., -1., self.paint),
            (-1., 0., MID),
            (1., 0., MID),
            (0., 1., self.paint),
        ] {
            let x = (cx + rx * dx + fx * dy).round() as i32;
            let y = (cy + ry * dx + fy * dy).round() as i32;
            if (0..W as i32).contains(&x) && (0..VIEW).contains(&y) {
                let i = y as usize * W + x as usize;
                if z >= scene.depth[i] {
                    scene.pixels[i] = color;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_stay_on_rotating_rims_and_wedge_fits_the_body_footprint() {
        let round = Round::for_gates(PRACTICE_CARDS[3]);
        for tick in 0..120 {
            for (id, gate) in round.gates_at(tick as f32 * 0.25).into_iter().enumerate() {
                let bot = Carrier::new(gate, id, false, false);
                for (foot, mount) in bot.struts {
                    assert!(foot.y < mount.y);
                    assert!(mount.y >= 1.29 && mount.y < gate.center.y);
                    let touches =
                        bot.rim
                            .iter()
                            .zip(bot.rim.iter().cycle().skip(1))
                            .any(|(a, b)| {
                                let dx = b.x - a.x;
                                if dx.abs() < 0.0001 {
                                    return false;
                                }
                                let f = (mount.x - a.x) / dx;
                                (0.0..=1.0).contains(&f)
                                    && (a.y + f * (b.y - a.y) - mount.y).abs() < 0.001
                            });
                    assert!(touches, "shape {id} at tick {tick}");
                }
                for p in bot.top {
                    assert!(p.ground_distance(bot.base.x, bot.base.z) <= 2.2 && p.y <= 1.7);
                }
            }
        }
    }

    #[test]
    fn cleared_carrier_remains_visible_and_a_house_occludes_it() {
        let mut round = Round::for_gates(PRACTICE_CARDS[0]);
        let gate = round.gates_at(0.)[0];
        let bot = Carrier::new(gate, 0, true, false);
        round.p = Point::new(bot.base.x, 4., bot.base.z - 23.);
        round.yaw = 0.;
        let cam = Camera::new(&round, View::Forward);
        let mut pixels = vec![0; W * H];
        let mut depth = vec![0.; W * H];
        let mut scene = Scene {
            pixels: &mut pixels,
            depth: &mut depth,
        };
        bot.draw_solids(&mut scene, cam);
        bot.draw_details(&mut scene, cam, View::Forward);
        assert!(scene.pixels.contains(&bot.paint));
        assert!(scene.pixels.contains(&bot.ring_ink));
        scene.pixels.fill(0);
        scene.depth.fill(0.);
        solid_box(
            &mut scene,
            cam,
            Block {
                x: bot.base.x,
                z: bot.base.z - 11.,
                w: 16.,
                d: 3.,
                h: 14.,
            },
            false,
            false,
        );
        bot.draw_solids(&mut scene, cam);
        bot.draw_details(&mut scene, cam, View::Forward);
        assert!(!scene.pixels.contains(&bot.paint));
        assert!(!scene.pixels.contains(&bot.ring_ink));
    }
}
