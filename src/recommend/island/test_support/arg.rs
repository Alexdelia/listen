use crate::args::{GRANULARITY, IslandArg, POPULARITY_DAMP};

pub(in crate::recommend::island) fn arg() -> IslandArg {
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
