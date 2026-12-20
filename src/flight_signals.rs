//! Discrete input observations for the Drone Tag keyboard pilot.
use crate::{Input, Point, Round};

/// The game simulates at 120 Hz. Each pilot chooses keys at 10 Hz.
pub const CONTROL_TICKS: u32 = 12;
pub const MAX_BIN: i32 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AxisReading {
    pub wanted: i32,
    pub current: i32,
}

impl AxisReading {
    pub fn reference_key(self) -> i8 {
        match self.wanted.cmp(&self.current) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FlightObservation {
    pub drive: AxisReading,
    pub slide: AxisReading,
    pub lift: AxisReading,
}

fn bin(speed: f32, thresholds: &[f32; 4]) -> i32 {
    let magnitude = thresholds
        .iter()
        .filter(|&&limit| speed.abs() >= limit)
        .count() as i32;
    if speed < 0. { -magnitude } else { magnitude }
}

fn read_axis(wanted: f32, current: f32, thresholds: &[f32; 4]) -> AxisReading {
    AxisReading {
        wanted: bin(wanted, thresholds),
        current: bin(current, thresholds),
    }
}

impl FlightObservation {
    /// Project a game route's requested speed and the player's actual speed onto
    /// the same axes as the W/S, D/A and Up/Down keys.
    pub fn from_velocity(round: &Round, wanted: Point) -> Self {
        Self::from_player_velocity(round.v, round.yaw, wanted)
    }

    pub(crate) fn from_player_velocity(current: Point, yaw: f32, wanted: Point) -> Self {
        let (sin, cos) = yaw.sin_cos();
        let axes = |velocity: Point| {
            (
                velocity.x * sin + velocity.z * cos,
                velocity.x * cos - velocity.z * sin,
            )
        };
        let (want_drive, want_slide) = axes(wanted);
        let (drive, slide) = axes(current);
        let travel = [0.5, 2.5, 7., 15.];
        let altitude = [0.25, 1., 2.1, 3.35];
        Self {
            drive: read_axis(want_drive, drive, &travel),
            slide: read_axis(want_slide, slide, &travel),
            lift: read_axis(wanted.y, current.y, &altitude),
        }
    }

    pub fn reference_input(self) -> Input {
        key_input(
            self.drive.reference_key(),
            self.slide.reference_key(),
            self.lift.reference_key(),
        )
    }
}

pub(super) fn key_input(drive: i8, slide: i8, lift: i8) -> Input {
    Input {
        drive: f32::from(drive),
        slide: f32::from(slide),
        lift: f32::from(lift),
        ..Input::default()
    }
}
