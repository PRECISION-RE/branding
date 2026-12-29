//! Shared vector geometry for the two marks, their wordmark and the banners.

mod bird;
mod squares;
mod wordmark;

pub(crate) use bird::BIRDS;
pub(crate) use squares::DEFAULT_SEED;

use kurbo::{BezPath, PathEl, Point};
use xmlwriter::XmlWriter;

type Outline = &'static [PathEl];

const fn point(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

const BLACK: &str = "#000000";
const IVORY: &str = "#FBEFDD";
const INK: &str = "#031C31";
const VERMILION: &str = "#FC300E";
const MARK_SIZE: u16 = 400;
const WIDTH: u16 = 1536;
const HEIGHT: u16 = 512;
const CENTER: u16 = HEIGHT / 2;
const MARK_TOP: u16 = CENTER - MARK_SIZE / 2;

pub(crate) const SURFACES: [(&str, &str); 2] = [("dark", IVORY), ("light", INK)];

fn canvas(width: u16, height: u16, title: &str) -> XmlWriter {
    let mut svg = XmlWriter::new(xmlwriter::Options::default());
    svg.start_element("svg");
    svg.write_attribute("xmlns", "http://www.w3.org/2000/svg");
    svg.write_attribute("width", &width);
    svg.write_attribute("height", &height);
    svg.write_attribute_fmt("viewBox", format_args!("0 0 {width} {height}"));
    svg.write_attribute("role", "img");
    svg.start_element("title");
    svg.write_text(title);
    svg.end_element();
    svg
}

fn path(svg: &mut XmlWriter, outline: Outline, fill: &str) {
    svg.start_element("path");
    svg.write_attribute("d", &BezPath::from_vec(outline.to_vec()).to_svg());
    svg.write_attribute("fill", fill);
    svg.write_attribute("fill-rule", "evenodd");
    svg.end_element();
}

pub(crate) fn logo(bird: &bird::Bird, ink: &str) -> String {
    let mut svg = canvas(MARK_SIZE, MARK_SIZE, bird.title);
    bird.draw(&mut svg, ink);
    svg.end_document()
}

pub(crate) fn banner(bird: &bird::Bird, seed: u64) -> String {
    let mut svg = canvas(WIDTH, HEIGHT, "PRECISION");
    backdrop(&mut svg, WIDTH, HEIGHT);

    svg.start_element("g");
    svg.write_attribute_fmt(
        "transform",
        format_args!("translate({} {MARK_TOP})", bird.left),
    );
    bird.draw(&mut svg, IVORY);
    svg.end_element();
    wordmark::draw(&mut svg);
    squares::draw(&mut svg, seed);
    svg.end_document()
}

fn backdrop(svg: &mut XmlWriter, width: u16, height: u16) {
    svg.start_element("rect");
    svg.write_attribute("width", &width);
    svg.write_attribute("height", &height);
    svg.write_attribute("fill", BLACK);
    svg.end_element();
}

const AVATAR_SIZE: u16 = 1024;

pub(crate) fn avatar(seed: u64) -> String {
    const SCALE: u16 = 2;
    const OFFSET: u16 = (AVATAR_SIZE - SCALE * MARK_SIZE) / 2;
    let mut svg = canvas(AVATAR_SIZE, AVATAR_SIZE, "PRECISION");
    backdrop(&mut svg, AVATAR_SIZE, AVATAR_SIZE);
    let contours: Vec<_> = bird::PROFILE.contours().collect();
    squares::radial(&mut svg, seed, &contours, SCALE);

    svg.start_element("g");
    svg.write_attribute_fmt(
        "transform",
        format_args!("translate({OFFSET} {OFFSET}) scale({SCALE})"),
    );
    bird::PROFILE.draw(&mut svg, IVORY);
    svg.end_element();
    svg.end_document()
}
