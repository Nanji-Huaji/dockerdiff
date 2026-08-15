use clap::{Parser, Subcommand};
use crate::diff::engine;
use crate::image::reader;

#[derive(Parser)]
#[command(name = "dockerdiff", about = "Docker image incremental update tool")]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Generate a delta package from two Docker images
    Diff {
        /// Path to the v1 (base) image tar
        #[arg(short, long)]
        base: String,

        /// Path to the v2 (target) image tar
        #[arg(short, long)]
        target: String,

        /// Output path for the delta package
        #[arg(short, long, default_value = "diff.delta")]
        output: String,
    },

    /// Apply a delta package to a base image to produce v2
    Patch {
        /// Path to the v1 (base) image tar
        #[arg(short, long)]
        base: String,

        /// Path to the delta package
        #[arg(short, long)]
        delta: String,

        /// Output path for the reconstructed v2 image tar
        #[arg(short, long, default_value = "v2.tar")]
        output: String,
    },
}

impl Args {
    pub fn run(self) -> anyhow::Result<()> {
        match self.command {
            Command::Diff { base, target, output } => {
                println!("[diff] base={base}, target={target}, output={output}");
                let base_image = reader::parse_image(&base)?;
                let target_image = reader::parse_image(&target)?;
                let delta = engine::generate_delta(base_image, target_image)?;
                std::fs::write(&output, delta.to_bytes())?;
                println!("Delta package written to {}", output);

            }
            Command::Patch { base, delta, output } => {
                let base_image = reader::parse_image(&base)?;
                let delta_bytes = std::fs::read(&delta)?;
                let delta_package = crate::diff::format::DeltaPackage::from_bytes(&delta_bytes)?;
                crate::patch::applier::apply_delta(
                    &base_image,
                    delta_package,
                    std::path::Path::new(&output),
                )?;
                println!("Patched image written to {}", output);
            }
        }
        Ok(())
    }
}
