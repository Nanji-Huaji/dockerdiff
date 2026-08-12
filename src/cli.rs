use clap::{Parser, Subcommand};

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
                println!("  (not yet implemented)");
            }
            Command::Patch { base, delta, output } => {
                println!("[patch] base={base}, delta={delta}, output={output}");
                println!("  (not yet implemented)");
            }
        }
        Ok(())
    }
}
