use crate::declaration::Source;

pub(crate) const GRANULARITY: f64 = 1.5;
pub(crate) const POPULARITY_DAMP: f32 = 1.0 / 3.0;

#[derive(clap::Args, serde::Serialize)]
pub(crate) struct IslandArg {
	#[arg(
		long,
		display_order = 9,
		help = "disable the block of known artists already declared, or related to one"
	)]
	pub allow_known_artist: bool,
	#[arg(
		long,
		display_order = 6,
		help = "ask after every recommendation whether the next one stays on the same island"
	)]
	pub ask: bool,
	#[arg(
		long,
		display_order = 10,
		help = "print how well source forecast predicts the q of past recommendations, recommend nothing"
	)]
	pub backtest: bool,
	#[arg(
		long,
		display_order = 8,
		help = "build one island out of every declared recording tagged with this local mp3 genre"
	)]
	pub genre: Vec<String>,
	#[arg(
		long,
		default_value_t = GRANULARITY,
		display_order = 4,
		help = "island granularity, higher splits broad islands into narrower ones"
	)]
	pub granularity: f64,
	#[arg(
		long,
		display_order = 5,
		help = "pin the stream to the islands whose name contains this"
	)]
	pub island: Option<String>,
	#[arg(
		long,
		default_value_t = POPULARITY_DAMP,
		display_order = 3,
		help = "how hard to damp how many listeners already play it"
	)]
	pub popularity_damp: f32,
	#[arg(
		long,
		display_order = 7,
		help = "build one island out of these declared recordings instead of detecting islands"
	)]
	pub seed: Vec<Source>,
}
