use std::{cmp::Reverse, collections::HashMap};

use chrono::NaiveDate;

use crate::{
	args::RecommendSort,
	declaration::Source,
	recommend::recommendation::{Origin, Recommendation},
};

use super::{catalogue::Catalogue, payload::Popularity};

struct Listened {
	mbid: Source,
	listen: u64,
	user: u64,
	released: Option<NaiveDate>,
}

pub(super) fn rank(
	sort: RecommendSort,
	catalogue: &Catalogue,
	popularity: Vec<Popularity>,
) -> Vec<Recommendation> {
	let count = popularity
		.into_iter()
		.map(|entry| (entry.recording_mbid, entry))
		.collect::<HashMap<_, _>>();

	let mut listened = catalogue
		.recording
		.iter()
		.map(|mbid| {
			let found = count.get(mbid);

			Listened {
				mbid: *mbid,
				listen: found
					.and_then(|found| found.total_listen_count)
					.unwrap_or_default(),
				user: found
					.and_then(|found| found.total_user_count)
					.unwrap_or_default(),
				released: catalogue.released.get(mbid).copied(),
			}
		})
		.collect::<Vec<_>>();

	match sort {
		RecommendSort::Popularity => {
			listened.retain(|entry| entry.listen > 0);
			listened.sort_unstable_by_key(most_listened);
		}
		RecommendSort::Newest => listened.sort_unstable_by_key(newest_released),
	}

	listened
		.into_iter()
		.zip(0..)
		.map(|(entry, position)| Recommendation {
			mbid: entry.mbid,
			origin: Origin::ListenCount {
				listen: entry.listen,
				user: entry.user,
				released: entry.released,
				position,
			},
		})
		.collect()
}

const fn most_listened(entry: &Listened) -> Reverse<u64> {
	Reverse(entry.listen)
}

const fn newest_released(entry: &Listened) -> (Reverse<Option<NaiveDate>>, Reverse<u64>) {
	(Reverse(entry.released), Reverse(entry.listen))
}
