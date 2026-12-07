use listen_index::own::{self, Gap};

use crate::outlier::{dump::Held, fetch::ListenCount};

pub(in crate::outlier::dump) const DUMP: &str = "2026-07-12 00:00:04.001868+00:00";
pub(in crate::outlier::dump) const LATEST: &str = "2026-08-22 00:00:02.641933+00:00";
pub(in crate::outlier::dump) const MBID: &str = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
pub(in crate::outlier::dump) const NEWER: &str = "2026-08-16 00:00:03.000000+00:00";
pub(in crate::outlier::dump) const THROUGH: u32 = 2636;

pub(in crate::outlier::dump) fn fold(reached: &str, plays: u32, gap: Vec<Gap>) -> own::Fold {
	own::Fold {
		covered: 0,
		gap,
		play: vec![play(MBID, plays)],
		reached: reached.to_owned(),
		through: THROUGH,
	}
}

pub(in crate::outlier::dump) fn held() -> Held {
	Held {
		count: ListenCount::new(),
		covered: 1_783_814_404,
		dump: DUMP.to_owned(),
		fold: Some(ListenCount::new()),
		gap: Vec::new(),
		reached: String::new(),
		through: None,
	}
}

pub(in crate::outlier::dump) fn play(mbid: &str, plays: u32) -> own::Play {
	own::Play {
		artist: "UNDEAD CORPORATION".to_owned(),
		mbid: mbid.parse().unwrap_or_default(),
		plays,
		track: "Fairy Dance".to_owned(),
	}
}

pub(in crate::outlier::dump) fn plays(held: &Held, mbid: &str) -> Option<u32> {
	held.counted()
		.get(&mbid.parse().unwrap_or_default())
		.map(|listen| listen.count)
}
