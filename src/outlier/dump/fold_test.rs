use listen_index::own::Gap;

use crate::outlier::{
	cache,
	dump::{
		Held,
		fold::{absorbed, folded, merge},
		test_support::{
			Bench, DUMP, LATEST, MBID, NEWER, THROUGH, fold, held, known, play, plays, published,
		},
	},
	fetch::{Listen, ListenCount},
};

const NAME: &str = "rob";

#[test]
fn what_the_dump_counted_and_what_was_folded_onto_it_add_up() {
	let mut held = Held {
		count: ListenCount::from([(
			MBID.parse().unwrap_or_default(),
			Listen {
				artist: "UNDEAD CORPORATION".to_owned(),
				count: 30,
				track: "Fairy Dance".to_owned(),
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
				from: NEWER.to_owned(),
				to: LATEST.to_owned(),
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

	let fresh = count.get(&FRESH.parse().unwrap_or_default());
	assert_eq!(
		count
			.get(&MBID.parse().unwrap_or_default())
			.map(|listen| listen.count),
		Some(42)
	);
	assert_eq!(fresh.map(|listen| listen.count), Some(7));
	assert_eq!(
		fresh.map(|listen| listen.track.as_str()),
		Some("Fairy Dance")
	);
}

#[test]
fn a_listing_that_cannot_be_read_leaves_the_counts_standing() {
	let bench = Bench::new("dump_fold_unlisted");
	known(bench.cache(), NAME);
	let mut held = held();
	let mut err = Vec::new();

	folded(&bench.access(), &mut err, NAME, &mut held).unwrap();

	assert_eq!(held.reach(), DUMP);
	assert!(
		console::strip_ansi_codes(&String::from_utf8(err).unwrap())
			.contains("cannot read what is published, keeping the counts as they stand")
	);
	assert!(cache::dump::read(bench.cache(), NAME).unwrap().is_none());
}

#[test]
fn every_incremental_published_since_is_folded_onto_the_counts_and_cached() {
	let mut bench = Bench::new("dump_fold_published");
	let reply_list = published(bench.cache(), DUMP);
	bench.replying(reply_list);
	known(bench.cache(), NAME);
	let mut held = held();

	folded(&bench.access(), &mut Vec::new(), NAME, &mut held).unwrap();

	assert_eq!(held.reach(), LATEST);
	assert_eq!(held.through, Some(THROUGH));
	assert_eq!(plays(&held, MBID), Some(1));
	let cached = cache::dump::read(bench.cache(), NAME).unwrap().unwrap();
	assert_eq!(cached.reach(), LATEST);
	assert_eq!(plays(&cached, MBID), Some(1));
}
