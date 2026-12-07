use crate::{
	board::{Board, Planned as _},
	dump::stage::{LISTEN, MUSIC_BRAINZ, Stage},
	progress::WIDTH,
	test_support::clock::fixed,
};

const ARCHIVE: u64 = 1 << 30;

#[test]
fn what_a_dump_costs_is_laid_out_before_the_first_byte_is_fetched() {
	let clock = fixed();
	let board = Board::of(&clock, &LISTEN, &ARCHIVE).unwrap();

	for stage in LISTEN {
		drop(
			board
				.start(stage)
				.unwrap_or_else(|error| panic!("{}: {error}", stage.title())),
		);
	}
}

#[test]
fn only_the_musicbrainz_dump_ends_in_artist_relations() {
	let clock = fixed();
	let listen = Board::of(&clock, &LISTEN, &ARCHIVE).unwrap();
	let music_brainz = Board::of(&clock, &MUSIC_BRAINZ, &ARCHIVE).unwrap();

	assert!(listen.start(Stage::Relation).is_err());
	drop(music_brainz.start(Stage::Relation).unwrap());
}

#[test]
fn a_title_never_outgrows_the_column_it_is_printed_in() {
	for stage in MUSIC_BRAINZ {
		assert!(stage.title().len() <= WIDTH, "{}", stage.title());
	}
}
