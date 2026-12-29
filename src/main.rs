//! Build the PRECISION identity from curves and a seeded square pattern.

mod artwork;
mod export;

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(version, about)]
struct Arguments {
    /// Directory for the generated assets.
    #[arg(long, env = "PRECISION_BRANDING_OUTPUT", default_value = "assets")]
    output: PathBuf,

    /// Select a reproducible arrangement of squares for the avatar and both banners.
    #[arg(long, env = "PRECISION_BRANDING_SEED", default_value_t = artwork::DEFAULT_SEED)]
    seed: u64,

    /// Also render a PNG beside each SVG.
    #[arg(long, env = "PRECISION_BRANDING_PNG")]
    png: bool,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    match export::generate(&arguments.output, arguments.seed, arguments.png) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
