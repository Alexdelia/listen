use listen_index::{Index, Meta};

use crate::{
	args::IslandArg,
	declaration::{Entry, Q},
	recommend::local::Local,
};

use super::mbid::mbid;

pub(in crate::recommend::forecast) fn arg(allow_known_artist: bool) -> IslandArg {
	IslandArg {
		allow_known_artist,
		ask: false,
		backtest: false,
		genre: Vec::new(),
		granularity: 1.5,
		island: None,
		popularity_damp: 1.0,
		seed: Vec::new(),
	}
}

pub(in crate::recommend::forecast) fn local(
	db: duckdb::Connection,
	declared: &[(u32, Q)],
) -> Local {
	Local {
		entry: declared
			.iter()
			.map(|&(recording, quality)| Entry {
				s: mbid(recording),
				q: quality,
				playlist: Vec::new(),
			})
			.collect(),
		index: Index {
			db,
			meta: Meta {
				absorbed: 0,
				built: String::new(),
				dump: String::new(),
				gap: Vec::new(),
				own: None,
				reached: None,
				recording: 0,
				through: None,
				user: 0,
				user_listen: 0,
			},
		},
	}
}
