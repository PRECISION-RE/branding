//! The eye surround, feather gaps and cheek are open to the background.

use super::{Outline, VERMILION, path, point};
use kurbo::PathEl::{ClosePath, CurveTo, LineTo, MoveTo, QuadTo};
use xmlwriter::XmlWriter;

pub(crate) struct Bird {
    pub name: &'static str,
    pub title: &'static str,
    pub left: u16,
    silhouette: Outline,
    eye: (u16, u16, u16),
    throat: Outline,
}

pub(super) const PROFILE: Bird = Bird {
    name: "profile",
    title: "PRECISION bird in profile",
    left: 32,
    silhouette: &[
        MoveTo(point(136.0, 42.0)),
        LineTo(point(159.0, 82.0)),
        LineTo(point(60.0, 70.0)),
        LineTo(point(116.0, 106.0)),
        LineTo(point(37.0, 125.0)),
        LineTo(point(92.0, 145.0)),
        CurveTo(point(67.0, 172.0), point(48.0, 202.0), point(35.0, 228.0)),
        CurveTo(point(88.0, 178.0), point(128.0, 150.0), point(170.0, 176.0)),
        CurveTo(
            point(204.0, 197.0),
            point(224.0, 214.0),
            point(268.0, 240.0),
        ),
        CurveTo(
            point(302.0, 266.0),
            point(329.0, 297.0),
            point(364.0, 332.0),
        ),
        LineTo(point(284.0, 225.0)),
        CurveTo(
            point(268.0, 190.0),
            point(262.0, 146.0),
            point(240.0, 121.0),
        ),
        CurveTo(point(215.0, 88.0), point(178.0, 63.0), point(136.0, 42.0)),
        ClosePath,
        MoveTo(point(169.0, 134.0)),
        LineTo(point(239.0, 173.0)),
        QuadTo(point(252.0, 180.0), point(257.0, 192.0)),
        LineTo(point(276.0, 224.0)),
        LineTo(point(232.0, 205.0)),
        QuadTo(point(220.0, 201.0), point(215.0, 189.0)),
        LineTo(point(207.0, 174.0)),
        ClosePath,
        MoveTo(point(37.0, 347.0)),
        CurveTo(point(62.0, 308.0), point(42.0, 246.0), point(88.0, 214.0)),
        CurveTo(
            point(126.0, 187.0),
            point(169.0, 197.0),
            point(228.0, 226.0),
        ),
        CurveTo(point(109.0, 200.0), point(106.0, 307.0), point(37.0, 347.0)),
        ClosePath,
    ],
    eye: (235, 190, 10),
    throat: &[
        MoveTo(point(36.0, 358.0)),
        CurveTo(
            point(115.0, 315.0),
            point(112.0, 189.0),
            point(269.0, 248.0),
        ),
        CurveTo(point(173.0, 230.0), point(176.0, 336.0), point(36.0, 358.0)),
        ClosePath,
    ],
};

const FLIGHT: Bird = Bird {
    name: "flight",
    title: "PRECISION bird in flight",
    left: 24,
    silhouette: &[
        MoveTo(point(26.0, 62.0)),
        CurveTo(point(134.0, 93.0), point(180.0, 134.0), point(227.0, 203.0)),
        LineTo(point(239.0, 191.0)),
        LineTo(point(221.0, 184.0)),
        LineTo(point(255.0, 177.0)),
        LineTo(point(227.0, 161.0)),
        LineTo(point(276.0, 170.0)),
        LineTo(point(263.0, 148.0)),
        CurveTo(
            point(308.0, 169.0),
            point(320.0, 194.0),
            point(331.0, 228.0),
        ),
        LineTo(point(376.0, 292.0)),
        LineTo(point(321.0, 238.0)),
        CurveTo(
            point(286.0, 211.0),
            point(260.0, 192.0),
            point(234.0, 215.0),
        ),
        QuadTo(point(258.0, 209.0), point(293.0, 227.0)),
        CurveTo(
            point(218.0, 203.0),
            point(180.0, 284.0),
            point(101.0, 294.0),
        ),
        LineTo(point(168.0, 231.0)),
        CurveTo(point(123.0, 218.0), point(117.0, 193.0), point(83.0, 150.0)),
        LineTo(point(192.0, 197.0)),
        LineTo(point(89.0, 136.0)),
        QuadTo(point(73.0, 122.0), point(26.0, 62.0)),
        ClosePath,
        MoveTo(point(280.0, 190.0)),
        LineTo(point(313.0, 208.0)),
        QuadTo(point(318.0, 211.0), point(321.0, 217.0)),
        LineTo(point(327.0, 229.0)),
        LineTo(point(306.0, 222.0)),
        QuadTo(point(302.0, 221.0), point(299.0, 215.0)),
        LineTo(point(295.0, 206.0)),
        ClosePath,
        MoveTo(point(23.0, 339.0)),
        LineTo(point(79.0, 274.0)),
        LineTo(point(37.0, 280.0)),
        CurveTo(point(72.0, 256.0), point(107.0, 245.0), point(147.0, 238.0)),
        LineTo(point(99.0, 280.0)),
        QuadTo(point(52.0, 323.0), point(23.0, 339.0)),
        ClosePath,
    ],
    eye: (309, 215, 5),
    throat: &[
        MoveTo(point(112.0, 296.0)),
        CurveTo(
            point(206.0, 292.0),
            point(216.0, 197.0),
            point(321.0, 242.0),
        ),
        CurveTo(
            point(241.0, 228.0),
            point(244.0, 297.0),
            point(112.0, 296.0),
        ),
        ClosePath,
    ],
};

pub(crate) const BIRDS: [&Bird; 2] = [&PROFILE, &FLIGHT];

impl Bird {
    pub(super) fn contours(&self) -> impl Iterator<Item = kurbo::PathSeg> {
        [self.silhouette, self.throat]
            .into_iter()
            .flat_map(|outline| kurbo::segments(outline.iter().copied()))
    }

    pub(super) fn draw(&self, svg: &mut XmlWriter, ink: &str) {
        svg.start_element("g");
        svg.write_attribute("id", self.name);
        path(svg, self.silhouette, ink);
        let (x, y, radius) = self.eye;
        svg.start_element("circle");
        svg.write_attribute("cx", &x);
        svg.write_attribute("cy", &y);
        svg.write_attribute("r", &radius);
        svg.write_attribute("fill", ink);
        svg.end_element();
        path(svg, self.throat, VERMILION);
        svg.end_element();
    }
}
