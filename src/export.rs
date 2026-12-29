//! Write scalable artwork and optional raster copies of the same paths.

use crate::artwork;
use resvg::{tiny_skia, usvg};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub(crate) enum ExportError {
    #[error("Could not create {path}: {source}")]
    Directory {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("Could not write {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("Could not parse {path}: {source}")]
    Vector { path: PathBuf, source: usvg::Error },
    #[error("Invalid canvas size for {path}")]
    Canvas { path: PathBuf },
    #[error("Could not render {path}: {source}")]
    Raster {
        path: PathBuf,
        source: png::EncodingError,
    },
}

pub(crate) fn generate(output: &Path, seed: u64, png: bool) -> Result<(), ExportError> {
    fs::create_dir_all(output).map_err(|source| ExportError::Directory {
        path: output.to_owned(),
        source,
    })?;
    write_asset(output, "avatar", &artwork::avatar(seed), png)?;
    for bird in artwork::BIRDS {
        let name = bird.name;
        let banner = artwork::banner(bird, seed);
        write_asset(output, &format!("banner-{name}"), &banner, png)?;
        for (surface, ink) in artwork::SURFACES {
            let logo = artwork::logo(bird, ink);
            write_asset(output, &format!("logo-{name}-on-{surface}"), &logo, png)?;
        }
    }
    Ok(())
}

fn write_asset(output: &Path, name: &str, svg: &str, png: bool) -> Result<(), ExportError> {
    let path = output.join(format!("{name}.svg"));
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).map_err(|source| {
        ExportError::Vector {
            path: path.clone(),
            source,
        }
    })?;
    fs::write(&path, svg).map_err(|source| ExportError::Write { path, source })?;
    if png {
        let path = output.join(format!("{name}.png"));
        let size = tree.size().to_int_size();
        let mut pixels = tiny_skia::Pixmap::new(size.width(), size.height())
            .ok_or_else(|| ExportError::Canvas { path: path.clone() })?;
        resvg::render(
            &tree,
            tiny_skia::Transform::identity(),
            &mut pixels.as_mut(),
        );
        pixels
            .save_png(&path)
            .map_err(|source| ExportError::Raster { path, source })?;
    }
    Ok(())
}
