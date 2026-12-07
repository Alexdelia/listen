use crate::args::{GRANULARITY, IslandArg, POPULARITY_DAMP, RecommendSort, RecommendSource};
use crate::recommend::request::Request;

pub(in crate::recommend) fn plain_arg() -> IslandArg {
	IslandArg {
		allow_known_artist: false,
		ask: false,
		backtest: false,
		genre: Vec::new(),
		granularity: GRANULARITY,
		island: None,
		popularity_damp: POPULARITY_DAMP,
		seed: Vec::new(),
	}
}

pub(in crate::recommend) const fn request<'request>(
	arg: &'request IslandArg,
	source: RecommendSource,
	target: Option<&'request str>,
) -> Request<'request> {
	Request {
		arg,
		sort: RecommendSort::Popularity,
		source,
		target,
		trace: None,
		unlistened: false,
	}
}
