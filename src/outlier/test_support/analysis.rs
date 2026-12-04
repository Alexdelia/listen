use std::collections::BTreeMap;

use crate::{
	declaration::Source,
	outlier::analyze::{Analysis, Record, Undeclared},
};

pub(in crate::outlier) fn record(mbid: Source) -> Record {
	Record {
		days: 10,
		declared: 4,
		listen: 3,
		mbid,
		observed: 2,
		rate: 0.3,
	}
}

pub(in crate::outlier) fn undeclared(count: usize) -> Vec<Undeclared> {
	(0..count)
		.map(|index| Undeclared {
			artist: "UNDEAD CORPORATION".to_owned(),
			listen: 9,
			mbid: Source::from_u128(u128::try_from(index).unwrap_or_default()),
			track: "Fairy Dance".to_owned(),
		})
		.collect()
}

pub(in crate::outlier) fn analysis(outlier: Vec<Record>, undeclared: Vec<Undeclared>) -> Analysis {
	Analysis {
		declared: 5,
		declared_per_q: BTreeMap::from([(1, 2), (4, 3)]),
		matched: 3,
		median: BTreeMap::from([(1, 0.1), (4, 1.0)]),
		outlier,
		undeclared,
	}
}
