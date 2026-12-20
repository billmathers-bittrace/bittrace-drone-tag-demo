use super::{Course, HOME, MAP, Phase, Point, Round};

pub const GATE_COUNT: usize = 3;
pub const GATE_ORDERS: [[usize; GATE_COUNT]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];
const HEIGHT: f32 = 8.5;
const SIZE: f32 = 5.;
const TURN: f32 = std::f32::consts::TAU;

#[derive(Clone, Copy)]
struct Patrol {
    width: f32,
    depth: f32,
    period: f32,
    spin: f32,
}

impl Patrol {
    fn new(course: Course, shape: usize) -> Self {
        let (width, depth, period, spin) = match course {
            Course::Field => (3., 1.5, 38., 0.),
            Course::Grove => (4.5, 2., 34., 0.),
            Course::Streets => (6., 2.6, 30., 34.),
            Course::Woods => (if shape == 2 { 9. } else { 7. }, 3., 27., 24.),
        };
        Self {
            width,
            depth,
            period: period + 2. * shape as f32,
            spin: if shape == 0 { 0. } else { spin },
        }
    }

    fn angle(self, time: f32) -> f32 {
        time * (TURN / self.period)
    }

    fn z_offset(self, time: f32) -> f32 {
        self.depth * (2. * self.angle(time)).sin()
    }

    fn gate(self, anchor: Point, shape: usize, time: f32) -> Gate {
        // A little figure eight. Its tangent gives the wheeled body a heading
        // even at the left/right turns; the raised hoop stays parallel to x/y.
        let angle = self.angle(time);
        let (sin, cos) = angle.sin_cos();
        let (double_sin, double_cos) = (2. * angle).sin_cos();
        Gate {
            center: Point::new(
                anchor.x + self.width * sin,
                anchor.y,
                anchor.z + self.depth * double_sin,
            ),
            shape,
            roll: if self.spin == 0. {
                0.
            } else {
                (time * TURN / self.spin) % TURN
            },
            heading: (self.width * cos).atan2(2. * self.depth * double_cos),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Gate {
    pub center: Point,
    /// Heading of the chassis, in radians from +z towards +x.
    pub heading: f32,
    shape: usize,
    roll: f32,
}
impl Gate {
    pub const NAMES: [&'static str; GATE_COUNT] = ["HALO", "SQUARE", "TRIANGLE"];
    pub const BOT_CONTACT_HEIGHT: f32 = 1.7 + crate::PLAYER_RADIUS;

    pub fn bot_center(self) -> Point {
        Point::new(self.center.x, 0., self.center.z)
    }

    fn deck_height(local_z: f32) -> f32 {
        1.34 - (local_z + 1.27) * 0.34
    }

    /// The same six-sided wedge is drawn in the cabinet and its small nose camera.
    pub fn carrier_hull(self, top: bool) -> [Point; 6] {
        let (s, c) = self.heading.sin_cos();
        [
            (-1.24, -1.27),
            (1.24, -1.27),
            (1.32, 0.35),
            (0.64, 1.66),
            (-0.64, 1.66),
            (-1.32, 0.35),
        ]
        .map(|(x, z)| {
            Point::new(
                self.center.x + c * x + s * z,
                if top { Self::deck_height(z) } else { 0.10 },
                self.center.z - s * x + c * z,
            )
        })
    }

    /// Each mast ends on the lower edge of the upright or rotating aperture.
    pub fn carrier_struts(self, rim: &[Point]) -> [(Point, Point); 2] {
        [-0.48, 0.48].map(|offset| {
            let x = self.center.x + offset;
            let y = rim
                .iter()
                .zip(rim.iter().cycle().skip(1))
                .filter_map(|(a, b)| {
                    if a.x == b.x || x < a.x.min(b.x) || x > a.x.max(b.x) {
                        return None;
                    }
                    Some(a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x))
                })
                .reduce(f32::min)
                .expect("mast lies inside the hoop footprint");
            let foot_y = Self::deck_height(offset * self.heading.sin());
            (
                Point::new(x, foot_y, self.center.z),
                Point::new(x, y, self.center.z),
            )
        })
    }

    pub fn contacts_bot(self, player: Point) -> bool {
        player.y <= Self::BOT_CONTACT_HEIGHT
            && player.ground_distance(self.center.x, self.center.z) < 2.2 + crate::PLAYER_RADIUS
    }

    fn offsets(self) -> Vec<(f32, f32)> {
        match self.shape {
            0 => (0..32)
                .map(|i| {
                    let (sin, cos) = (i as f32 * std::f32::consts::TAU / 32.).sin_cos();
                    (cos * SIZE, sin * SIZE)
                })
                .collect(),
            1 => vec![(-SIZE, -SIZE), (SIZE, -SIZE), (SIZE, SIZE), (-SIZE, SIZE)],
            _ => vec![(-SIZE, -SIZE), (SIZE, -SIZE), (0., SIZE)],
        }
    }

    pub fn outline(self) -> Vec<Point> {
        self.offsets()
            .into_iter()
            .map(|(x, y)| {
                let (sin, cos) = self.roll.sin_cos();
                Point::new(
                    self.center.x + cos * x - sin * y,
                    self.center.y + sin * x + cos * y,
                    self.center.z,
                )
            })
            .collect()
    }

    fn inside(self, x: f32, y: f32) -> bool {
        let (sin, cos) = self.roll.sin_cos();
        let (x, y) = (cos * x + sin * y, -sin * x + cos * y);
        match self.shape {
            0 => x * x + y * y < SIZE * SIZE,
            1 => x.abs() < SIZE && y.abs() < SIZE,
            _ => y > -SIZE && x.abs() < (SIZE - y) * 0.5,
        }
    }
}

impl Round {
    pub fn gate_landmarks(&self) -> [Point; GATE_COUNT] {
        std::array::from_fn(|shape| self.gate_anchor(shape))
    }

    fn gate_anchor(&self, shape: usize) -> Point {
        let anchors = match self.course {
            Course::Field => [(120., 142.), (205., 218.), (305., 300.)],
            Course::Grove => [(180., 161.), (290., 294.), (501., 410.)],
            Course::Streets => [(142., 160.), (445., 176.), (275., 318.)],
            Course::Woods => [(168., 174.), (452., 305.), (473., 571.)],
        };
        let (x, z) = anchors[shape];
        if self.gate_layout == 0 {
            return Point::new(x, HEIGHT, z);
        }
        let span = match self.course {
            Course::Field => 13.,
            Course::Grove => 20.,
            Course::Streets => 28.,
            Course::Woods => 35.,
        };
        let patrol = Patrol::new(self.course, shape);
        let extent = if patrol.spin == 0. {
            SIZE
        } else {
            SIZE * std::f32::consts::SQRT_2
        };
        let mut seed = self.gate_layout ^ ((shape as u32 + 1).wrapping_mul(0x9e3779b9));
        let mut pick = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f32 / u32::MAX as f32 * 2. - 1.
        };
        // Search only near each landmark's own area. Layout never changes in flight.
        for _ in 0..96 {
            let (dx, dz) = (pick() * span, pick() * span);
            if dx.hypot(dz) < span * 0.45 {
                continue;
            }
            let q = Point::new(x + dx, HEIGHT, z + dz);
            if q.x < 20. + patrol.width
                || q.x > MAP - 20. - patrol.width
                || q.z < 20. + patrol.depth
                || q.z > MAP - 20. - patrol.depth
                || q.ground_distance(HOME.0, HOME.1) < 45.
            {
                continue;
            }
            if self.course.houses().iter().any(|b| {
                (b.x - q.x).abs() <= b.w * 0.5 + extent + 3. + patrol.width
                    && (b.z - q.z).abs() <= b.d * 0.5 + 5. + patrol.depth
            }) {
                continue;
            }
            if self.course.trees().iter().any(|&(tx, tz)| {
                let dx = ((tx - q.x).abs() - patrol.width).max(0.);
                let dz = ((tz - q.z).abs() - patrol.depth).max(0.);
                dx.hypot(dz) < extent + 6.
            }) {
                continue;
            }
            return q;
        }
        Point::new(x, HEIGHT, z)
    }
    pub fn gates_at(&self, elapsed: f32) -> [Gate; GATE_COUNT] {
        std::array::from_fn(|shape| {
            Patrol::new(self.course, shape).gate(self.gate_anchor(shape), shape, elapsed)
        })
    }
    pub(super) fn check_gate(&mut self, before: Point, previous_time: f32) {
        let Some(&shape) = self.gate_sequence().get(self.cleared) else {
            return;
        };
        let dz = self.p.z - before.z;
        if dz == 0. {
            return;
        }
        let patrol = Patrol::new(self.course, shape);
        let anchor = self.gate_anchor(shape);
        if before.z.min(self.p.z) > anchor.z + patrol.depth
            || before.z.max(self.p.z) < anchor.z - patrol.depth
        {
            return;
        }
        // Require the player to cross in its own direction of travel. A hoop
        // sweeping past a parked player (or overtaking one) earns no points.
        let dt = self.elapsed - previous_time;
        let side = |fraction: f32| {
            let player_z = before.z + dz * fraction;
            (player_z - (anchor.z + patrol.z_offset(previous_time + fraction * dt))) * dz.signum()
        };
        if side(0.) >= 0. || side(1.) < 0. {
            return;
        }
        let (mut lo, mut hi) = (0., 1.);
        // Evaluate the actual patrol curve, including its z motion, at contact.
        for _ in 0..16 {
            let mid = (lo + hi) * 0.5;
            if side(mid) < 0. {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let fraction = hi;
        let crossing_time = previous_time + fraction * dt;
        let gate = patrol.gate(anchor, shape, crossing_time);
        let x = before.x + fraction * (self.p.x - before.x) - gate.center.x;
        let y = before.y + fraction * (self.p.y - before.y) - gate.center.y;
        if gate.inside(x, y) {
            self.cleared += 1;
            if self.cleared == GATE_COUNT {
                self.split = Some(crossing_time);
                self.phase = Phase::Return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Input, PRACTICE_CARDS, STEP};

    #[test]
    fn wrong_order_and_missing_the_aperture_do_not_score() {
        let mut r = Round::for_gates(0);
        r.start();
        let [halo, square, triangle] = r.gates_at(0.);
        for g in [square, triangle] {
            r.p = Point::new(g.center.x, HEIGHT, g.center.z + 1.);
            r.check_gate(Point::new(g.center.x, HEIGHT, g.center.z - 1.), 0.);
        }
        r.p = Point::new(halo.center.x, HEIGHT + 6., halo.center.z + 1.);
        r.check_gate(
            Point::new(halo.center.x, HEIGHT + 6., halo.center.z - 1.),
            0.,
        );
        assert_eq!(r.score(), 0);
        assert!(!triangle.inside(4., 4.));
        assert!(square.inside(4., 4.));
        assert!(!halo.inside(4., 4.));
    }

    #[test]
    fn ordered_crossings_score_then_require_safe_return() {
        let mut r = Round::for_gates(0);
        r.start();
        for g in r.gates_at(0.) {
            r.p = Point::new(g.center.x, HEIGHT, g.center.z + 1.);
            r.check_gate(Point::new(g.center.x, HEIGHT, g.center.z - 1.), 0.);
        }
        assert_eq!(r.phase, Phase::Return);
        assert_eq!(r.score(), 300);
        assert!(r.finish_time().is_none());
        // Merely returning above the pad does not end the game.
        r.p = Point::new(HOME.0, HEIGHT, HOME.1);
        r.step(Input::default(), STEP);
        assert_eq!(r.phase, Phase::Return);
        assert!(r.finish_time().is_none());
        r.p = Point::new(HOME.0, 0.01, HOME.1);
        r.v.y = -2.;
        r.step(
            Input {
                brake: true,
                lift: -1.,
                ..Input::default()
            },
            STEP,
        );
        assert_eq!(r.phase, Phase::Won);
        assert!(r.score() >= 500);
    }

    #[test]
    fn every_shuffled_order_requires_its_own_next_gate() {
        for (index, sequence) in GATE_ORDERS.into_iter().enumerate() {
            let mut r = Round::for_gates(23).with_gate_order(index);
            r.start();
            let cross = |r: &mut Round, shape: usize| {
                let g = r.gates_at(0.)[shape];
                r.p = Point::new(g.center.x, HEIGHT, g.center.z + 1.);
                r.check_gate(Point::new(g.center.x, HEIGHT, g.center.z - 1.), 0.);
            };
            cross(&mut r, sequence[1]);
            assert_eq!(r.cleared, 0);
            for (cleared, shape) in sequence.into_iter().enumerate() {
                cross(&mut r, shape);
                assert_eq!(r.cleared, cleared + 1);
            }
            assert_eq!(r.phase, Phase::Return);
        }
    }

    #[test]
    fn landmark_ring_motion_clears_scenery_on_all_four_courses() {
        for card in PRACTICE_CARDS {
            let r = Round::for_gates(card);
            for k in 0..GATE_COUNT {
                let a = r.gates_at(0.)[k].center;
                let b = r.gates_at(3.)[k].center;
                assert_eq!(a, r.gate_landmarks()[k]);
                assert_ne!(a.x, b.x);
                assert_ne!(a.z, b.z);
                let patrol = Patrol::new(r.course, k);
                let g = r.gates_at(3.)[k];
                let next = r.gates_at(3.01)[k];
                let tangent = (next.center.x - g.center.x).atan2(next.center.z - g.center.z);
                assert!((g.heading - tangent).cos() > 0.999);
                assert!(
                    a.ground_distance(
                        r.gates_at(patrol.period)[k].center.x,
                        r.gates_at(patrol.period)[k].center.z
                    ) < 0.001
                );
            }
            for t in 0..300 {
                for g in r.gates_at(t as f32) {
                    assert!(r.course.houses().iter().all(|b| {
                        (b.x - g.center.x).abs() > b.w * 0.5 + SIZE + 2.
                            || (b.z - g.center.z).abs() > b.d * 0.5 + 2.
                    }));
                    assert!(
                        r.course
                            .trees()
                            .iter()
                            .all(|&(x, z)| g.center.ground_distance(x, z) > SIZE + 5.)
                    );
                }
            }
        }
    }
    #[test]
    fn woodland_triangle_requires_actual_aperture_at_crossing() {
        let mut r = Round::for_gates(61);
        r.start();
        r.cleared = 2;
        r.elapsed = 3.;
        let a = r.gate_landmarks()[2];
        let g = r.gates_at(3.)[2];
        r.p = Point::new(a.x, a.y, g.center.z + 1.);
        r.check_gate(Point::new(a.x, a.y, g.center.z - 1.), 3.);
        assert_eq!(r.cleared, 2);
        r.p = Point::new(g.center.x, a.y, g.center.z + 1.);
        r.check_gate(Point::new(g.center.x, a.y, g.center.z - 1.), 3.);
        assert_eq!(r.phase, Phase::Return);
    }
    #[test]
    fn spinning_square_scores_at_the_crossing_pose_not_the_end_pose() {
        let mut r = Round::for_gates(23);
        r.start();
        r.cleared = 1;
        let a = r.gate_landmarks()[1];
        // With the square unrotated, (6, 0) would miss. At 45 degrees it fits.
        let t = 34. / 8.;
        let at_crossing = r.gates_at(t)[1];
        let x = at_crossing.center.x + 6.8;
        r.elapsed = t + 1.5;
        let end_pose = r.gates_at(r.elapsed)[1];
        assert!(!end_pose.inside(x - end_pose.center.x, 0.));
        r.p = Point::new(x, a.y, at_crossing.center.z + 8.);
        r.check_gate(Point::new(x, a.y, at_crossing.center.z - 8.), t - 1.5);
        assert_eq!(r.cleared, 2);
    }

    #[test]
    fn moving_opening_scores_a_crossing_but_cannot_collect_a_parked_player() {
        let mut r = Round::for_gates(0);
        r.start();
        let a = r.gates_at(0.)[0].center;
        r.elapsed = 0.05;
        let b = r.gates_at(r.elapsed)[0].center;
        let travel = b.z - a.z;
        assert!(travel > 0.);
        let before = Point::new(a.x, a.y, a.z + 0.6 * travel);
        r.p = before;
        r.check_gate(before, 0.);
        assert_eq!(r.cleared, 0);
        r.p.z += 0.1 * travel; // The carrier overtakes the drone.
        r.check_gate(before, 0.);
        assert_eq!(r.cleared, 0);
        r.p.z = a.z + 0.3 * travel;
        r.check_gate(before, 0.);
        assert_eq!(r.cleared, 1); // They passed each other during this tick.
    }

    #[test]
    fn carrier_contact_moves_with_the_chassis_and_leaves_the_opening_clear() {
        let r = Round::for_gates(61);
        let g = r.gates_at(6.)[2];
        let parked = r.gates_at(0.)[2].bot_center();
        assert!(g.contacts_bot(g.bot_center()));
        assert!(!g.contacts_bot(g.center));
        assert!(!g.contacts_bot(parked));
    }

    #[test]
    fn battery_expiry_beats_touchdown_and_incomplete_run_cannot_win() {
        let mut r = Round::for_gates(61);
        r.start();
        r.p = Point::new(HOME.0, 0.01, HOME.1);
        r.v.y = -2.;
        r.step(
            Input {
                brake: true,
                lift: -1.,
                ..Input::default()
            },
            STEP,
        );
        assert_eq!(r.phase, Phase::Search);
        assert!(r.finish_time().is_none());
        r.cleared = 3;
        r.phase = Phase::Return;
        r.battery = STEP * 0.5;
        r.p = Point::new(HOME.0, 0.01, HOME.1);
        r.v.y = -2.;
        r.step(
            Input {
                brake: true,
                lift: -1.,
                ..Input::default()
            },
            STEP,
        );
        assert_eq!(r.phase, Phase::Battery);
        assert!(r.finish_time().is_none());
    }
    #[test]
    fn fresh_layouts_vary_but_are_stable_and_clear() {
        for card in PRACTICE_CARDS {
            let mut r = Round::for_gates(card);
            let original = r.gate_landmarks();
            for layout in 1..64 {
                r.gate_layout = layout;
                let locations = r.gate_landmarks();
                assert_ne!(locations, original);
                for t in [0., 3., 9.] {
                    r.elapsed = t;
                    assert_eq!(r.gate_landmarks(), locations);
                    for g in r.gates_at(t) {
                        assert!(
                            r.course
                                .houses()
                                .iter()
                                .all(|b| (b.x - g.center.x).abs() > b.w * 0.5 + SIZE + 2.
                                    || (b.z - g.center.z).abs() > b.d * 0.5 + 2.)
                        );
                        assert!(
                            r.course
                                .trees()
                                .iter()
                                .all(|&(x, z)| g.center.ground_distance(x, z) > SIZE + 5.)
                        );
                    }
                }
            }
        }
    }
}
