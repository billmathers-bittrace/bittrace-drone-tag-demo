//! Fixed guidance for the four arcade maps. The guide supplies a requested game
//! speed. Key selection belongs to the fixed comparator or the live Forge graphs.
use crate::flight_signals::FlightObservation;
use crate::{Course, GATE_COUNT, HOME, Point, Round};

#[derive(Clone, Copy)]
enum Leg {
    Climb,
    Travel,
    LineUp,
    CrossGate,
    Land,
}

pub struct FlightGuide {
    leg: Leg,
    cleared: usize,
    origin: Point,
    approach_side: f32,
}

/// The four boards have known trees and rectangular building props. Measure
/// the tallest roof near this board segment; 17.5 clears the tree sprites.
fn board_height(course: Course, from: Point, to: Point) -> f32 {
    let length = from.ground_distance(to.x, to.z);
    let dx = (to.x - from.x) / length.max(0.01);
    let dz = (to.z - from.z) / length.max(0.01);
    course
        .houses()
        .iter()
        .filter(|house| {
            let along = ((house.x - from.x) * dx + (house.z - from.z) * dz).clamp(0., length);
            let distance = (house.x - from.x - along * dx).hypot(house.z - from.z - along * dz);
            distance < house.w.hypot(house.d) * 0.5 + 14.
        })
        .map(|house| house.h + 9.)
        .fold(17.5, f32::max)
}

impl FlightGuide {
    pub fn new(round: &Round) -> Self {
        Self {
            leg: Leg::Climb,
            cleared: 0,
            origin: round.p,
            approach_side: -1.,
        }
    }

    pub fn observe(&mut self, round: &Round) -> FlightObservation {
        FlightObservation::from_velocity(round, self.request(round))
    }

    pub(crate) fn request(&mut self, round: &Round) -> Point {
        if self.cleared != round.cleared {
            self.cleared = round.cleared;
            self.origin = round.p;
            self.leg = Leg::Climb;
        }
        let returning = round.cleared == GATE_COUNT;
        let gate = if returning {
            Point::new(HOME.0, 0., HOME.1)
        } else {
            round.gates_at(round.elapsed)[round.gate_sequence()[round.cleared]].center
        };
        let board_ceiling = match round.course {
            Course::Field => 17.,
            Course::Grove => 36.,
            Course::Streets | Course::Woods => 44.,
        };
        let cruise = board_height(round.course, self.origin, gate).min(board_ceiling);
        let approach_offset = if returning {
            0.
        } else {
            self.approach_side * 3.4
        };
        let approach = Point::new(gate.x, cruise, gate.z + approach_offset);
        let position = round.p;
        let distance = position.ground_distance(approach.x, approach.z);

        let waypoint = match self.leg {
            Leg::Climb => {
                if position.y > cruise - 0.9 {
                    self.leg = Leg::Travel;
                    self.approach_side = if gate.z > position.z { -1. } else { 1. };
                }
                let ahead = distance.min(110.);
                let dx = (approach.x - position.x) / distance.max(0.1);
                let dz = (approach.z - position.z) / distance.max(0.1);
                let next = Point::new(position.x + dx * ahead, cruise, position.z + dz * ahead);
                if position.y >= board_height(round.course, position, next) - 1. {
                    next
                } else {
                    Point::new(self.origin.x, cruise, self.origin.z)
                }
            }
            Leg::Travel => {
                let mut next = approach;
                if distance < 65. {
                    next.y = board_height(round.course, position, approach);
                }
                if distance < 2. && round.v.x.hypot(round.v.z) < 3. {
                    self.leg = if returning { Leg::Land } else { Leg::LineUp };
                }
                next
            }
            Leg::LineUp => {
                let next = Point::new(gate.x, gate.y, gate.z + self.approach_side * 3.4);
                if (position.y - gate.y).abs() < 0.65
                    && (position.x - gate.x).abs() < 1.65
                    && (position.z - next.z).abs() < 1.
                {
                    self.leg = Leg::CrossGate;
                }
                next
            }
            Leg::CrossGate => {
                // The game awards the crossing. If the gate still needs a pass,
                // turn back to its approach side for another attempt.
                if (position.z - gate.z) * self.approach_side < -2. {
                    self.leg = Leg::LineUp;
                }
                Point::new(gate.x, gate.y, gate.z - self.approach_side * 3.5)
            }
            Leg::Land => Point::new(HOME.0, -1., HOME.1),
        };

        let distance = position.ground_distance(waypoint.x, waypoint.z);
        let scale = (21. / distance.max(0.1)).min(1.1);
        Point::new(
            (waypoint.x - position.x) * scale,
            ((waypoint.y - position.y) * 1.2).clamp(-3.8, 3.8),
            (waypoint.z - position.z) * scale,
        )
    }
}
