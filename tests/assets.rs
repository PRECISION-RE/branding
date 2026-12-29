//! Check the files produced by the CLI, including the fingerprints of the published artwork.

use resvg::tiny_skia::Pixmap;
use roxmltree::{Document, Node};
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::Command;

fn generate(output: &Path, options: &[&str]) {
    let run = Command::new(env!("CARGO_BIN_EXE_precision-branding"))
        .current_dir(output)
        .env_remove("PRECISION_BRANDING_SEED")
        .env_remove("PRECISION_BRANDING_PNG")
        .arg("--output")
        .arg(output)
        .args(options)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn the_default_vectors_are_reproducible_without_fonts_or_embedded_images() {
    let directory = tempfile::tempdir().unwrap();
    let expected = include_str!("artwork.sha256");
    generate(directory.path(), &[]);
    assert_eq!(expected.lines().count(), 7);
    assert_eq!(
        fs::read_dir(directory.path()).unwrap().count(),
        expected.lines().count()
    );
    let mut names = std::collections::BTreeSet::new();
    for line in expected.lines() {
        let (digest, name) = line.split_once("  ").unwrap();
        assert!(names.insert(name), "duplicate reference: {name}");
        let svg = fs::read_to_string(directory.path().join(name)).unwrap();
        let mut actual = String::new();
        for byte in Sha256::digest(svg.as_bytes()) {
            write!(actual, "{byte:02x}").unwrap();
        }
        assert_eq!(actual, digest, "{name}");
        let document = Document::parse(&svg).unwrap();
        for element in document.descendants().filter(Node::is_element) {
            assert!(matches!(
                element.tag_name().name(),
                "svg" | "title" | "g" | "rect" | "path" | "circle"
            ));
        }
    }
}

fn group<'a>(document: &'a Document<'_>, id: &str) -> Node<'a, 'a> {
    document
        .descendants()
        .find(|node| node.attribute("id") == Some(id))
        .unwrap()
}

fn integer(node: Node<'_, '_>, name: &str) -> i32 {
    node.attribute(name).unwrap().parse().unwrap()
}

fn check_band(band: Node<'_, '_>) {
    let mut boxes = Vec::new();
    let mut area = [0; 3];
    let mut counts = [0; 3];
    for node in band.children().filter(Node::is_element) {
        let x = integer(node, "x");
        let y = integer(node, "y");
        let side = integer(node, "width");
        assert_eq!(side, integer(node, "height"));
        // The banner mark is half the avatar's size. Its largest square scales with it.
        assert!((1..=7).contains(&side));
        assert!(x >= 500 && x + side <= 1536);
        assert!(y >= -48 && y + side <= 48);
        for &(left, top, size) in &boxes {
            assert!(left + size < x || x + side < left || top + size < y || y + side < top);
        }
        boxes.push((x, y, side));
        let third = usize::try_from((x - 500) / 346).unwrap();
        area[third] += side * side;
        counts[third] += 1;
    }
    assert!(boxes.len() >= 450, "too few squares: {}", boxes.len());
    assert!(counts[0] < counts[1] && counts[1] < counts[2], "{counts:?}");
    assert!(
        area[0] > 0 && area[0] < area[1] && area[1] < area[2],
        "{area:?}"
    );
}

#[test]
fn both_horizontal_fields_fade_from_right_to_left_without_touching() {
    let folder = tempfile::tempdir().unwrap();
    let mut previous = [None, None];
    for options in [
        vec![],
        vec!["--seed", "0"],
        vec!["--seed", "1"],
        vec!["--seed", "18446744073709551615"],
    ] {
        generate(folder.path(), &options);
        for (bird, last) in ["profile", "flight"].into_iter().zip(&mut previous) {
            let svg = fs::read_to_string(folder.path().join(format!("banner-{bird}.svg"))).unwrap();
            let document = Document::parse(&svg).unwrap();
            for id in ["upper", "lower"] {
                check_band(group(&document, id));
            }
            let name = group(&document, "wordmark");
            assert_eq!(
                name.descendants()
                    .filter(|n| n.has_tag_name("path"))
                    .count(),
                9
            );
            let curves: Vec<_> = document
                .descendants()
                .filter_map(|n| n.attribute("d"))
                .map(str::to_owned)
                .collect();
            if let Some((old_svg, old_curves)) = last.take() {
                assert_ne!(old_svg, svg);
                assert_eq!(old_curves, curves);
            }
            *last = Some((svg, curves));
        }
    }
}

#[test]
fn png_exports_keep_the_background_and_the_transparent_cutouts() {
    let folder = tempfile::tempdir().unwrap();
    generate(folder.path(), &["--png"]);
    let read = |name| Pixmap::load_png(folder.path().join(name)).unwrap();
    for bird in ["profile", "flight"] {
        let banner = read(format!("banner-{bird}.png"));
        assert_eq!((banner.width(), banner.height()), (1536, 512));
        assert!(banner.pixels().iter().all(|pixel| pixel.alpha() == 255));
        for surface in ["light", "dark"] {
            let logo = read(format!("logo-{bird}-on-{surface}.png"));
            assert_eq!((logo.width(), logo.height()), (400, 400));
            assert_eq!(logo.pixel(0, 0).unwrap().alpha(), 0);
            let (eye, gap) = if bird == "profile" {
                ((235, 190), (250, 195))
            } else {
                ((309, 215), (316, 219))
            };
            assert_eq!(logo.pixel(eye.0, eye.1).unwrap().alpha(), 255);
            assert_eq!(logo.pixel(gap.0, gap.1).unwrap().alpha(), 0);
        }
    }
}

#[test]
fn a_file_in_place_of_the_destination_is_preserved_and_reported() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("occupied");
    fs::write(&file, "keep me").unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_precision-branding"))
        .arg("--output")
        .arg(&file)
        .output()
        .unwrap();
    assert!(!run.status.success());
    assert!(String::from_utf8_lossy(&run.stderr).contains("occupied"));
    assert_eq!(fs::read_to_string(file).unwrap(), "keep me");
}

#[test]
fn the_square_avatar_reuses_the_profile_over_a_radial_field() {
    let directory = tempfile::tempdir().unwrap();
    generate(directory.path(), &["--png"]);
    let avatar = fs::read_to_string(directory.path().join("avatar.svg")).unwrap();
    let logo = fs::read_to_string(directory.path().join("logo-profile-on-dark.svg")).unwrap();
    let document = Document::parse(&avatar).unwrap();
    let mark = Document::parse(&logo).unwrap();
    let profile = group(&document, "profile");
    let field = group(&document, "radial");
    assert!(field.range().end < profile.range().start);
    assert!(!avatar.contains("wordmark"));
    assert_eq!(
        profile
            .children()
            .filter_map(|n| n.attribute("d"))
            .collect::<Vec<_>>(),
        group(&mark, "profile")
            .children()
            .filter_map(|n| n.attribute("d"))
            .collect::<Vec<_>>()
    );
    let mut sectors = [0; 4];
    let mut near = 0;
    let mut far = 0;
    for square in field.children().filter(Node::is_element) {
        let width = integer(square, "width");
        assert_eq!(width, integer(square, "height"));
        let x = integer(square, "x") + width / 2 - 512;
        let y = integer(square, "y") + width / 2 - 512;
        let radius = (x * x + y * y).isqrt();
        assert!((160..565).contains(&radius));
        sectors[usize::from(x > 0) + 2 * usize::from(y > 0)] += width * width;
        if radius < 360 {
            near += width * width;
        }
        if radius > 440 {
            far += width * width;
        }
    }
    assert!(sectors.iter().all(|area| *area > 0));
    assert!(near > far && far > 0);
    let png = Pixmap::load_png(directory.path().join("avatar.png")).unwrap();
    assert_eq!((png.width(), png.height()), (1024, 1024));
    assert_eq!(png.pixel(0, 0).unwrap().alpha(), 255);
    assert_eq!(png.pixel(582, 492).unwrap().red(), 251);
    assert_eq!(png.pixel(612, 502).unwrap().red(), 0);
}
