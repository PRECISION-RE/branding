//! A staggered grid with a single horizontal density gradient.
//! Both bands repeat the same field, translated vertically without reflection.

use super::{CENTER, IVORY, VERMILION};
use kurbo::{ParamCurveNearest, PathSeg, Point};
use xmlwriter::XmlWriter;

pub(crate) const DEFAULT_SEED: u64 = 0x5052_4543_4953_494F;
const AVATAR_PITCH: i32 = 23;
const AVATAR_SIDE_GROWTH: i32 = 13;
const MIN_SIDE: i32 = 2;

// The avatar draws the bird at twice the banner scale.
const START_X: i32 = 508;
const PITCH_X: i32 = half(AVATAR_PITCH);
const MAX_BAND_SIDE: i32 = half(MIN_SIDE + AVATAR_SIDE_GROWTH);
const PITCH_Y: i32 = PITCH_X - 1;
const COLUMNS: i32 = 92;
const ROWS: i32 = 9;
const BAND_OFFSET: u16 = 112;
const JITTER: i32 = 1;
const SHADE_STEPS: i32 = 100;
const SHADES: u8 = 8;
const DIM: [&str; SHADES as usize] = [
    "#414040", "#565450", "#787673", "#8A8885", "#9E9B96", "#BAB6AF", "#BEB9B0", "#D6D1C9",
];
const BRIGHT: [&str; SHADES as usize] = [
    IVORY, IVORY, IVORY, VERMILION, VERMILION, IVORY, "#CCC5BA", "#A9A59D",
];
const LEFT_DENSITY: i32 = 38;
const RIGHT_DENSITY: i32 = 96;
const ROW_PERIOD: i32 = 2;

const fn half(length: i32) -> i32 {
    length / 2
}

pub(super) fn draw(svg: &mut XmlWriter, seed: u64) {
    for (id, center) in [
        ("upper", CENTER - BAND_OFFSET),
        ("lower", CENTER + BAND_OFFSET),
    ] {
        svg.start_element("g");
        svg.write_attribute("id", id);
        svg.write_attribute_fmt("transform", format_args!("translate(0 {center})"));
        let mut random = fastrand::Rng::with_seed(seed);
        for row in 0..ROWS {
            let stagger = row % ROW_PERIOD;
            for column in 0..COLUMNS - stagger {
                let ramp = |gain| (column * gain + half(COLUMNS - 1)) / (COLUMNS - 1);
                if random.i32(0..SHADE_STEPS) >= LEFT_DENSITY + ramp(RIGHT_DENSITY - LEFT_DENSITY) {
                    continue;
                }

                let x = START_X
                    + column * PITCH_X
                    + stagger * half(PITCH_X)
                    + random.i32(-JITTER..=JITTER);
                let y = (row - half(ROWS)) * PITCH_Y + random.i32(-JITTER..=JITTER);
                let largest = MIN_SIDE + ramp(MAX_BAND_SIDE - MIN_SIDE);
                let side = random.i32(largest - half(largest)..=largest);
                let color = shade(&mut random, ramp(SHADE_STEPS));
                square(svg, x, y, side, color);
            }
        }
        svg.end_element();
    }
}

fn shade(random: &mut fastrand::Rng, brightness: i32) -> &'static str {
    let palette = if random.i32(0..SHADE_STEPS) < brightness {
        &BRIGHT
    } else {
        &DIM
    };
    palette[usize::from(random.u8(..SHADES))]
}

fn square(svg: &mut XmlWriter, x: i32, y: i32, side: i32, color: &str) {
    svg.start_element("rect");
    svg.write_attribute("x", &(x - half(side)));
    svg.write_attribute("y", &(y - half(side)));
    svg.write_attribute("width", &side);
    svg.write_attribute("height", &side);
    svg.write_attribute("fill", color);
    svg.end_element();
}

/// Distance controls density and size. The squares themselves stay upright.
pub(super) fn radial(svg: &mut XmlWriter, seed: u64, contours: &[PathSeg], scale: u16) {
    const RADIAL_JITTER: i32 = 3;
    const CELLS: i32 = 21;
    const INNER: i32 = 160;
    const PEAK: i32 = 275;
    const OUTER: i32 = 565;
    const DENSITY: i32 = 70;
    let center = half(i32::from(super::AVATAR_SIZE));
    let mut random = fastrand::Rng::with_seed(seed);
    svg.start_element("g");
    svg.write_attribute("id", "radial");
    for row in -CELLS..=CELLS {
        for column in -CELLS..=CELLS {
            let x = column * AVATAR_PITCH + random.i32(-RADIAL_JITTER..=RADIAL_JITTER);
            let y = row * AVATAR_PITCH + random.i32(-RADIAL_JITTER..=RADIAL_JITTER);
            let radius = (x * x + y * y).isqrt();
            let strength = if radius < PEAK {
                (radius - INNER) * SHADE_STEPS / (PEAK - INNER)
            } else {
                (OUTER - radius) * SHADE_STEPS / (OUTER - PEAK)
            };
            if random.i32(0..SHADE_STEPS) >= strength * DENSITY / SHADE_STEPS {
                continue;
            }
            let side = MIN_SIDE + random.i32(0..=AVATAR_SIDE_GROWTH * strength / SHADE_STEPS);
            let color = shade(&mut random, strength);
            if clears_profile(x, y, side, contours, scale) {
                square(svg, center + x, center + y, side, color);
            }
        }
    }
    svg.end_element();
}

// Reserve the entire square, including the corners, instead of cutting through pixels along a feather.
fn clears_profile(x: i32, y: i32, side: i32, contours: &[PathSeg], scale: u16) -> bool {
    const CLEARANCE: f64 = 20.0;
    const CURVE_TOLERANCE: f64 = 0.05;
    let scale = f64::from(scale);
    let origin = f64::from(super::MARK_SIZE / 2);
    let center = Point::new(origin + f64::from(x) / scale, origin + f64::from(y) / scale);
    let extent = f64::from(side - half(side)) * std::f64::consts::SQRT_2;
    let margin = (CLEARANCE + extent) / scale;
    contours
        .iter()
        .all(|edge| edge.nearest(center, CURVE_TOLERANCE).distance_sq > margin * margin)
}
