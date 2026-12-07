use std::collections::HashSet;

use crate::{
	declaration::Source,
	outlier::{
		analyze::undeclared::undeclared,
		fetch::{Listen, ListenCount},
	},
};

fn play(count: u32, track: &str, artist: &str) -> Listen {
	Listen {
		artist: artist.to_owned(),
		count,
		track: track.to_owned(),
	}
}

#[test]
fn the_listens_nothing_consumed_come_most_listened_first() {
	let count = ListenCount::from([
		(Source::from_u128(1), play(2, "Hurt", "Johnny Cash")),
		(
			Source::from_u128(2),
			play(9, "Fairy Dance", "UNDEAD CORPORATION"),
		),
		(
			Source::from_u128(3),
			play(5, "Gnossienne no. 1", "Otto Tolonen"),
		),
	]);

	let rest = undeclared(&count, &HashSet::new());

	assert_eq!(
		rest.iter().map(|each| each.listen).collect::<Vec<_>>(),
		[9, 5, 2]
	);
	assert_eq!(rest[0].mbid, Source::from_u128(2));
	assert_eq!(rest[0].track, "Fairy Dance");
	assert_eq!(rest[0].artist, "UNDEAD CORPORATION");
}

#[test]
fn a_consumed_listen_is_not_undeclared() {
	let consumed_mbid = Source::from_u128(1);
	let count = ListenCount::from([
		(consumed_mbid, play(2, "Hurt", "Johnny Cash")),
		(
			Source::from_u128(2),
			play(9, "Fairy Dance", "UNDEAD CORPORATION"),
		),
	]);

	let rest = undeclared(&count, &HashSet::from([&consumed_mbid]));

	assert_eq!(rest.len(), 1);
	assert_eq!(rest[0].mbid, Source::from_u128(2));
}
