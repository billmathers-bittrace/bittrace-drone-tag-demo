//! Scenery tokens for the four arcade boards, independent of the player's
//! direction, controls, cameras and the card referee.
use crate::{Course, Point};
use std::sync::OnceLock;

pub const LANE_HEIGHTS: [f32; 4] = [11., 18., 34., 45.];
const CELL: f32 = 10.;
const SIDE: usize = 62;
const TREE: u8 = 1;
const LOW_ROOF: u8 = 2;
const TALL_ROOF: u8 = 4;

/// Four relay choices drawn around the midpoint of a 44-unit game-board block.
/// The model chooses among corridors containing these points.
pub fn junction_points(from: Point, to: Point) -> [Point; 4] {
    const BLOCK_SIZE: f32 = 44.;
    let left = (((from.x + to.x) / 2.) / BLOCK_SIZE).floor() * BLOCK_SIZE;
    let bottom = (((from.z + to.z) / 2.) / BLOCK_SIZE).floor() * BLOCK_SIZE;
    std::array::from_fn(|i| {
        Point::new(
            (left + (i % 2) as f32 * BLOCK_SIZE).min(crate::MAP),
            0.,
            (bottom + (i / 2) as f32 * BLOCK_SIZE).min(crate::MAP),
        )
    })
}

#[derive(Clone, Copy, Default)]
struct Tile {
    glyphs: u8,
    // Kept separately for the fixed fixture-label teacher. The learner never
    // receives this value; overlapping buildings keep their actual roof height.
    clear_at: u8,
}

impl Tile {
    fn include(&mut self, other: Self) {
        self.glyphs |= other.glyphs;
        self.clear_at = self.clear_at.max(other.clear_at);
    }
}

struct Board(Vec<Tile>);

impl Board {
    fn draw(course: Course) -> Self {
        let mut tiles = vec![Tile::default(); SIDE * SIDE];
        for (i, tile) in tiles.iter_mut().enumerate() {
            let x = (i % SIDE) as f32 * CELL + CELL / 2.;
            let z = (i / SIDE) as f32 * CELL + CELL / 2.;
            // Stamp a prop wherever its footprint touches the board cell. The
            // roof's +6 and the tree's 15 are the game's collision heights.
            // Each usable lane leaves two more game units of vertical margin.
            for &(tx, tz) in course.trees() {
                let dx = ((x - tx).abs() - CELL / 2.).max(0.);
                let dz = ((z - tz).abs() - CELL / 2.).max(0.);
                if dx * dx + dz * dz <= 7. * 7. {
                    tile.include(Tile {
                        glyphs: TREE,
                        clear_at: 17,
                    });
                }
            }
            for house in course.houses() {
                if (x - house.x).abs() <= (house.w + CELL) / 2. + 4.
                    && (z - house.z).abs() <= (house.d + CELL) / 2. + 4.
                {
                    let glyphs = if house.h <= 26. { LOW_ROOF } else { TALL_ROOF };
                    tile.include(Tile {
                        glyphs,
                        clear_at: house.h as u8 + 8,
                    });
                }
            }
        }
        Self(tiles)
    }

    fn get(course: Course) -> &'static Self {
        static BOARDS: OnceLock<[Board; 4]> = OnceLock::new();
        let boards = BOARDS.get_or_init(|| {
            [Course::Field, Course::Grove, Course::Streets, Course::Woods].map(Self::draw)
        });
        &boards[match course {
            Course::Field => 0,
            Course::Grove => 1,
            Course::Streets => 2,
            Course::Woods => 3,
        }]
    }

    fn stamp_segment(&self, a: Point, b: Point, strip: &mut Tile) {
        let dx = b.x - a.x;
        let dz = b.z - a.z;
        // The board corridor is sampled in printed tiles at half-cell steps.
        let steps = (dx.abs().max(dz.abs()) / (CELL / 2.)).ceil().max(1.) as usize;
        for n in 0..=steps {
            let f = n as f32 / steps as f32;
            let col = (((a.x + dx * f) / CELL) as usize).min(SIDE - 1);
            let row = (((a.z + dz * f) / CELL) as usize).min(SIDE - 1);
            strip.include(self.0[row * SIDE + col]);
        }
    }
}

/// A summary of the printed scenery under a proposed two-leg arcade route.
/// Candidate height is supplied separately; it cannot change which glyphs appear.
#[derive(Clone, Copy)]
pub struct BoardStrip(Tile);

impl BoardStrip {
    pub(crate) fn ink(self) -> u8 {
        self.0.glyphs
    }
    pub fn read(course: Course, from: Point, checkpoint: Point, to: Point) -> Self {
        let mut strip = Tile::default();
        let board = Board::get(course);
        board.stamp_segment(from, checkpoint, &mut strip);
        board.stamp_segment(checkpoint, to, &mut strip);
        Self(strip)
    }

    pub fn lane(self, lane: usize) -> LaneObservation {
        assert!(lane < LANE_HEIGHTS.len());
        LaneObservation {
            glyphs: self.0.glyphs,
            lane,
        }
    }

    /// Label for a training example or fixed-rule run; computed from actual
    /// fixture heights independently of the roof glyph categories.
    pub fn fixture_open(self, lane: usize) -> bool {
        LANE_HEIGHTS[lane] >= f32::from(self.0.clear_at)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LaneObservation {
    glyphs: u8,
    lane: usize,
}

impl LaneObservation {
    pub fn read(course: Course, from: Point, checkpoint: Point, to: Point, lane: usize) -> Self {
        BoardStrip::read(course, from, checkpoint, to).lane(lane)
    }

    /// Tree, short roof, tall roof and the four mutually exclusive lane marks.
    pub fn features(self) -> [i8; 7] {
        let mut features = [0; 7];
        for (i, bit) in [TREE, LOW_ROOF, TALL_ROOF].into_iter().enumerate() {
            features[i] = i8::from(self.glyphs & bit != 0);
        }
        features[3 + self.lane] = 1;
        features
    }

    pub fn reference_open(self) -> bool {
        let forbidden = [
            TREE | LOW_ROOF | TALL_ROOF,
            LOW_ROOF | TALL_ROOF,
            TALL_ROOF,
            0,
        ];
        self.glyphs & forbidden[self.lane] == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_and_map_scenery_are_independent_inputs() {
        let a = Point::new(230., 0., 100.);
        let b = Point::new(285., 0., 100.);
        let empty = BoardStrip::read(Course::Field, a, a, b);
        let rooftops = BoardStrip::read(Course::Grove, a, a, b);
        assert_eq!(&empty.lane(0).features()[..3], &[0, 0, 0]);
        assert_eq!(&rooftops.lane(0).features()[..3], &[0, 0, 1]);
        for lane in 0..4 {
            let marks = rooftops.lane(lane);
            assert_eq!(&marks.features()[..3], &[0, 0, 1]);
            assert_eq!(marks.reference_open(), rooftops.fixture_open(lane));
            assert_eq!(rooftops.fixture_open(lane), lane == 3);
        }
    }

    #[test]
    fn quiet_tree_cottage_and_tall_roof_have_distinct_lane_clearances() {
        for (course, x, z, glyphs, minimum_lane) in [
            (Course::Field, 64., 65., [0, 0, 0], 0),
            (Course::Field, 199., 100., [1, 0, 0], 1),
            (Course::Grove, 150., 105., [0, 1, 0], 2),
            (Course::Grove, 265., 105., [0, 0, 1], 3),
        ] {
            let p = Point::new(x, 0., z);
            let strip = BoardStrip::read(course, p, p, p);
            for i in 0..4 {
                assert_eq!(&strip.lane(i).features()[..3], &glyphs);
                assert_eq!(strip.fixture_open(i), i >= minimum_lane);
                assert_eq!(strip.lane(i).reference_open(), strip.fixture_open(i));
            }
        }
    }
}
