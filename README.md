# PRECISION branding

The Rust generator draws the emblems, lettering and square patterns.  
The images below come from the latest verified release.

## Avatar

<img src="https://github.com/PRECISION-RE/branding/releases/latest/download/avatar.png" width="304" height="304" alt="PRECISION bird with a radial field of squares">

[SVG](https://github.com/PRECISION-RE/branding/releases/latest/download/avatar.svg) · [PNG](https://github.com/PRECISION-RE/branding/releases/latest/download/avatar.png)

## Profile

![PRECISION with the bird in profile](https://github.com/PRECISION-RE/branding/releases/latest/download/banner-profile.png)

[SVG](https://github.com/PRECISION-RE/branding/releases/latest/download/banner-profile.svg) · [PNG](https://github.com/PRECISION-RE/branding/releases/latest/download/banner-profile.png)

| For dark backgrounds | For light backgrounds |
| :---: | :---: |
| <img src="https://github.com/PRECISION-RE/branding/releases/latest/download/logo-profile-on-dark.png" width="200" alt="Profile emblem for dark backgrounds"> | <img src="https://github.com/PRECISION-RE/branding/releases/latest/download/logo-profile-on-light.png" width="200" alt="Profile emblem for light backgrounds"> |
| [SVG](https://github.com/PRECISION-RE/branding/releases/latest/download/logo-profile-on-dark.svg) · [PNG](https://github.com/PRECISION-RE/branding/releases/latest/download/logo-profile-on-dark.png) | [SVG](https://github.com/PRECISION-RE/branding/releases/latest/download/logo-profile-on-light.svg) · [PNG](https://github.com/PRECISION-RE/branding/releases/latest/download/logo-profile-on-light.png) |

## Flight

![PRECISION with the bird in flight](https://github.com/PRECISION-RE/branding/releases/latest/download/banner-flight.png)

[SVG](https://github.com/PRECISION-RE/branding/releases/latest/download/banner-flight.svg) · [PNG](https://github.com/PRECISION-RE/branding/releases/latest/download/banner-flight.png)

| For dark backgrounds | For light backgrounds |
| :---: | :---: |
| <img src="https://github.com/PRECISION-RE/branding/releases/latest/download/logo-flight-on-dark.png" width="200" alt="Flight emblem for dark backgrounds"> | <img src="https://github.com/PRECISION-RE/branding/releases/latest/download/logo-flight-on-light.png" width="200" alt="Flight emblem for light backgrounds"> |
| [SVG](https://github.com/PRECISION-RE/branding/releases/latest/download/logo-flight-on-dark.svg) · [PNG](https://github.com/PRECISION-RE/branding/releases/latest/download/logo-flight-on-dark.png) | [SVG](https://github.com/PRECISION-RE/branding/releases/latest/download/logo-flight-on-light.svg) · [PNG](https://github.com/PRECISION-RE/branding/releases/latest/download/logo-flight-on-light.png) |

## Download the artwork

The [latest release](https://github.com/PRECISION-RE/branding/releases/latest) contains all seven designs in SVG and PNG.  
The avatar measures 1024 × 1024 pixels, banners 1536 × 512 pixels and transparent logos 400 × 400 pixels.

[GitHub Actions](https://github.com/PRECISION-RE/branding/actions/workflows/branding.yml) builds the artwork on pushes to main, pull requests targeting main and manual runs.  
Only a verified build of a new generator version on main publishes a release.

## Reproduce the artwork

Run these commands from the repository root with Rust 1.101 or later.

### Generate the seven SVG files

```powershell
cargo run --locked
```

> The generator writes the files to the local `assets` directory.

### Preview both SVG and PNG

```powershell
cargo run --locked -- --png --output .artifacts/preview
```

### Change the square pattern

```powershell
cargo run --locked -- --seed 42 --output .artifacts/study
```

> The seed changes the squares while keeping the lettering and emblems fixed.

### Test the artwork

```powershell
cargo test --locked
```

> The tests check SVG fingerprints, square spacing, gradient direction and transparent cutouts.

The curves live in [bird.rs](src/artwork/bird.rs) and [wordmark.rs](src/artwork/wordmark.rs).  
Both bands use the same seeded field in [squares.rs](src/artwork/squares.rs).
