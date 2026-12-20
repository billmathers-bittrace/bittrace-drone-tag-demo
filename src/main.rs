#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use bittrace_drone_tag::HUB_RADIUS;
use bittrace_drone_tag::{
    BUDGET, Block, Course, GATE_COUNT, GATE_ORDERS, Gate, HOME, Input, MAP, PARK, PRACTICE_CARDS,
    Phase, Point, Round, STEP,
};
use minifb::{Key, KeyRepeat, Window, WindowOptions};
use std::time::Instant;
mod gate_carrier;
const W: usize = 960;
const H: usize = 640;
const VIEW: i32 = 490;
const GREEN: u32 = 0x6cfb75;
const DIM: u32 = 0x244e35;
const MID: u32 = 0x3d9c56;
const AMBER: u32 = 0xffc569;
const RING: u32 = 0x78c584;
const ROVER_EDGE: u32 = 0x68b875;
const GRID: u32 = 0x12291e;
const WALLS: [u32; 4] = [0x0a2013, 0x0f2a1a, 0x0a2013, 0x0f2a1a];
const ROOFS: [u32; 2] = [0x153720, 0x102d1a];
const LEAVES: [u32; 2] = [0x102d1d, 0x0c2619];
type Pixel = (i32, i32);

fn line(p: &mut [u32], (mut x, mut y): Pixel, (b, d): Pixel, c: u32) {
    let dx = (b - x).abs();
    let dy = -(d - y).abs();
    let sx = if x < b { 1 } else { -1 };
    let sy = if y < d { 1 } else { -1 };
    let mut e = dx + dy;
    loop {
        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
            p[y as usize * W + x as usize] = c;
        }
        if x == b && y == d {
            break;
        }
        let q = 2 * e;
        if q >= dy {
            e += dy;
            x += sx;
        }
        if q <= dx {
            e += dx;
            y += sy;
        }
    }
}
fn rect(p: &mut [u32], x: i32, y: i32, w: i32, h: i32, c: u32) {
    for (a, b) in [
        ((x, y), (x + w, y)),
        ((x + w, y), (x + w, y + h)),
        ((x + w, y + h), (x, y + h)),
        ((x, y + h), (x, y)),
    ] {
        line(p, a, b, c);
    }
}
fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [31, 4, 4, 4, 4, 4, 31],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '(' => [2, 4, 8, 8, 8, 4, 2],
        ')' => [8, 4, 2, 2, 2, 4, 8],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '.' => [0, 0, 0, 0, 0, 6, 6],
        ':' => [0, 6, 6, 0, 6, 6, 0],
        '%' => [17, 2, 4, 8, 17, 0, 0],
        _ => [0; 7],
    }
}
fn label(p: &mut [u32], x: i32, y: i32, s: &str, scale: i32, c: u32) {
    for (k, ch) in s.chars().enumerate() {
        for (j, row) in glyph(ch).into_iter().enumerate() {
            for bit in 0..5 {
                if row & (16 >> bit) != 0 {
                    for dy in 0..scale {
                        let xx = x + (k as i32 * 6 + bit) * scale;
                        let yy = y + j as i32 * scale + dy;
                        line(p, (xx, yy), (xx + scale - 1, yy), c);
                    }
                }
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Forward,
    Down,
    Chase,
    Overview,
}

fn selected_camera(watching: bool, pressed: impl Fn(Key) -> bool) -> Option<View> {
    if !watching && pressed(Key::F3) {
        Some(View::Overview)
    } else if pressed(Key::F2) {
        Some(View::Chase)
    } else if pressed(Key::F1) {
        Some(View::Forward)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
struct Camera {
    eye: Point,
    heading: (f32, f32),
    pitch: (f32, f32),
    roll: (f32, f32),
    center_x: f32,
    center_y: f32,
}
impl Camera {
    fn new(r: &Round, view: View) -> Self {
        // Screen-only arcade motion. The ground geometry and controls don't move with the camera.
        let airborne = r.p.y > 0. && matches!(r.phase, Phase::Search | Phase::Return);
        let (mut tilt, mut eye_bob) = (0., 0.);
        if view == View::Forward && airborne {
            let gust = r.gust();
            let t = r.elapsed;
            let texture = (t * 7.1).sin() * 0.65 + (t * 11.3).sin() * 0.35;
            let fade = (r.p.y / 5.).clamp(0., 1.);
            let (s, c) = r.yaw.sin_cos();
            let push = r.move_push.0 * s + r.move_push.1 * c;
            tilt = fade * (0.10 * push + 0.009 * gust.y + 0.006 * texture);
            eye_bob = fade * (0.13 * gust.y + 0.10 * texture);
        }
        let (pitch, center_y) = match view {
            View::Forward => ((0.11_f32 + tilt).sin_cos(), 215.),
            View::Down | View::Overview => ((1., 0.), 245.),
            View::Chase => (0.43_f32.sin_cos(), 225.),
        };
        let (s, c) = r.yaw.sin_cos();
        let (eye, heading) = match view {
            View::Overview => (Point::new(MAP * 0.5, MAP + 230., MAP * 0.5), (0., -1.)),
            View::Chase => (
                Point::new(r.p.x - 30. * s, r.p.y + 16., r.p.z - 30. * c),
                (s, c),
            ),
            _ => (Point::new(r.p.x, r.p.y + 1.6 + eye_bob, r.p.z), (s, c)),
        };
        Self {
            eye,
            heading,
            pitch,
            roll: if view == View::Forward {
                (1.45 * r.bank).sin_cos()
            } else {
                (0., 1.)
            },
            center_x: 480.,
            center_y,
        }
    }
    fn coordinates(self, q: Point) -> (f32, f32, f32) {
        let (s, k) = self.heading;
        let (sp, cp) = self.pitch;
        let (dx, dz, h) = (q.x - self.eye.x, q.z - self.eye.z, q.y - self.eye.y);
        let depth = dx * s + dz * k;
        let x = dx * k - dz * s;
        let y = h * cp + depth * sp;
        let (sr, cr) = self.roll;
        (x * cr + y * sr, -x * sr + y * cr, depth * cp - h * sp)
    }
}
type CameraVertex = (f32, f32, f32);
type ScreenVertex = (f32, f32, f32);
const NEAR: f32 = 1.5;

fn intersect_near(a: CameraVertex, b: CameraVertex) -> CameraVertex {
    let t = (NEAR - a.2) / (b.2 - a.2);
    (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1), NEAR)
}
fn project(cam: Camera, q: CameraVertex) -> ScreenVertex {
    (
        cam.center_x + 500. * q.0 / q.2,
        cam.center_y - 500. * q.1 / q.2,
        1. / q.2,
    )
}
fn viewport_interval(a: ScreenVertex, b: ScreenVertex) -> Option<(f32, f32)> {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    for (d, margin) in [
        (-dx, a.0),
        (dx, (W - 1) as f32 - a.0),
        (-dy, a.1),
        (dy, (VIEW - 1) as f32 - a.1),
    ] {
        if d == 0. {
            if margin < 0. {
                return None;
            }
        } else if d < 0. {
            lo = lo.max(margin / d);
        } else {
            hi = hi.min(margin / d);
        }
        if lo > hi {
            return None;
        }
    }
    Some((lo, hi))
}
struct Scene<'a> {
    pixels: &'a mut [u32],
    depth: &'a mut [f32],
}
fn world_line(scene: &mut Scene, cam: Camera, a: Point, b: Point, c: u32) {
    let (mut a, mut b) = (cam.coordinates(a), cam.coordinates(b));
    if a.2 < NEAR && b.2 < NEAR {
        return;
    }
    if a.2 < NEAR {
        a = intersect_near(a, b);
    } else if b.2 < NEAR {
        b = intersect_near(b, a);
    }
    let (a, b) = (project(cam, a), project(cam, b));
    let Some((lo, hi)) = viewport_interval(a, b) else {
        return;
    };
    let (dx, dy, dz) = (b.0 - a.0, b.1 - a.1, b.2 - a.2);
    let steps = ((hi - lo) * dx.abs().max(dy.abs())).ceil().max(1.) as usize;
    for i in 0..=steps {
        let t = lo + (hi - lo) * i as f32 / steps as f32;
        let x = (a.0 + t * dx).round() as usize;
        let y = (a.1 + t * dy).round() as usize;
        if x >= W || y >= VIEW as usize {
            continue;
        }
        let index = y * W + x;
        let z = a.2 + t * dz;
        if z >= scene.depth[index] {
            scene.pixels[index] = if c == GRID {
                // Fade at the horizon without moving the grid in world space.
                if z < 1. / 220. {
                    continue;
                }
                if z < 1. / 130. { 0x0b1a11 } else { GRID }
            } else {
                c
            };
        }
    }
}
fn raster_face(scene: &mut Scene, a: ScreenVertex, b: ScreenVertex, c: ScreenVertex, color: u32) {
    let edge = |u: ScreenVertex, v: ScreenVertex, x: f32, y: f32| {
        (v.0 - u.0) * (y - u.1) - (v.1 - u.1) * (x - u.0)
    };
    let area = edge(a, b, c.0, c.1);
    if area.abs() < 0.005 {
        return;
    }
    let min_x = a.0.min(b.0).min(c.0).floor().max(0.) as usize;
    let max_x = a.0.max(b.0).max(c.0).ceil().min((W - 1) as f32) as i32;
    let min_y = a.1.min(b.1).min(c.1).floor().max(0.) as usize;
    let max_y = a.1.max(b.1).max(c.1).ceil().min((VIEW - 1) as f32) as i32;
    if max_x < 0 || max_y < 0 {
        return;
    }
    for y in min_y..=max_y as usize {
        for x in min_x..=max_x as usize {
            let (x0, y0) = (x as f32, y as f32);
            let u = edge(b, c, x0, y0) / area;
            let v = edge(c, a, x0, y0) / area;
            let w = 1. - u - v;
            if u < 0. || v < 0. || w < 0. {
                continue;
            }
            let depth = u * a.2 + v * b.2 + w * c.2;
            let index = y * W + x;
            if depth > scene.depth[index] {
                scene.depth[index] = depth;
                scene.pixels[index] = color;
            }
        }
    }
}
fn face(scene: &mut Scene, cam: Camera, points: [Point; 3], color: u32) {
    let v = points.map(|q| cam.coordinates(q));
    let mut clipped = [(0., 0., 0.); 4];
    let mut n = 0;
    for i in 0..3 {
        let (a, b) = (v[i], v[(i + 1) % 3]);
        if a.2 >= NEAR {
            clipped[n] = a;
            n += 1;
        }
        if (a.2 >= NEAR) != (b.2 >= NEAR) {
            clipped[n] = intersect_near(a, b);
            n += 1;
        }
    }
    for i in 2..n {
        raster_face(
            scene,
            project(cam, clipped[0]),
            project(cam, clipped[i - 1]),
            project(cam, clipped[i]),
            color,
        );
    }
}
fn quad(scene: &mut Scene, cam: Camera, [a, b, c, d]: [Point; 4], color: u32) {
    face(scene, cam, [a, b, c], color);
    face(scene, cam, [a, c, d], color);
}
fn solid_box(scene: &mut Scene, cam: Camera, b: Block, roof: bool, rover: bool) {
    let corner = |i, h| {
        let x = if i == 1 || i == 2 { 1. } else { -1. };
        let z = if i >= 2 { 1. } else { -1. };
        Point::new(b.x + x * b.w * 0.5, h, b.z + z * b.d * 0.5)
    };
    for (i, wall) in WALLS.into_iter().enumerate() {
        let j = (i + 1) % 4;
        quad(
            scene,
            cam,
            [corner(i, 0.), corner(j, 0.), corner(j, b.h), corner(i, b.h)],
            if rover { 0x24452e } else { wall },
        );
    }
    if roof {
        let n = Point::new(b.x, b.h + 6., b.z - b.d / 2.);
        let s = Point::new(b.x, b.h + 6., b.z + b.d / 2.);
        face(scene, cam, [corner(0, b.h), corner(1, b.h), n], WALLS[0]);
        face(scene, cam, [corner(2, b.h), corner(3, b.h), s], WALLS[2]);
        quad(scene, cam, [corner(0, b.h), n, s, corner(3, b.h)], ROOFS[0]);
        quad(scene, cam, [n, corner(1, b.h), corner(2, b.h), s], ROOFS[1]);
    } else {
        quad(
            scene,
            cam,
            [
                corner(0, b.h),
                corner(1, b.h),
                corner(2, b.h),
                corner(3, b.h),
            ],
            if rover { 0x30583a } else { ROOFS[0] },
        );
    }
}
fn tree(scene: &mut Scene, cam: Camera, x: f32, z: f32) {
    let crown = [
        Point::new(x - 5.8, 3.8, z - 5.8),
        Point::new(x + 5.8, 3.8, z - 5.8),
        Point::new(x + 5.8, 3.8, z + 5.8),
        Point::new(x - 5.8, 3.8, z + 5.8),
    ];
    let top = Point::new(x, 15., z);
    solid_box(
        scene,
        cam,
        Block {
            x,
            z,
            w: 2.,
            d: 2.,
            h: 4.,
        },
        false,
        false,
    );
    quad(scene, cam, crown, LEAVES[1]);
    for i in 0..4 {
        face(
            scene,
            cam,
            [crown[i], crown[(i + 1) % 4], top],
            LEAVES[i % 2],
        );
    }
}

// Ink only visible surface pixels. No projected back edges are ever drawn.
fn ink_surfaces(scene: &mut Scene) {
    for y in 1..(VIEW as usize - 1) {
        for x in 1..(W - 1) {
            let i = y * W + x;
            let z = scene.depth[i];
            if z == 0. {
                continue;
            }
            let material = scene.pixels[i];
            let silhouette = [i - 1, i + 1, i - W, i + W]
                .into_iter()
                .any(|j| scene.depth[j] == 0. || z > scene.depth[j] * 1.018);
            let seam = [i + 1, i + W].into_iter().any(|j| {
                scene.depth[j] > 0. && z >= scene.depth[j] * 0.994 && material != scene.pixels[j]
            });
            if silhouette || seam {
                scene.pixels[i] = if matches!(material, 0x24452e | 0x30583a) {
                    ROVER_EDGE
                } else {
                    MID
                };
            }
        }
    }
}
fn ellipse(p: &mut Scene, cam: Camera, center: Point, rx: f32, rz: f32, c: u32) {
    let vertex = |i| {
        let t = i as f32 * std::f32::consts::TAU / 16.;
        Point::new(center.x + rx * t.cos(), center.y, center.z + rz * t.sin())
    };
    for i in 0..16 {
        world_line(p, cam, vertex(i), vertex(i + 1), c);
    }
}

const ARM_OFFSET: f32 = 3.;
const ROTOR_RADIUS: f32 = 1.2;

fn draw_drone(scene: &mut Scene, cam: Camera, position: Point, yaw: f32, scale: f32) {
    let (s, c) = yaw.sin_cos();
    let at = |x: f32, z: f32| {
        Point::new(
            position.x + scale * z * s + scale * x * c,
            position.y,
            position.z + scale * z * c - scale * x * s,
        )
    };
    let a = ARM_OFFSET;
    for (x, z) in [(-a, -a), (-a, a), (a, -a), (a, a)] {
        world_line(scene, cam, at(0., 0.), at(x, z), RING);
        ellipse(
            scene,
            cam,
            at(x, z),
            ROTOR_RADIUS * scale,
            ROTOR_RADIUS * scale,
            RING,
        );
    }
    let hull = [
        at(-0.9, -1.2),
        at(0.9, -1.2),
        at(1.0, 0.7),
        at(0., 1.8),
        at(-1.0, 0.7),
    ];
    for i in 1..hull.len() - 1 {
        face(scene, cam, [hull[0], hull[i], hull[i + 1]], 0x284730);
    }
    for (&a, &b) in hull.iter().zip(hull.iter().cycle().skip(1)) {
        world_line(scene, cam, a, b, GREEN);
    }
    world_line(scene, cam, at(-1., 0.5), at(0., 2.7), AMBER);
    world_line(scene, cam, at(0., 2.7), at(1., 0.5), AMBER);
}
fn landmarks(p: &mut Scene, cam: Camera, course: Course) {
    if course != Course::Field {
        ellipse(
            p,
            cam,
            Point::new(PARK.0 - 15., 0., PARK.1 - 6.),
            30.,
            19.,
            DIM,
        );
    }
    ellipse(
        p,
        cam,
        Point::new(HOME.0, 0., HOME.1),
        HUB_RADIUS,
        HUB_RADIUS,
        AMBER,
    );
    for x in [HOME.0 - 5., HOME.0 + 5.] {
        world_line(
            p,
            cam,
            Point::new(x, 0., HOME.1 - 7.),
            Point::new(x, 0., HOME.1 + 7.),
            AMBER,
        );
    }
    world_line(
        p,
        cam,
        Point::new(HOME.0 - 5., 0., HOME.1),
        Point::new(HOME.0 + 5., 0., HOME.1),
        AMBER,
    );
}
fn panel(
    p: &mut [u32],
    r: &Round,
    camera_survey: bool,
    sight: Option<&[Point; 9]>,
    impact: Option<u32>,
) {
    let (x, y, w, h) = (792, 14, 152, 152);
    for yy in y..y + h {
        p[yy as usize * W + x as usize..yy as usize * W + (x + w) as usize].fill(0x07140c);
    }
    rect(p, x, y, w, h, MID);
    let map = |a: f32, b: f32| {
        (
            x + 4 + (a / MAP * 144.) as i32,
            y + h - 4 - (b / MAP * 144.) as i32,
        )
    };
    for b in r.course.houses() {
        let (a, z) = map(b.x - b.w / 2., b.z + b.d / 2.);
        rect(
            p,
            a,
            z,
            (b.w / MAP * 144.) as i32,
            (b.d / MAP * 144.) as i32,
            DIM,
        );
    }
    let (px, pz) = map(354., 547.);
    if !r.gate_run {
        rect(p, px, pz, 57, 63, MID);
    }
    if !r.gate_run {
        label(p, px + 7, pz + 14, "SEARCH", 1, MID);
    }
    let (bx, bz) = map(HOME.0, HOME.1);
    rect(p, bx - 3, bz - 3, 6, 6, AMBER);
    label(p, bx + 6, bz - 3, "BASE", 1, AMBER);
    if r.gate_run && !camera_survey {
        let anchors = if r.course == Course::Field {
            r.gates_at(r.elapsed).map(|gate| gate.center)
        } else {
            r.gate_landmarks()
        };
        for (i, shape) in r.gate_sequence().into_iter().enumerate() {
            let point = anchors[shape];
            let span = match r.course {
                Course::Field => 0.,
                Course::Grove => 42.,
                Course::Streets => 76.,
                Course::Woods => 110.,
            };
            let (gx, gy) = if span == 0. {
                map(point.x, point.z)
            } else {
                let left = (point.x / span).floor() * span;
                let bottom = (point.z / span).floor() * span;
                let (x0, y0) = map(left, (bottom + span).min(MAP));
                let (x1, y1) = map((left + span).min(MAP), bottom);
                if i >= r.cleared {
                    rect(
                        p,
                        x0,
                        y0,
                        x1 - x0,
                        y1 - y0,
                        if i == r.cleared { MID } else { DIM },
                    );
                }
                ((x0 + x1) / 2, (y0 + y1) / 2)
            };
            let color = if i < r.cleared {
                DIM
            } else if i == r.cleared {
                GREEN
            } else {
                MID
            };
            rect(p, gx - 3, gy - 4, 12, 11, color);
            label(p, gx, gy - 2, &(i + 1).to_string(), 1, color);
        }
    }
    if let Some(arc) = sight {
        // Project the lens footprint at the same scale as the course. The cone travels with the nose.
        let mut stroke = |a: Point, b: Point| {
            let (ax, ay) = map(a.x, a.z);
            let (bx, by) = map(b.x, b.z);
            let steps = (bx - ax).abs().max((by - ay).abs()).max(1);
            for i in 0..=steps {
                let u = ax + (bx - ax) * i / steps;
                let v = ay + (by - ay) * i / steps;
                if (x + 4..=x + w - 4).contains(&u) && (y + 4..=y + h - 4).contains(&v) {
                    p[v as usize * W + u as usize] = 0x81cfa5;
                }
            }
        };
        stroke(r.p, arc[0]);
        stroke(r.p, arc[8]);
        for edge in arc.windows(2) {
            stroke(edge[0], edge[1]);
        }
    }
    let me = map(r.p.x, r.p.z);
    let tip = map(r.p.x + 31. * r.yaw.sin(), r.p.z + 31. * r.yaw.cos());
    if let Some(color) = impact {
        // At full map scale the impact radius is less than a pixel.
        let point = |i: usize| {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 16.).sin_cos();
            (
                me.0 + (4. * c).round() as i32,
                me.1 + (4. * s).round() as i32,
            )
        };
        for i in 0..16 {
            line(p, point(i), point(i + 1), color);
        }
    } else {
        rect(p, me.0 - 2, me.1 - 2, 4, 4, GREEN);
    }
    line(p, me, tip, GREEN);
}
fn ground_grid(scene: &mut Scene, cam: Camera) {
    for u in (0..=620).step_by(31) {
        let u = u as f32;
        world_line(
            scene,
            cam,
            Point::new(u, 0., 0.),
            Point::new(u, 0., MAP),
            GRID,
        );
        world_line(
            scene,
            cam,
            Point::new(0., 0., u),
            Point::new(MAP, 0., u),
            GRID,
        );
    }
}
const FLIGHT_KEYS: [(&str, &str); 6] = [
    ("ENTER", "START"),
    ("W / S", "FORWARD / BACK"),
    ("A / D", "SLIDE"),
    ("LEFT / RIGHT", "TURN"),
    ("UP / DOWN", "CLIMB / DESCEND"),
    ("SPACE", "HOLD: LOOK DOWN"),
];
const GAME_KEYS: [(&str, &str); 8] = [
    ("R", "RESTART"),
    ("N", "NEXT COURSE"),
    ("M", "SWITCH GAME"),
    ("T", "RING ORDER"),
    ("F1", "COCKPIT"),
    ("F2", "CHASE"),
    ("F3", "OVERVIEW"),
    ("ESC", "QUIT"),
];

fn key_width(key: &str) -> i32 {
    16 + 12 * key.len() as i32
}

fn keyboard_legend(p: &mut [u32]) {
    line(p, (24, 553), (935, 553), DIM);
    for (y, heading, row) in [
        (560, "FLY", FLIGHT_KEYS.as_slice()),
        (598, "GAME", GAME_KEYS.as_slice()),
    ] {
        label(p, 24, y + 6, heading, 2, MID);
        let mut x = 90;
        for &(key, action) in row {
            let width = key_width(key);
            rect(p, x, y, width, 22, MID);
            label(p, x + 8, y + 4, key, 2, GREEN);
            label(p, x, y + 25, action, 1, 0x82b68f);
            x += width.max(6 * action.len() as i32) + 13;
        }
    }
}

fn render(p: &mut [u32], depth: &mut [f32], r: &Round, view: View) {
    let cam = Camera::new(r, view);
    p.fill(0x040b07);
    depth.fill(0.);
    let mut scene = Scene { pixels: p, depth };
    ground_grid(&mut scene, cam);
    landmarks(&mut scene, cam, r.course);
    for &b in r.course.houses() {
        solid_box(&mut scene, cam, b, true, false);
    }
    for &(x, z) in r.course.trees() {
        tree(&mut scene, cam, x, z);
    }
    if r.gate_run {
        let range = match r.course {
            Course::Field => 250.,
            Course::Grove => 173.,
            Course::Streets => 135.,
            Course::Woods => 105.,
        };
        let sequence = r.gate_sequence();
        let carriers = r
            .gates_at(r.elapsed)
            .into_iter()
            .enumerate()
            .filter(|(_, gate)| r.p.ground_distance(gate.center.x, gate.center.z) < range)
            .map(|(idx, gate)| {
                let cleared = sequence[..r.cleared].contains(&idx);
                gate_carrier::Carrier::new(gate, idx, cleared, false)
            })
            .collect::<Vec<_>>();
        ink_surfaces(&mut scene);
        for carrier in &carriers {
            carrier.draw_solids(&mut scene, cam);
        }
        for carrier in &carriers {
            carrier.draw_details(&mut scene, cam, view);
        }
    } else {
        let v = r.rover();
        solid_box(
            &mut scene,
            cam,
            Block {
                x: v.x,
                z: v.z,
                w: 7.,
                d: 9.,
                h: 3.7,
            },
            false,
            true,
        );
        ink_surfaces(&mut scene);
        if r.phase == Phase::Search && r.p.ground_distance(v.x, v.z) < 135. {
            ellipse(&mut scene, cam, Point::new(v.x, 8., v.z), 8., 8., RING);
        }
    }
    if view == View::Chase {
        let center = Point::new(r.p.x, r.p.y + 0.8, r.p.z);
        draw_drone(&mut scene, cam, center, r.yaw, 1.);
    } else if view == View::Overview {
        let (x, y, _) = project(cam, cam.coordinates(r.p));
        let (x, y) = (x as i32, y as i32);
        for (a, b) in [
            ((x - 6, y), (x, y - 6)),
            ((x, y - 6), (x + 6, y)),
            ((x + 6, y), (x, y + 6)),
            ((x, y + 6), (x - 6, y)),
        ] {
            line(p, a, b, AMBER);
        }
        label(p, x + 9, y - 3, "YOU", 1, AMBER);
    }
    for yy in VIEW as usize..H {
        p[yy * W..(yy + 1) * W].fill(0x07140c);
    }
    line(p, (0, VIEW), (W as i32 - 1, VIEW), MID);
    rect(p, 10, 10, 940, 470, DIM);
    if matches!(view, View::Forward | View::Down) {
        for (a, b) in [
            ((454, 244), (471, 244)),
            ((489, 244), (506, 244)),
            ((480, 225), (480, 235)),
            ((480, 253), (480, 263)),
        ] {
            line(p, a, b, MID);
        }
    }
    panel(p, r, false, None, None);
    let (caption, color) = match view {
        View::Down => ("CAM 01 / LOOK DOWN", AMBER),
        View::Forward => ("CAM 01 / COCKPIT", MID),
        View::Chase => ("CAM 02 / CHASE", MID),
        View::Overview => ("CAM 03 / OVERVIEW", MID),
    };
    label(p, 24, 82, caption, 1, color);
    label(
        p,
        24,
        24,
        if r.gate_run {
            "BITTRACE / GATE RUN"
        } else {
            "BITTRACE / DRONE TAG"
        },
        2,
        GREEN,
    );
    line(p, (24, 44), (340, 44), DIM);
    label(p, 24, 51, r.course.title(), 1, MID);
    label(p, 24, 94, "PILOT / MANUAL", 1, 0x82b68f);
    if r.gate_run {
        for (i, shape) in r.gate_sequence().into_iter().enumerate() {
            let (color, suffix) = if i < r.cleared {
                (DIM, "")
            } else if i == r.cleared {
                (AMBER, "")
            } else {
                (MID, "")
            };
            label(
                p,
                24 + 108 * i as i32,
                107,
                &format!("{}. {}{suffix}", i + 1, Gate::NAMES[shape]),
                1,
                color,
            );
        }
        label(
            p,
            24,
            122,
            match r.course {
                Course::Field => "MAP / RING ORDER   T / CHANGE ORDER",
                Course::Grove => "BOTS PATROL / FOLLOW MAP ZONES",
                Course::Streets | Course::Woods => "PATROL ZONES / WATCH THE ROTATING GATES",
            },
            1,
            MID,
        );
    }
    let (wx, wz) = r.wind();
    label(
        p,
        24,
        66,
        &format!("WIND {:01.1} / CARD {:03}", wx.hypot(wz), r.card),
        1,
        MID,
    );
    let battery = (100. * r.battery / BUDGET).ceil() as i32;
    for (idx, (name, value)) in [
        ("BATTERY", format!("{battery:02}%")),
        ("ELAPSED", format!("{:03} S", r.elapsed as i32)),
        ("ALTITUDE", format!("{:02}", r.p.y as i32)),
        ("SPEED", format!("{:02}", r.v.x.hypot(r.v.z) as i32)),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 24 + 230 * idx as i32;
        rect(p, x, 496, 215, 32, DIM);
        label(p, x + 8, 508, name, 1, 0x82b68f);
        label(
            p,
            x + 87,
            505,
            &value,
            2,
            if idx == 0 && battery < 20 {
                AMBER
            } else {
                GREEN
            },
        );
    }
    let status = match r.phase {
        Phase::Search if r.gate_run => format!(
            "NEXT: {} / {}/{} / SCORE {}",
            Gate::NAMES[r.gate_sequence()[r.cleared]],
            r.cleared,
            GATE_COUNT,
            r.score()
        ),
        Phase::Return if r.gate_run => {
            format!("GATES CLEAR / LAND AT BASE / SCORE {}", r.score())
        }
        Phase::Ready => "ENTER TO START / UP TO TAKE OFF".into(),
        Phase::Search if r.p.y == 0. => "UP TO LIFT OFF / HEAD FOR THE PARK".into(),
        Phase::Search => "SEARCH EAST DISTRICT / FIND ROVER RING".into(),
        Phase::Return => format!(
            "TAG {:03}S / LAND GENTLY AT BASE",
            r.split.unwrap_or(0.) as i32
        ),
        Phase::Won => format!(
            "SAFE RETURN / TIME {:.2}S / SCORE {:04}",
            r.elapsed,
            r.score()
        ),
        Phase::Battery if r.gate_run => {
            format!("BATTERY EMPTY / SCORE {} / R TO RESTART", r.score())
        }
        Phase::Crash if r.gate_run => {
            format!("GAME OVER / CRASH / SCORE {} / R TO RESTART", r.score())
        }
        Phase::Battery => "BATTERY EMPTY / R TO RESTART".into(),
        Phase::Crash => "GAME OVER / CRASH / R TO RESTART".into(),
    };
    label(p, 24, 536, &status, 2, AMBER);
    keyboard_legend(p);
}
fn demo_camera(t: f32) -> Round {
    let index = (t / 8.) as usize % PRACTICE_CARDS.len();
    let mut view = Round::for_gates(PRACTICE_CARDS[index]);
    let pan = (t % 8.) / 8.;
    // A camera-only attract loop, independent of the rover and scored rounds.
    view.p = Point::new(255. + 100. * pan, 44. + 9. * pan, 261.);
    view.yaw = 0.63 + 0.24 * pan;
    view.elapsed = t;
    view
}

#[derive(Clone, Copy)]
struct TapeFrame {
    input: Input,
    view: View,
}

#[derive(Clone)]
struct Tape {
    card: u32,
    gate_run: bool,
    gate_order: usize,
    gate_layout: u32,
    frames: Vec<TapeFrame>,
}

impl Tape {
    // Fixed, authored arcade keystrokes. No policy, sensing, or live decisions.
    fn open_field_showcase() -> Self {
        let segments = [
            (10, 0., 1., 1., false),
            (220, 1., 1., 0., false),
            (2900, 1., 0., 0., false),
            (80, 0., 0., 0., true),
            (9, 0., 0., 1., true),
            (3700, -1., 0., 0., false),
            (320, 0., -1., 0., true),
        ];
        let frames = segments
            .into_iter()
            .flat_map(|(ticks, drive, lift, turn, brake)| {
                let frame = TapeFrame {
                    input: Input {
                        drive,
                        lift,
                        turn,
                        brake,
                        ..Input::default()
                    },
                    view: if lift < 0. { View::Down } else { View::Forward },
                };
                std::iter::repeat_n(frame, ticks)
            })
            .collect();
        Self {
            card: 0,
            gate_run: false,
            gate_order: 0,
            gate_layout: 0,
            frames,
        }
    }
}

fn debrief(_frames: &[TapeFrame]) -> Option<&'static str> {
    None
}
fn draw_debrief(p: &mut [u32], r: &Round, report: Option<&str>) {
    if let Some(text) = report {
        label(p, 24, 155, text, 2, GREEN);
        let result = match r.phase {
            Phase::Won => "RESULT: RETURN COMPLETE",
            Phase::Battery => "RESULT: BATTERY EXPIRED",
            Phase::Crash => "RESULT: ROUND ENDED",
            _ => return,
        };
        let detail = if r.gate_run {
            format!("{result} / GATES {}/{}", r.cleared, GATE_COUNT)
        } else {
            result.to_owned()
        };
        label(p, 24, 175, &detail, 1, MID);
    }
}
fn finished(r: &Round) -> bool {
    matches!(r.phase, Phase::Won | Phase::Battery | Phase::Crash)
}

struct Playback {
    tape: Tape,
    report: Option<&'static str>,
    round: Round,
    tick: usize,
    view: View,
}

impl Playback {
    fn new(tape: Tape) -> Self {
        let mut round = if tape.gate_run {
            Round::for_gates(tape.card).with_gate_order(tape.gate_order)
        } else {
            Round::for_card(tape.card)
        };
        round.gate_layout = tape.gate_layout;
        round.start();
        Self {
            tape,
            report: None,
            round,
            tick: 0,
            view: View::Forward,
        }
    }

    fn advance(&mut self) -> bool {
        if !matches!(self.round.phase, Phase::Search | Phase::Return) {
            return false;
        }
        let Some(frame) = self.tape.frames.get(self.tick) else {
            return false;
        };
        self.tick += 1;
        self.view = frame.view;
        self.round.step(frame.input, STEP);
        if finished(&self.round) {
            self.report = debrief(&self.tape.frames[..self.tick]);
        }
        true
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut w = Window::new("BitTrace Drone Tag", W, H, WindowOptions::default())?;
    w.set_target_fps(60);
    let mut card = if std::env::args().any(|a| a == "--woodland") {
        3
    } else {
        0
    };
    let mut gate_run = true;
    let mut capture = Vec::new();
    let mut selected_view = View::Forward;
    let mut report = None;
    let mut playback = None;
    let mut best = std::collections::BTreeMap::<(usize, bool, usize, u32), f32>::new();
    let mut layout = 1_u32;
    let mut mixed = false;
    let mut shuffle = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos()) as usize)
        % GATE_ORDERS.len();
    let course = |level: usize, gates, mixed, shuffle, layout| {
        let card = PRACTICE_CARDS[level];
        if gates {
            let mut round = Round::for_gates(card).with_gate_order(if mixed { shuffle } else { 0 });
            round.gate_layout = layout;
            round
        } else {
            Round::for_card(card)
        }
    };
    let mut r = course(card, gate_run, mixed, shuffle, layout);
    let mut p = vec![0; W * H];
    let mut depth = vec![0.; W * H];
    let mut now = Instant::now();
    let mut accum = 0.0_f32;
    let auto_exit = std::env::args().any(|a| a == "--smoke");
    let smoke_replay = std::env::args().any(|a| a == "--smoke-replay");
    if smoke_replay {
        playback = Some(Playback::new(Tape::open_field_showcase()));
    }
    let mut frames = 0;
    while w.is_open() && !w.is_key_down(Key::Escape) {
        let frame_dt = now.elapsed().as_secs_f32().min(0.12);
        now = Instant::now();
        let start_manual = w.is_key_pressed(Key::Enter, KeyRepeat::No);
        if let Some(replay) = playback.as_mut() {
            accum += if smoke_replay { 0.5 } else { frame_dt };
            while accum >= STEP {
                accum -= STEP;
                if !replay.advance() {
                    break;
                }
            }
            render(&mut p, &mut depth, &replay.round, replay.view);
            label(&mut p, 24, 137, "KEYBOARD REPLAY / TEST ONLY", 1, AMBER);
            draw_debrief(&mut p, &replay.round, replay.report);
            w.update_with_buffer(&p, W, H)?;
            if smoke_replay
                && (!matches!(replay.round.phase, Phase::Search | Phase::Return)
                    || replay.tick == replay.tape.frames.len())
            {
                return if replay.round.finish_time().is_some() {
                    Ok(())
                } else {
                    Err("Showcase did not finish".into())
                };
            }
            continue;
        }
        if let Some(camera) = selected_camera(false, |key| w.is_key_pressed(key, KeyRepeat::No)) {
            selected_view = camera;
        }
        accum += frame_dt;
        if w.is_key_pressed(Key::M, KeyRepeat::No) {
            gate_run = !gate_run;
            r = course(card, gate_run, mixed, shuffle, layout);
            capture.clear();
        }
        if w.is_key_pressed(Key::R, KeyRepeat::No) {
            layout = layout.wrapping_add(1);
            r = course(card, gate_run, mixed, shuffle, layout);
            capture.clear();
        }
        if gate_run && w.is_key_pressed(Key::T, KeyRepeat::No) {
            mixed = !mixed;
            if mixed {
                shuffle = (shuffle + 1) % GATE_ORDERS.len();
            }
            r = course(card, gate_run, mixed, shuffle, layout);
            capture.clear();
        }
        if w.is_key_pressed(Key::N, KeyRepeat::No) {
            mixed = false;
            if mixed {
                shuffle = (shuffle + 1) % GATE_ORDERS.len();
            }
            card = (card + 1) % PRACTICE_CARDS.len();
            layout = layout.wrapping_add(1);
            r = course(card, gate_run, mixed, shuffle, layout);
            capture.clear();
        }
        if start_manual {
            r.start();
        }
        let pair = |a, b| w.is_key_down(a) as u8 as f32 - w.is_key_down(b) as u8 as f32;
        let i = Input {
            drive: pair(Key::W, Key::S),
            slide: pair(Key::D, Key::A),
            lift: pair(Key::Up, Key::Down),
            turn: pair(Key::Right, Key::Left),
            brake: false,
        };
        if auto_exit {
            r.start();
            r.step(
                Input {
                    lift: 1.,
                    ..Input::default()
                },
                STEP,
            );
        }
        let view = if auto_exit {
            [View::Forward, View::Down, View::Chase, View::Overview][frames % 4]
        } else if w.is_key_down(Key::Space) {
            View::Down
        } else {
            selected_view
        };
        while accum >= STEP {
            if matches!(r.phase, Phase::Search | Phase::Return) {
                capture.push(TapeFrame { input: i, view });
                r.step(i, STEP);
                if finished(&r) {
                    report = debrief(&capture);
                }
            }
            accum -= STEP;
        }
        if let Some(time) = r.finish_time() {
            best.entry((card, gate_run, r.gate_order(), r.gate_layout))
                .and_modify(|prior| *prior = prior.min(time))
                .or_insert(time);
        }
        if auto_exit && frames % 6 == 0 {
            render(&mut p, &mut depth, &demo_camera(frames as f32 * 1.5), view);
        } else {
            render(&mut p, &mut depth, &r, view);
        }
        draw_debrief(&mut p, &r, report.filter(|_| finished(&r)));
        if let Some(time) = best.get(&(card, gate_run, r.gate_order(), r.gate_layout)) {
            label(&mut p, 690, 540, &format!("BEST {:.2} S", time), 2, GREEN);
        }
        w.update_with_buffer(&p, W, H)?;
        frames += 1;
        if auto_exit && frames == 24 {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chase_shows_the_drone_and_overview_fits_the_whole_map() {
        let mut r = Round::for_gates(61);
        r.p = Point::new(310., 18., 280.);
        r.yaw = 1.3;
        let chase = Camera::new(&r, View::Chase);
        let (x, y, _) = project(chase, chase.coordinates(r.p));
        assert!((400.0..560.).contains(&x) && (80.0..400.).contains(&y));
        let overview = Camera::new(&r, View::Overview);
        for (x, z) in [(0., 0.), (0., MAP), (MAP, 0.), (MAP, MAP)] {
            let (x, y, _) = project(overview, overview.coordinates(Point::new(x, 0., z)));
            assert!((0.0..W as f32).contains(&x) && (0.0..VIEW as f32).contains(&y));
        }
        let before = (r.p, r.phase, r.elapsed, r.battery);
        let mut pixels = vec![0; W * H];
        let mut depth = vec![0.; W * H];
        for view in [View::Forward, View::Down, View::Chase, View::Overview] {
            render(&mut pixels, &mut depth, &r, view);
            assert_eq!((r.p, r.phase, r.elapsed, r.battery), before);
        }
    }

    #[test]
    fn keyboard_legend_fits_and_draws_both_rows() {
        let mut pixels = vec![0; W * H];
        keyboard_legend(&mut pixels);
        assert!(pixels[..553 * W].iter().all(|&p| p == 0));
        for (y, row) in [(560, FLIGHT_KEYS.as_slice()), (598, GAME_KEYS.as_slice())] {
            let used: i32 = row
                .iter()
                .map(|&(key, action)| key_width(key).max(6 * action.len() as i32) + 13)
                .sum();
            assert!(90 + used - 13 < W as i32);
            assert!(pixels[y * W..(y + 22) * W].contains(&GREEN));
            assert!(pixels[(y + 25) * W..(y + 32) * W].contains(&0x82b68f));
        }
    }

    #[test]
    fn showcase_runs_pad_to_ring_to_pad_on_frozen_inputs() {
        let tape = Tape::open_field_showcase();
        let mut first = Playback::new(tape.clone());
        let mut second = Playback::new(tape);
        while first.advance() {
            assert!(second.advance());
            assert_eq!(
                (first.round.p, first.round.phase),
                (second.round.p, second.round.phase)
            );
        }
        assert!(!second.advance());
        let r = &first.round;
        let tag = r.split.expect("showcase must tag");
        let finish = r.finish_time().expect("showcase must then return safely");
        assert!(tag > 25. && tag < 26. && finish > 59. && finish < 61.);
        println!(
            "Open Field: {} ticks, tag {:.2} s, finish {:.2} s, battery {:.1}%, score {}",
            first.tick,
            tag,
            finish,
            100. * r.battery / BUDGET,
            r.score()
        );
    }

    #[test]
    fn attract_mode_visits_each_course_without_starting_a_round() {
        for (i, &card) in PRACTICE_CARDS.iter().enumerate() {
            let r = demo_camera(i as f32 * 8. + 0.25);
            assert_eq!(r.card, card);
            assert_eq!(r.phase, Phase::Ready);
            assert_eq!(r.finish_time(), None);
        }
    }

    #[test]
    fn forward_bob_is_airborne_only_and_down_view_stays_steady() {
        let mut r = Round {
            p: Point::new(100., 20., 100.),
            elapsed: 1.7,
            ..Round::default()
        };
        let idle = Camera::new(&r, View::Forward);
        let down = Camera::new(&r, View::Down);
        r.start();
        let forward = Camera::new(&r, View::Forward);
        assert_ne!(forward.pitch, idle.pitch);
        assert_ne!(forward.eye.y, idle.eye.y);
        assert!((forward.eye.y - idle.eye.y).abs() < 0.32);
        let down_active = Camera::new(&r, View::Down);
        assert_eq!(down.eye, down_active.eye);
        assert_eq!(down.pitch, down_active.pitch);
        r.p.y = 0.;
        assert_eq!(Camera::new(&r, View::Forward).pitch, idle.pitch);
    }

    #[test]
    fn forward_push_dips_view_reverse_raises_it() {
        let mut r = Round {
            p: Point::new(100., 25., 100.),
            yaw: 0.,
            ..Round::default()
        };
        r.start();
        let base = Camera::new(&r, View::Forward).pitch.0;
        let down = Camera::new(&r, View::Down).pitch;
        r.move_push = (0., 1.);
        assert!(Camera::new(&r, View::Forward).pitch.0 > base);
        r.move_push = (0., -1.);
        assert!(Camera::new(&r, View::Forward).pitch.0 < base);
        assert_eq!(Camera::new(&r, View::Down).pitch, down);
    }

    #[test]
    fn gust_roll_is_visible_only_in_forward_view() {
        let banked = Round {
            bank: 0.10,
            ..Round::default()
        };
        let flat = Round::default();
        let point = Point::new(HOME.0 + 12., 1., HOME.1 + 38.);
        let level = Camera::new(&flat, View::Forward).coordinates(point);
        let tilted = Camera::new(&banked, View::Forward).coordinates(point);
        assert_ne!((level.0, level.1), (tilted.0, tilted.1));
        assert_eq!(level.2, tilted.2);
        assert_eq!(
            Camera::new(&flat, View::Down).coordinates(point),
            Camera::new(&banked, View::Down).coordinates(point)
        );
    }

    #[test]
    fn down_view_centers_the_pad_below_the_player() {
        let round = Round {
            p: Point::new(HOME.0, 18., HOME.1),
            yaw: 1.2,
            ..Round::default()
        };
        let point = Point::new(HOME.0, 0., HOME.1);
        let (x, y, depth) = Camera::new(&round, View::Down).coordinates(point);
        assert_eq!((x, y), (0., 0.));
        assert!((depth - 19.6).abs() < 0.001);
        assert!(Camera::new(&round, View::Forward).coordinates(point).1 < -19.);
    }

    #[test]
    fn rendering_changes_view_not_round_or_minimap() {
        let mut round = Round {
            p: Point::new(HOME.0, 18., HOME.1),
            ..Round::default()
        };

        round.start();
        let before = (
            round.p,
            round.v,
            round.yaw,
            round.battery,
            round.elapsed,
            round.phase,
        );
        let mut forward = vec![0; W * H];
        let mut down = vec![0; W * H];
        let mut depth = vec![0.; W * H];
        render(&mut forward, &mut depth, &round, View::Forward);
        render(&mut down, &mut depth, &round, View::Down);
        assert_ne!(forward, down);
        for y in 14..166 {
            assert_eq!(
                forward[y * W + 792..y * W + 944],
                down[y * W + 792..y * W + 944]
            );
        }
        assert_eq!(
            before,
            (
                round.p,
                round.v,
                round.yaw,
                round.battery,
                round.elapsed,
                round.phase
            )
        );
    }
    #[test]
    fn offscreen_lines_do_not_get_smeared_along_the_viewport_edge() {
        assert!(viewport_interval((-21., 60., 0.1), (-4., 80., 0.2)).is_none());
        let (lo, hi) = viewport_interval((-100., 100., 0.1), (100., 300., 0.2)).unwrap();
        assert_eq!((lo, hi), (0.5, 1.0));
    }

    #[test]
    fn tree_hides_ring_without_ghost_edges() {
        let round = Round {
            p: Point::new(100., 8., 25.),
            yaw: 0.,
            ..Round::default()
        };
        let cam = Camera::new(&round, View::Forward);
        let mut pixels = vec![0; W * H];
        let mut depth = vec![0.; W * H];
        let mut scene = Scene {
            pixels: &mut pixels,
            depth: &mut depth,
        };
        let ring = Point::new(100., 8., 140.);
        ellipse(&mut scene, cam, ring, 8., 8., RING);
        assert!(scene.pixels.contains(&RING));
        scene.pixels.fill(0);
        tree(&mut scene, cam, 100., 54.);
        // The crown hides the elevated ring; the trunk does not magically
        // hide the ground or the air on either side of it.
        ink_surfaces(&mut scene);
        ellipse(&mut scene, cam, ring, 8., 8., RING);
        assert!(!scene.pixels.contains(&RING));
        ellipse(&mut scene, cam, Point::new(120., 8., 140.), 8., 8., RING);
        assert!(scene.pixels.contains(&RING));
    }

    #[test]
    fn grid_is_on_ground_and_is_painted_over_by_visible_surfaces() {
        let round = Round {
            p: Point::new(100., 8., 25.),
            yaw: 0.,
            ..Round::default()
        };
        let cam = Camera::new(&round, View::Forward);
        let mut pixels = vec![0; W * H];
        let mut depth = vec![0.; W * H];
        let mut scene = Scene {
            pixels: &mut pixels,
            depth: &mut depth,
        };
        ground_grid(&mut scene, cam);
        let is_grid = |&p: &u32| p == GRID || p == 0x0b1a11;
        assert!(scene.pixels.iter().any(is_grid));
        // On a level bank the ground is entirely below the horizon.
        let horizon = (cam.center_y - 500. * cam.pitch.0 / cam.pitch.1) as usize;
        assert!(!scene.pixels[..horizon * W].iter().any(is_grid));
        solid_box(
            &mut scene,
            cam,
            Block {
                x: 100.,
                z: 59.,
                w: 22.,
                d: 16.,
                h: 21.,
            },
            true,
            false,
        );
        ink_surfaces(&mut scene);
        assert!(
            scene
                .pixels
                .iter()
                .zip(scene.depth.iter())
                .all(|(p, z)| !is_grid(p) || *z == 0.)
        );
    }

    #[test]
    fn building_blocks_ring_behind_it() {
        let round = Round {
            p: Point::new(100., 8., 25.),
            yaw: 0.,
            ..Round::default()
        };
        let cam = Camera::new(&round, View::Forward);
        let mut pixels = vec![0; W * H];
        let mut depth = vec![0.; W * H];
        let mut scene = Scene {
            pixels: &mut pixels,
            depth: &mut depth,
        };
        let ring = Point::new(100., 8., 100.);
        ellipse(&mut scene, cam, ring, 8., 8., AMBER);
        assert!(scene.pixels.contains(&AMBER));
        scene.pixels.fill(0);
        solid_box(
            &mut scene,
            cam,
            Block {
                x: 100.,
                z: 59.,
                w: 22.,
                d: 16.,
                h: 21.,
            },
            true,
            false,
        );
        ellipse(&mut scene, cam, ring, 8., 8., AMBER);
        assert!(!scene.pixels.contains(&AMBER));
    }
}
