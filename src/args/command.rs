use super::{island::IslandArg, recommend_sort::RecommendSort, recommend_source::RecommendSource};
use crate::declaration::Source;

const LIMIT: usize = 50;

#[derive(clap::Subcommand)]
pub(crate) enum Command {
	#[command(about = "find the exact music.youtube.com match for a musicbrainz.org recording")]
	Match {
		#[arg(help = "musicbrainz.org recording MBID")]
		mbid: Source,
	},
	#[command(
		about = "compare declared q against listen counts, off the unpacked dump or listenbrainz api"
	)]
	Outlier {
		#[arg(help = "listenbrainz.org username, cached and optional after the first use")]
		username: Option<String>,
		#[arg(short, long, help = "refetch listen stats instead of using the cache")]
		refresh: bool,
		#[arg(
			short,
			long,
			help = "review each outlier and apply a new q to the ron file"
		)]
		interactive: bool,
		#[arg(
			long,
			help = "read the capped listenbrainz api stats even when a listen dump is unpacked"
		)]
		api: bool,
	},
	#[command(about = "resolve listenbrainz recommendations to matches and append new ones")]
	Recommend {
		#[arg(help = "listenbrainz.org username, or a musicbrainz.org artist MBID")]
		target: Option<String>,
		#[arg(
			short,
			long,
			display_order = 0,
			help = "skip recommendations already listened to"
		)]
		unlistened: bool,
		#[arg(
			short,
			long,
			value_enum,
			default_value_t = RecommendSource::All,
			display_order = 1,
			help = "which listenbrainz recommendation to walk through"
		)]
		source: RecommendSource,
		#[arg(
			long,
			value_enum,
			default_value_t = RecommendSort::Popularity,
			display_order = 2,
			help = "in which order to walk the recordings of an artist"
		)]
		sort: RecommendSort,
		#[command(flatten)]
		island: IslandArg,
		#[arg(
			long,
			conflicts_with_all = ["ask", "backtest"],
			display_order = 11,
			help = "print the recommendations as json instead of walking them, write nothing, ask nothing"
		)]
		json: bool,
		#[arg(
			long,
			requires = "json",
			default_value_t = LIMIT,
			display_order = 12,
			help = "how many recommendations --json lists"
		)]
		limit: usize,
	},
	#[command(
		name = "completion",
		about = "print the shell completion script for this command and its nix dev shell wrapper"
	)]
	ShellCompletion {
		#[arg(value_enum, default_value_t = clap_complete::Shell::Bash)]
		shell: clap_complete::Shell,
	},
}
