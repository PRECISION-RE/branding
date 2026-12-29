# PRECISION branding

The Rust generator draws both emblems, the nine letters and the two fields of squares as vector paths and shapes.  
All geometry, colors and square placement are defined in Rust.  
The SVGs in `assets` are generated outputs and can be rebuilt in an empty directory without fonts or source images.

## Avatar

<img src="assets/avatar.svg" width="304" height="304" alt="PRECISION bird with a radial field of squares">

## Profile

![PRECISION with the bird in profile](assets/banner-profile.svg)

[Logo on dark backgrounds](assets/logo-profile-on-dark.svg) · [Logo on light backgrounds](assets/logo-profile-on-light.svg)

## Flight

![PRECISION with the bird in flight](assets/banner-flight.svg)

[Logo on dark backgrounds](assets/logo-flight-on-dark.svg) · [Logo on light backgrounds](assets/logo-flight-on-light.svg)

## Download the artwork

Open a [branding run](https://github.com/PRECISION-RE/branding/actions/workflows/branding.yml) and download the archive under **Artifacts**.  
Each push to main, pull request targeting main or manual run produces seven SVG and PNG pairs.

## Reproduce the artwork

Run these commands from the repository root with Rust 1.101 or later.

| Command | Result |
| --- | --- |
| `cargo run --locked` | Rebuilds the seven SVG files in `assets`. |
| `cargo run --locked -- --png --output .artifacts/preview` | Writes SVG and PNG files to a separate preview directory. |
| `cargo run --locked -- --seed 42 --output .artifacts/study` | Changes the squares while keeping the letterforms and emblems fixed. |
| `cargo test --locked` | Checks the committed SVGs, square spacing, gradient direction and transparent cutouts. |

The avatar measures 1024 × 1024 pixels, banners 1536 × 512 pixels and transparent logos 400 × 400 pixels.  
Use the SVGs for other sizes.

The curves live in [bird.rs](src/artwork/bird.rs) and [wordmark.rs](src/artwork/wordmark.rs).  
Both bands use the same seeded field in [squares.rs](src/artwork/squares.rs).

<!-- Artwork from https://github.com/PRECISION-RE/branding/actions/runs/52441764726 at 9d65dfe2e548f40cd06024d47cd7389ea917a0bf -->
