//! The four alternative printed checkpoints for a leg on a Drone Tag board.
use crate::Point;
use crate::board_obstacles::junction_points;

#[derive(Clone, Copy)]
pub struct BoardJunction {
    pub point: Point,
    pub bands: [i32; 2],
}

pub fn junctions(start: Point, goal: Point) -> [BoardJunction; 4] {
    let half = 0.5 * start.ground_distance(goal.x, goal.z);
    let band = |length: f32| ((length - half).abs() / 9.).floor().min(3.) as i32;
    junction_points(start, goal).map(|p| BoardJunction {
        point: p,
        bands: [
            band(start.ground_distance(p.x, p.z)),
            band(goal.ground_distance(p.x, p.z)),
        ],
    })
}

pub fn reference_preference(challenger: [i32; 2], incumbent: [i32; 2]) -> bool {
    challenger[0] + challenger[1] < incumbent[0] + incumbent[1]
}
