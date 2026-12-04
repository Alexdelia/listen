use std::path::PathBuf;

use clap::Parser as _;

use super::command::Command;

#[derive(clap::Parser)]
#[command(about)]
#[command(args_conflicts_with_subcommands = true)]
pub(crate) struct Args {
	#[command(subcommand)]
	pub command: Option<Command>,

	#[arg(
		default_value = "listen.ron",
		help = "path to the ron file where the listens are declared"
	)]
	pub path: PathBuf,

	#[arg(
		long,
		help = "refetch metadata from musicbrainz, rewrite tags and recompute replaygain for every downloaded recording"
	)]
	pub refresh_metadata: bool,
}

pub(crate) fn parse() -> Args {
	Args::parse()
}
