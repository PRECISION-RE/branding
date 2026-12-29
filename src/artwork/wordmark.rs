//! Outlined capitals with optical spacing. Coordinates are relative to the cap line.

use super::{CENTER, IVORY, Outline, path, point};
use kurbo::PathEl::{ClosePath, CurveTo, LineTo, MoveTo, QuadTo};
use xmlwriter::XmlWriter;

const CAP_HEIGHT: u16 = 54;
const CAP_LINE: u16 = CENTER - CAP_HEIGHT / 2;

const P: Outline = &[
    MoveTo(point(0.0, 0.0)),
    LineTo(point(42.0, 0.0)),
    CurveTo(point(58.0, 0.0), point(66.0, 6.0), point(66.0, 17.0)),
    CurveTo(point(66.0, 28.0), point(58.0, 34.0), point(42.0, 34.0)),
    LineTo(point(9.5, 34.0)),
    LineTo(point(9.5, 54.0)),
    LineTo(point(0.0, 54.0)),
    ClosePath,
    MoveTo(point(9.5, 7.5)),
    LineTo(point(9.5, 26.5)),
    LineTo(point(42.0, 26.5)),
    CurveTo(point(52.0, 26.5), point(56.5, 23.0), point(56.5, 17.0)),
    CurveTo(point(56.5, 11.0), point(52.0, 7.5), point(42.0, 7.5)),
    ClosePath,
];
const R: Outline = &[
    MoveTo(point(0.0, 0.0)),
    LineTo(point(44.0, 0.0)),
    CurveTo(point(61.0, 0.0), point(68.0, 6.0), point(68.0, 17.0)),
    CurveTo(point(68.0, 26.0), point(61.0, 32.0), point(48.0, 33.0)),
    LineTo(point(69.0, 54.0)),
    LineTo(point(57.0, 54.0)),
    LineTo(point(37.0, 33.5)),
    LineTo(point(9.5, 33.5)),
    LineTo(point(9.5, 54.0)),
    LineTo(point(0.0, 54.0)),
    ClosePath,
    MoveTo(point(9.5, 7.5)),
    LineTo(point(9.5, 26.0)),
    LineTo(point(44.0, 26.0)),
    CurveTo(point(54.0, 26.0), point(58.5, 23.0), point(58.5, 17.0)),
    CurveTo(point(58.5, 11.0), point(54.0, 7.5), point(44.0, 7.5)),
    ClosePath,
];
const E: Outline = &[
    MoveTo(point(0.0, 0.0)),
    LineTo(point(63.0, 0.0)),
    LineTo(point(63.0, 7.5)),
    LineTo(point(9.5, 7.5)),
    LineTo(point(9.5, 22.5)),
    LineTo(point(54.0, 22.5)),
    LineTo(point(54.0, 30.0)),
    LineTo(point(9.5, 30.0)),
    LineTo(point(9.5, 46.5)),
    LineTo(point(66.0, 46.5)),
    LineTo(point(66.0, 54.0)),
    LineTo(point(0.0, 54.0)),
    ClosePath,
];
const C: Outline = &[
    MoveTo(point(74.0, 12.0)),
    CurveTo(point(64.0, 8.0), point(55.0, 6.5), point(44.0, 6.5)),
    CurveTo(point(24.0, 6.5), point(10.0, 14.0), point(10.0, 27.0)),
    CurveTo(point(10.0, 40.0), point(23.0, 47.5), point(43.0, 47.5)),
    QuadTo(point(60.0, 47.5), point(74.0, 41.0)),
    LineTo(point(74.0, 49.5)),
    QuadTo(point(61.0, 55.5), point(43.0, 55.5)),
    CurveTo(point(16.0, 55.5), point(0.0, 45.0), point(0.0, 27.0)),
    CurveTo(point(0.0, 9.0), point(17.0, -1.5), point(44.0, -1.5)),
    QuadTo(point(61.0, -1.5), point(74.0, 4.0)),
    ClosePath,
];
const I: Outline = &[
    MoveTo(point(0.0, 0.0)),
    LineTo(point(9.5, 0.0)),
    LineTo(point(9.5, 54.0)),
    LineTo(point(0.0, 54.0)),
    ClosePath,
];
const S: Outline = &[
    MoveTo(point(66.0, 12.0)),
    CurveTo(point(58.0, 8.0), point(46.0, 6.0), point(34.0, 6.0)),
    CurveTo(point(17.0, 6.0), point(10.0, 9.0), point(10.0, 14.5)),
    CurveTo(point(10.0, 20.0), point(17.0, 21.0), point(38.0, 22.5)),
    CurveTo(point(63.0, 24.5), point(72.0, 27.0), point(72.0, 38.5)),
    CurveTo(point(72.0, 49.0), point(59.0, 55.5), point(36.0, 55.5)),
    QuadTo(point(16.0, 55.5), point(1.0, 50.0)),
    LineTo(point(1.0, 41.5)),
    QuadTo(point(16.0, 48.0), point(36.0, 48.0)),
    CurveTo(point(52.0, 48.0), point(62.0, 45.0), point(62.0, 39.0)),
    CurveTo(point(62.0, 33.0), point(55.0, 32.0), point(34.0, 30.5)),
    CurveTo(point(9.0, 28.5), point(0.0, 26.0), point(0.0, 15.0)),
    CurveTo(point(0.0, 4.0), point(14.0, -1.5), point(34.0, -1.5)),
    QuadTo(point(52.0, -1.5), point(66.0, 3.5)),
    ClosePath,
];
const O: Outline = &[
    MoveTo(point(43.0, -1.5)),
    CurveTo(point(69.0, -1.5), point(86.0, 9.0), point(86.0, 27.0)),
    CurveTo(point(86.0, 45.0), point(69.0, 55.5), point(43.0, 55.5)),
    CurveTo(point(17.0, 55.5), point(0.0, 45.0), point(0.0, 27.0)),
    CurveTo(point(0.0, 9.0), point(17.0, -1.5), point(43.0, -1.5)),
    ClosePath,
    MoveTo(point(43.0, 6.0)),
    CurveTo(point(23.0, 6.0), point(10.0, 14.0), point(10.0, 27.0)),
    CurveTo(point(10.0, 40.0), point(23.0, 48.0), point(43.0, 48.0)),
    CurveTo(point(63.0, 48.0), point(76.0, 40.0), point(76.0, 27.0)),
    CurveTo(point(76.0, 14.0), point(63.0, 6.0), point(43.0, 6.0)),
    ClosePath,
];
const N: Outline = &[
    MoveTo(point(0.0, 0.0)),
    LineTo(point(11.0, 0.0)),
    LineTo(point(67.0, 44.0)),
    LineTo(point(67.0, 0.0)),
    LineTo(point(76.5, 0.0)),
    LineTo(point(76.5, 54.0)),
    LineTo(point(66.0, 54.0)),
    LineTo(point(9.5, 10.0)),
    LineTo(point(9.5, 54.0)),
    LineTo(point(0.0, 54.0)),
    ClosePath,
];

const LETTERS: [(u16, Outline); 9] = [
    (416, P),
    (547, R),
    (688, E),
    (817, C),
    (958, I),
    (1035, S),
    (1175, I),
    (1254, O),
    (1415, N),
];

pub(super) fn draw(svg: &mut XmlWriter) {
    svg.start_element("g");
    svg.write_attribute("id", "wordmark");
    for (x, outline) in LETTERS {
        svg.start_element("g");
        svg.write_attribute_fmt("transform", format_args!("translate({x} {CAP_LINE})"));
        path(svg, outline, IVORY);
        svg.end_element();
    }
    svg.end_element();
}
