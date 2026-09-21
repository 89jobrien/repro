//! Command-line interface for reproducible image builds and OCI tarball analysis.

use repro::builder;
use repro::display;
use repro::oci;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "repro", about = "Reproducible container image builder")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Perform a reproducible container image build
    Build(Box<BuildArgs>),
    /// Analyze an OCI image tarball
    Analyze(AnalyzeArgs),
}

#[derive(Parser)]
struct BuildArgs {
    /// Path to the build context
    context: String,

    /// Container runtime (docker or podman)
    #[arg(long, value_parser = ["docker", "podman"])]
    runtime: Option<String>,

    /// Date/time in ISO format for image layer timestamps
    #[arg(long)]
    datetime: Option<String>,

    /// BuildKit container image (NAME:TAG@DIGEST)
    #[arg(long)]
    buildkit_image: Option<String>,

    /// Unix timestamp for image layer timestamps
    #[arg(long, alias = "sde")]
    source_date_epoch: Option<i64>,

    /// Do not use cached images
    #[arg(long)]
    no_cache: bool,

    /// Run BuildKit in rootless mode (Podman only)
    #[arg(long)]
    rootless: bool,

    /// Pathname of a Dockerfile
    #[arg(short = 'f', long)]
    file: Option<String>,

    /// Path to save OCI tarball
    #[arg(short = 'o', long, default_value = "image.tar")]
    output: Option<String>,

    /// Tag the built image
    #[arg(short = 't', long)]
    tag: Option<String>,

    /// Set build-time variables (ARG=VALUE)
    #[arg(long = "build-arg")]
    build_arg: Vec<String>,

    /// Append annotation to the image (KEY=VALUE)
    #[arg(long)]
    annotation: Vec<String>,

    /// Set platform for the image
    #[arg(long)]
    platform: Option<String>,

    /// Extra arguments for BuildKit (Podman only)
    #[arg(long)]
    buildkit_args: Option<String>,

    /// Extra arguments for Docker Buildx (Docker only)
    #[arg(long)]
    buildx_args: Option<String>,

    /// Print commands without executing
    #[arg(long)]
    dry: bool,
}

#[derive(Parser)]
struct AnalyzeArgs {
    /// Path to OCI image tarball
    tarball: PathBuf,

    /// Expected digest to verify against
    #[arg(long)]
    expected_image_digest: Option<String>,

    /// Show full file contents
    #[arg(long)]
    show_contents: bool,
}

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("completions") {
        clap_complete::generate(
            clap_complete_nushell::Nushell,
            &mut Cli::command(),
            "repro",
            &mut std::io::stdout(),
        );
        return Ok(());
    }
    init_tracing();
    let cli = Cli::parse();
    match cli.command {
        Commands::Build(args) => run_build(*args),
        Commands::Analyze(args) => run_analyze(args),
    }
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();
}

fn run_build(args: BuildArgs) -> Result<()> {
    let dry = args.dry;
    let params = builder::BuildParams {
        context: args.context,
        runtime: args.runtime,
        source_date_epoch: args.source_date_epoch,
        datetime: args.datetime,
        buildkit_image: args.buildkit_image,
        no_cache: args.no_cache,
        rootless: args.rootless,
        file: args.file,
        output: args.output,
        tag: args.tag,
        build_args: args.build_arg,
        annotations: args.annotation,
        platform: args.platform,
        buildkit_args: args.buildkit_args,
        buildx_args: args.buildx_args,
    };
    if dry {
        builder::Builder::dry(params)?.build()
    } else {
        builder::Builder::new(params)?.build()
    }
}

fn run_analyze(args: AnalyzeArgs) -> Result<()> {
    let parsed = oci::parse_tarball(&args.tarball)?;
    display::print_info(&parsed, args.show_contents);
    if let Some(ref expected) = args.expected_image_digest {
        oci::verify_digest(&parsed, expected)?;
    }
    Ok(())
}
