use clap::Parser;

fn main() -> anyhow::Result<()> {
    let cli = dockerdiff::cli::Args::parse();
    cli.run()
}
