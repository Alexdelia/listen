use listen_index::own::Gap;

use crate::outlier::{
	dump::{
		Held,
		fold::{absorbed, merge},
		test_support::{LATEST, MBID, NEWER, THROUGH, fold, held, play, plays},
	},
	fetch::{Listen, ListenCount},
};

#[test]
fn what_the_dump_counted_and_what_was_folded_onto_it_add_up() {
	let mut held = Held {
		count: ListenCount::from([(
			MBID.parse().unwrap_or_default(),
			Listen {
				count: 30,
				track: "Fairy Dance".to_string(),
				artist: "UNDEAD CORPORATION".to_string(),
			},
		)]),
		..held()
	};

	absorbed(&mut held, fold(LATEST, 5, Vec::new()));

	assert_eq!(plays(&held, MBID), Some(35));
}

#[test]
fn every_incremental_lands_on_the_count_as_it_is_read_not_once_the_chain_is_over() {
	let mut held = held();

	absorbed(&mut held, fold(NEWER, 40, Vec::new()));

	assert_eq!(held.reach(), NEWER);
	assert_eq!(held.through, Some(THROUGH));
	assert_eq!(plays(&held, MBID), Some(40));

	absorbed(
		&mut held,
		fold(
			LATEST,
			2,
			vec![Gap {
				from: NEWER.to_string(),
				to: LATEST.to_string(),
			}],
		),
	);

	assert_eq!(held.reach(), LATEST);
	assert_eq!(plays(&held, MBID), Some(42));
	assert_eq!(held.gap.len(), 1);
}

#[test]
fn what_an_incremental_adds_lands_on_the_count_the_dump_left() {
	const FRESH: &str = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";

	let mut count = ListenCount::new();
	merge(&mut count, vec![play(MBID, 40)]);
	merge(&mut count, vec![play(MBID, 2), play(FRESH, 7)]);

	assert_eq!(
		count
			.get(&MBID.parse().unwrap_or_default())
			.map(|l| l.count),
		Some(42)
	);
	assert_eq!(
		count
			.get(&FRESH.parse().unwrap_or_default())
			.map(|l| l.count),
		Some(7)
	);
	assert_eq!(
		count
			.get(&FRESH.parse().unwrap_or_default())
			.map(|l| l.track.clone()),
		Some("Fairy Dance".to_string())
	);
}
