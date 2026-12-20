//! Deliberately arcade-style movement expressed in game units.
pub const MAP: f32 = 620.0;
pub const HOME: (f32, f32) = (64.0, 65.0);
pub const BUDGET: f32 = 300.0;
pub const PARK: (f32, f32) = (445.0, 423.0);
pub const PARK_LOOP: (f32, f32) = (78.0, 65.0);
pub const HUB_RADIUS: f32 = 16.0;
/// Player margin used for building and carrier contact.
pub const PLAYER_RADIUS: f32 = 1.4;
const TIME_TARGET: f32 = 150.0;
mod gates;
pub mod board_obstacles;
pub mod board_routes;
pub mod glyph_camera;
pub use gates::{GATE_COUNT, GATE_ORDERS, Gate};
pub const STEP: f32 = 1. / 120.;
pub const PRACTICE_CARDS: [u32; 4] = [0, 7, 23, 61];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Course {
    Field,
    Grove,
    Streets,
    #[default]
    Woods,
}
impl Course {
    pub fn for_card(card: u32) -> Self {
        match card {
            0 => Self::Field,
            7 => Self::Grove,
            23 => Self::Streets,
            _ => Self::Woods,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Field => "01 OPEN FIELD",
            Self::Grove => "02 POND PARK",
            Self::Streets => "03 EAST STREETS",
            Self::Woods => "04 WOODLAND DISTRICT",
        }
    }
    pub fn houses(self) -> &'static [Block] {
        match self {
            Self::Field => &[],
            Self::Grove => &HOUSES[..2],
            Self::Streets | Self::Woods => &HOUSES,
        }
    }
    pub fn trees(self) -> &'static [(f32, f32)] {
        match self {
            Self::Field => &TREES[0..3],
            Self::Grove => &TREES[..16],
            Self::Streets => &TREES[..10],
            Self::Woods => TREES,
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Point {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn ground_distance(self, x: f32, z: f32) -> f32 {
        (self.x - x).hypot(self.z - z)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub d: f32,
    pub h: f32,
}
pub const HOUSES: [Block; 12] = [
    Block {
        x: 150.,
        z: 105.,
        w: 32.,
        d: 39.,
        h: 22.,
    },
    Block {
        x: 265.,
        z: 105.,
        w: 40.,
        d: 35.,
        h: 27.,
    },
    Block {
        x: 380.,
        z: 105.,
        w: 42.,
        d: 32.,
        h: 31.,
    },
    Block {
        x: 520.,
        z: 105.,
        w: 45.,
        d: 39.,
        h: 24.,
    },
    Block {
        x: 105.,
        z: 236.,
        w: 34.,
        d: 42.,
        h: 22.,
    },
    Block {
        x: 242.,
        z: 235.,
        w: 40.,
        d: 43.,
        h: 31.,
    },
    Block {
        x: 380.,
        z: 235.,
        w: 34.,
        d: 47.,
        h: 28.,
    },
    Block {
        x: 525.,
        z: 230.,
        w: 46.,
        d: 37.,
        h: 29.,
    },
    Block {
        x: 104.,
        z: 380.,
        w: 39.,
        d: 51.,
        h: 35.,
    },
    Block {
        x: 230.,
        z: 383.,
        w: 44.,
        d: 43.,
        h: 27.,
    },
    Block {
        x: 120.,
        z: 530.,
        w: 48.,
        d: 34.,
        h: 24.,
    },
    Block {
        x: 249.,
        z: 523.,
        w: 47.,
        d: 41.,
        h: 32.,
    },
];
pub const TREES: &[(f32, f32)] = &[
    (199., 100.),
    (313., 104.),
    (437., 112.),
    (581., 117.),
    (60., 238.),
    (193., 239.),
    (325., 236.),
    (458., 232.),
    (344., 327.),
    (545., 335.),
    (551., 508.),
    (435., 526.),
    (341., 510.),
    (155., 422.),
    (285., 419.),
    (181., 522.),
    (405., 450.),
    (447., 450.),
    (468., 450.),
    (489., 450.),
    (404., 469.),
    (425., 469.),
    (446., 469.),
    (488., 469.),
    (530., 469.),
    (361., 488.),
    (445., 488.),
    (466., 488.),
    (529., 488.),
    (381., 507.),
    (402., 507.),
    (507., 507.),
    (359., 526.),
    (380., 526.),
    (401., 526.),
    (464., 526.),
    (485., 526.),
    (506., 526.),
    (363., 545.),
    (384., 545.),
    (405., 545.),
    (447., 545.),
    (468., 545.),
    (489., 545.),
    (531., 545.),
];
/// Scenic loop for the little arcade rover; each value is the arrival time.
/// Equal positions at successive times make it stop for a while.
const ROVER_LAP: &[(f32, f32, f32)] = &[
    (0., 575., 298.),
    (19., 570., 398.),
    (33., 520., 450.),
    (45., 488., 496.),
    (55., 451., 514.),
    (68., 451., 514.),
    (80., 399., 484.),
    (88., 372., 457.),
    (105., 364., 375.),
    (119., 406., 321.),
    (136., 500., 302.),
    (147., 500., 302.),
    (160., 575., 298.),
];
const LAP_SECONDS: f32 = 160.;
#[derive(Default, Clone, Copy)]
pub struct Input {
    pub drive: f32,
    pub slide: f32,
    pub lift: f32,
    pub turn: f32,
    pub brake: bool,
}
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum Phase {
    Ready,
    Search,
    Return,
    Won,
    Battery,
    Crash,
}
pub struct Round {
    pub p: Point,
    pub v: Point,
    pub yaw: f32,
    pub turn_rate: f32,
    pub bank: f32,
    pub move_push: (f32, f32),
    pub card: u32,
    pub course: Course,
    pub elapsed: f32,
    pub battery: f32,
    pub phase: Phase,
    pub split: Option<f32>,
    pub gate_run: bool,
    pub cleared: usize,
    pub gate_order: usize,
    pub gate_layout: u32,
}
impl Default for Round {
    fn default() -> Self {
        Self {
            p: Point::new(HOME.0, 0., HOME.1),
            v: Point::default(),
            yaw: 0.75,
            turn_rate: 0.,
            bank: 0.,
            move_push: (0., 0.),
            card: 0,
            course: Course::default(),
            elapsed: 0.,
            battery: BUDGET,
            phase: Phase::Ready,
            split: None,
            gate_run: false,
            cleared: 0,
            gate_order: 0,
            gate_layout: 0,
        }
    }
}
impl Round {
    pub fn for_card(card: u32) -> Self {
        Self {
            card,
            course: Course::for_card(card),
            ..Self::default()
        }
    }
    pub fn for_gates(card: u32) -> Self {
        Self {
            gate_run: true,
            ..Self::for_card(card)
        }
    }
    pub fn with_gate_order(mut self, index: usize) -> Self {
        self.gate_order = index % GATE_ORDERS.len();
        self
    }
    pub fn gate_order(&self) -> usize {
        self.gate_order % GATE_ORDERS.len()
    }
    pub fn gate_sequence(&self) -> [usize; GATE_COUNT] {
        GATE_ORDERS[self.gate_order()]
    }
    pub fn start(&mut self) {
        if self.phase == Phase::Ready {
            self.phase = Phase::Search;
        }
    }
    pub fn rover(&self) -> Point {
        let offset = (self.card.wrapping_mul(37) % 160) as f32;
        let t = (self.elapsed + offset).rem_euclid(LAP_SECONDS);
        if self.course == Course::Field {
            return Point::new(
                435. + 42. * (t * std::f32::consts::TAU / LAP_SECONDS).sin(),
                0.,
                366.,
            );
        }
        for pair in ROVER_LAP.windows(2) {
            let [(t0, x0, z0), (t1, x1, z1)] = [pair[0], pair[1]];
            if t < t1 {
                let w = (t - t0) / (t1 - t0);
                return Point::new(x0 + (x1 - x0) * w, 0., z0 + (z1 - z0) * w);
            }
        }
        Point::new(ROVER_LAP[0].1, 0., ROVER_LAP[0].2)
    }
    // The optional Gate Run has a progressively rougher upper board.
    fn upper_air(&self) -> f32 {
        if self.gate_run {
            (self.p.y / 85.).clamp(0., 1.)
        } else {
            0.
        }
    }
    // Smooth arcade pulses, not a physical wind or aircraft model.
    pub fn gust(&self) -> Point {
        let t = self.elapsed + (self.card % 997) as f32 * 1.37;
        let height = if self.gate_run {
            0.8 + 1.7 * self.upper_air()
        } else {
            1.
        };
        let pulse = height * (0.5 + 0.5 * (0.73 * t).sin()).powi(3);
        Point::new(
            pulse * (2.8 * (1.43 * t).sin() + 0.7 * (2.69 * t).sin()),
            pulse * (1.55 * (1.91 * t).sin()),
            pulse * (2.4 * (1.17 * t).sin() + 0.65 * (3.01 * t).cos()),
        )
    }
    fn steady_breeze(&self) -> (f32, f32) {
        let t = self.elapsed + (self.card % 997) as f32 * 1.37;
        let height = if self.gate_run {
            0.85 + 0.9 * self.upper_air()
        } else {
            1.
        };
        (
            height * (1.8 + 1.5 * (t * 0.18 + self.p.z * 0.008).sin()),
            height * 0.7 * (t * 0.31).cos(),
        )
    }
    pub fn wind(&self) -> (f32, f32) {
        let (x, z) = self.steady_breeze();
        let g = self.gust();
        (x + g.x, z + g.z)
    }
    pub fn finish_time(&self) -> Option<f32> {
        (self.phase == Phase::Won).then_some(self.elapsed)
    }
    pub fn score(&self) -> u32 {
        if self.gate_run {
            let points = 100 * self.cleared as u32;
            if self.phase == Phase::Won {
                return points
                    + 200
                    + (300. * (1. - self.elapsed / BUDGET).clamp(0., 1.)).round() as u32;
            }
            return points;
        }
        if self.phase != Phase::Won {
            return 0;
        }
        (700. * (self.battery / BUDGET).clamp(0., 1.)
            + 300. * (1. - self.elapsed / TIME_TARGET).clamp(0., 1.))
        .round() as u32
    }
    pub fn step(&mut self, i: Input, dt: f32) {
        if !matches!(self.phase, Phase::Search | Phase::Return) {
            return;
        }
        let dt = dt.clamp(0., 0.05);
        let before = self.p;
        let previous_time = self.elapsed;
        self.elapsed += dt;
        let upper_air_cost = 0.18 * ((self.upper_air() - 0.30) / 0.70).clamp(0., 1.);
        self.battery = (self.battery
            - dt * (1.
                + upper_air_cost
                + 0.19 * i.drive.hypot(i.slide).min(1.)
                + 0.12 * i.lift.max(0.)))
        .max(0.);
        if self.battery == 0. {
            self.phase = Phase::Battery;
            return;
        }
        self.turn_rate += (i.turn * 1.55 - self.turn_rate) * (dt / 0.09).min(1.);
        self.yaw = (self.yaw + self.turn_rate * dt).rem_euclid(std::f32::consts::TAU);
        // Hold on the launch pad until the player asks to climb.
        if self.phase == Phase::Search
            && self.p.y == 0.
            && i.lift <= 0.
            && self.p.ground_distance(HOME.0, HOME.1) < HUB_RADIUS
        {
            self.v = Point::default();
            self.bank = 0.;
            self.move_push = (0., 0.);
            return;
        }
        let (s, c) = self.yaw.sin_cos();
        let (wx, wz) = self.steady_breeze();
        let bump = self.gust();
        // Bank the virtual cockpit with the push, then ease back to level.
        let target = (0.028 * (c * bump.x - s * bump.z)).clamp(-0.11, 0.11);
        self.bank += (target - self.bank) * (6. * dt).min(1.);
        // One input budget in every direction. The brake overrides movement keys.
        let gain = if i.brake {
            0.
        } else {
            1. / i.drive.hypot(i.slide).max(1.)
        };
        let drag = if i.brake {
            7.
        } else if i.drive == 0. && i.slide == 0. {
            0.62
        } else {
            1.12
        };
        // Arcade input easing: light ramp-in and coast, immediate brake.
        if i.brake {
            self.move_push = (0., 0.);
        } else {
            let ease = (dt / 0.16).min(1.);
            self.move_push.0 += (gain * (s * i.drive + c * i.slide) - self.move_push.0) * ease;
            self.move_push.1 += (gain * (c * i.drive - s * i.slide) - self.move_push.1) * ease;
        }
        self.v.x += (21. * self.move_push.0 + wx + bump.x - drag * self.v.x) * dt;
        self.v.z += (21. * self.move_push.1 + wz + bump.z - drag * self.v.z) * dt;
        let lift_drag = if i.lift == 0. { 2.6 } else { 3.1 };
        self.v.y += (12. * i.lift + bump.y - lift_drag * self.v.y) * dt;
        self.p.x += self.v.x * dt;
        self.p.z += self.v.z * dt;
        self.p.y = (self.p.y + self.v.y * dt).min(85.);
        if self.p.x < 0.
            || self.p.x > MAP
            || self.p.z < 0.
            || self.p.z > MAP
            || self.course.houses().iter().any(|b| {
                ((self.p.x - b.x).abs() < b.w * 0.5 + PLAYER_RADIUS)
                    && ((self.p.z - b.z).abs() < b.d * 0.5 + PLAYER_RADIUS)
                    && self.p.y < b.h + 6.
            })
            || self
                .course
                .trees()
                .iter()
                .any(|&(x, z)| self.p.y < 15. && self.p.ground_distance(x, z) < 5.)
            || (self.gate_run
                && self.p.y <= Gate::BOT_CONTACT_HEIGHT
                && self
                    .gates_at(self.elapsed)
                    .iter()
                    .any(|gate| gate.contacts_bot(self.p)))
        {
            self.phase = Phase::Crash;
            return;
        }
        if self.p.y <= 0. {
            let on_pad = self.p.ground_distance(HOME.0, HOME.1) < HUB_RADIUS;
            if on_pad && self.v.x.hypot(self.v.z) < 3.2 && self.v.y.abs() < 4. {
                self.p.y = 0.;
                self.bank = 0.;
                self.move_push = (0., 0.);
                self.v = Point::default();
                if self.phase == Phase::Return {
                    self.phase = Phase::Won;
                }
            } else {
                self.phase = Phase::Crash;
            }
            return;
        }
        if self.gate_run {
            if self.phase == Phase::Search {
                self.check_gate(before, previous_time);
            }
            return;
        }
        let r = self.rover();
        if self.phase == Phase::Search
            && self.p.ground_distance(r.x, r.z) < 8.
            && (self.p.y - 8.).abs() < 3.5
        {
            self.split = Some(self.elapsed);
            self.phase = Phase::Return;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn higher_gate_flight_has_stronger_gusts_and_battery_cost() {
        let mut low = Round::for_gates(0);
        let mut high = Round::for_gates(0);
        low.p = Point::new(160., 10., 180.);
        high.p = Point::new(160., 75., 180.);
        low.elapsed = 1.4;
        high.elapsed = low.elapsed;
        let magnitude = |r: &Round| {
            let g = r.gust();
            g.x.hypot(g.y).hypot(g.z)
        };
        assert!(magnitude(&high) > 2. * magnitude(&low));
        let (x, z) = low.wind();
        let (hx, hz) = high.wind();
        assert!(hx.hypot(hz) > x.hypot(z));
        low.start();
        high.start();
        low.step(Input::default(), STEP);
        high.step(Input::default(), STEP);
        assert!(high.battery < low.battery);
        assert!(high.v.y.abs() > low.v.y.abs());
    }

    #[test]
    fn keyboard_motion_builds_coasts_and_brakes() {
        let mut r = Round {
            p: Point::new(100., 25., 100.),
            ..Round::default()
        };
        r.start();
        let forward = Input {
            drive: 1.,
            ..Input::default()
        };
        r.step(forward, STEP);
        let first = r.move_push.0.hypot(r.move_push.1);
        assert!(first > 0. && first < 0.1);
        for _ in 0..60 {
            r.step(forward, STEP);
        }
        let full = r.move_push.0.hypot(r.move_push.1);
        assert!(full > 0.9);
        let before = r.p;
        r.step(Input::default(), STEP);
        let coast = r.move_push.0.hypot(r.move_push.1);
        assert!(coast > 0. && coast < full);
        assert!(r.p.ground_distance(before.x, before.z) > 0.);
        let speed = r.v.x.hypot(r.v.z);
        r.step(
            Input {
                drive: 1.,
                brake: true,
                ..Input::default()
            },
            STEP,
        );
        assert_eq!(r.move_push, (0., 0.));
        assert!(r.v.x.hypot(r.v.z) < speed);
    }

    #[test]
    fn neutral_coasts_and_opposite_input_slows_it_sooner() {
        let start = || {
            let mut r = Round {
                p: Point::new(100., 25., 100.),
                yaw: 0.,
                ..Round::default()
            };
            r.start();
            for _ in 0..240 {
                r.step(
                    Input {
                        drive: 1.,
                        ..Input::default()
                    },
                    STEP,
                );
            }
            r
        };
        let mut coast = start();
        let mut reverse = start();
        let z = coast.p.z;
        for _ in 0..60 {
            coast.step(Input::default(), STEP);
            reverse.step(
                Input {
                    drive: -1.,
                    ..Input::default()
                },
                STEP,
            );
        }
        assert!(coast.p.z - z > 6.);
        assert!(reverse.p.z < coast.p.z);
        assert!(reverse.v.z < coast.v.z);
    }

    #[test]
    fn courses_change_actual_collisions_and_timer_only_counts_wins() {
        let counts: Vec<_> = PRACTICE_CARDS
            .iter()
            .map(|&c| {
                let course = Course::for_card(c);
                (course.houses().len(), course.trees().len())
            })
            .collect();
        assert_eq!(counts[0], (0, 3));
        assert_ne!(counts[1], counts[2]);
        assert!(counts[3].1 > counts[1].1);
        for (card, expected) in [(0, Phase::Search), (61, Phase::Crash)] {
            let mut round = Round::for_card(card);
            round.start();
            round.p = Point::new(HOUSES[0].x, 7., HOUSES[0].z);
            round.step(Input::default(), STEP);
            assert_eq!(round.phase, expected);
            assert_eq!(round.finish_time(), None);
            round.phase = Phase::Won;
            assert_eq!(round.finish_time(), Some(round.elapsed));
        }
    }
    #[test]
    fn practice_cards_repeat_and_offer_different_conditions() {
        let mut a = Round::for_card(PRACTICE_CARDS[1]);
        let mut b = Round::for_card(PRACTICE_CARDS[1]);
        let other = Round::for_card(PRACTICE_CARDS[2]);
        assert_ne!(a.rover(), other.rover());
        assert_ne!(a.gust(), other.gust());
        a.start();
        b.start();
        for tick in 0..720 {
            let input = Input {
                lift: if tick < 240 { 1. } else { 0. },
                ..Input::default()
            };
            a.step(input, STEP);
            b.step(input, STEP);
            assert_eq!(
                (a.p, a.v, a.bank, a.battery, a.phase),
                (b.p, b.v, b.bank, b.battery, b.phase)
            );
        }
    }
    #[test]
    fn arcade_gusts_have_lulls_vertical_play_and_bounded_bank() {
        let mut r = Round::default();
        r.start();
        let mut vertical = (0.0_f32, 0.0_f32);
        let mut horizontal = (f32::INFINITY, 0.0_f32);
        let mut bank = (0.0_f32, 0.0_f32);
        for _ in 0..7200 {
            r.p = Point::new(60., 45., 60.);
            let g = r.gust();
            vertical = (vertical.0.min(g.y), vertical.1.max(g.y));
            let h = g.x.hypot(g.z);
            horizontal = (horizontal.0.min(h), horizontal.1.max(h));
            r.step(Input::default(), STEP);
            bank = (bank.0.min(r.bank), bank.1.max(r.bank));
        }
        assert!(vertical.0 < -0.5 && vertical.1 > 0.5);
        assert!(horizontal.0 < 0.01 && horizontal.1 > 2.);
        assert!(bank.0 < -0.01 && bank.1 > 0.01);
        assert!(bank.0 >= -0.11 && bank.1 <= 0.11);
    }
    #[test]
    fn battery_matches_idle_timer() {
        let mut r = Round::default();
        r.start();
        r.p.y = 50.;
        // Keep this clock test away from map edges while exercising the simulation.
        for _ in 0..6000 {
            r.p = Point::new(60., 50., 60.);
            r.step(Input::default(), 0.05);
        }
        assert!(r.battery < 0.03);
        r.step(Input::default(), 0.05);
        assert_eq!(r.phase, Phase::Battery);
    }
    #[test]
    fn tag_requires_return_and_a_gentle_landing() {
        let mut r = Round::default();
        r.start();
        let p = r.rover();
        r.p = Point::new(p.x, 8., p.z);
        r.step(Input::default(), 0.01);
        assert_eq!(r.phase, Phase::Return);
        assert_eq!(r.score(), 0);
        r.p = Point::new(HOME.0, 0., HOME.1);
        r.step(
            Input {
                lift: -1.,
                brake: true,
                ..Input::default()
            },
            0.01,
        );
        assert_eq!(r.phase, Phase::Won);
        assert!(r.score() > 0);
    }
    #[test]
    fn parked_player_can_wait_then_take_off() {
        let mut r = Round::default();
        r.start();
        for _ in 0..800 {
            r.step(Input::default(), 0.01);
        }
        assert_eq!(r.p, Point::new(HOME.0, 0., HOME.1));
        r.step(
            Input {
                lift: 1.,
                ..Input::default()
            },
            0.01,
        );
        assert!(r.p.y > 0.);
    }
    #[test]
    fn diagonals_do_not_add_thrust_and_brake_overrides_keys() {
        let mut a = Round::default();
        let mut b = Round::default();
        let mut neutral = Round::default();
        for r in [&mut a, &mut b, &mut neutral] {
            r.start();
            r.p.y = 35.;
        }
        neutral.step(Input::default(), 0.01);
        a.step(
            Input {
                drive: 1.,
                ..Input::default()
            },
            0.01,
        );
        b.step(
            Input {
                drive: 1.,
                slide: 1.,
                ..Input::default()
            },
            0.01,
        );
        let input_speed = |r: &Round| (r.v.x - neutral.v.x).hypot(r.v.z - neutral.v.z);
        assert!((input_speed(&a) - input_speed(&b)).abs() < 0.001);
        b.v.x = 15.;
        for _ in 0..50 {
            b.step(
                Input {
                    drive: 1.,
                    slide: 1.,
                    brake: true,
                    ..Input::default()
                },
                0.01,
            );
        }
        assert!(b.v.x.hypot(b.v.z) < 1.3);
    }
    #[test]
    fn rover_route_stays_clear_and_leaves_park() {
        let mut r = Round::default();
        assert!(r.rover().z < PARK.1 - PARK_LOOP.1);
        r.elapsed = 58.;
        let in_woods = r.rover();
        r.elapsed = 66.;
        assert_eq!(in_woods, r.rover());
        for i in 0..720 {
            r.elapsed = i as f32 * LAP_SECONDS / 720.;
            let rover = r.rover();
            assert!(rover.x > 9. && rover.x < MAP - 9. && rover.z > 9. && rover.z < MAP - 9.);
            assert!(
                HOUSES.iter().all(|b| (rover.x - b.x).abs() > b.w / 2. + 9.
                    || (rover.z - b.z).abs() > b.d / 2. + 9.)
            );
            assert!(
                TREES
                    .iter()
                    .all(|&(x, z)| rover.ground_distance(x, z) > 13.)
            );
        }
    }
    #[test]
    fn gate_run_contact_ends_the_round_on_each_map() {
        for card in PRACTICE_CARDS {
            let course = Course::for_card(card);
            let trees = course.trees().iter().map(|&(x, z)| Point::new(x, 7., z));
            let buildings = course.houses().iter().map(|b| Point::new(b.x, 7., b.z));
            for point in trees.chain(buildings).chain([Point::new(-1., 7., 20.)]) {
                let mut run = Round::for_gates(card);
                run.start();
                run.p = point;
                run.step(Input::default(), STEP);
                assert_eq!(run.phase, Phase::Crash, "card {card}, point {point:?}");
                let end = (run.elapsed, run.score(), run.p);
                run.step(
                    Input {
                        lift: 1.,
                        ..Input::default()
                    },
                    STEP,
                );
                assert_eq!((run.elapsed, run.score(), run.p), end);
                assert_eq!(run.finish_time(), None);
            }
        }
    }

    #[test]
    fn collision_does_not_award_points() {
        let mut r = Round::default();
        r.start();
        r.p = Point::new(HOUSES[0].x, 4., HOUSES[0].z);
        r.step(Input::default(), 0.01);
        assert_eq!(r.phase, Phase::Crash);
        assert_eq!(r.score(), 0);
    }
}

pub mod flight_signals;
pub mod flight_teacher;
