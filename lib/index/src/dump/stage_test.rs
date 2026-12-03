use listen_clock::Wall;

use crate::{
	board::{Board, Planned},
	dump::stage::{LISTEN, MUSIC_BRAINZ, Stage},
	progress::WIDTH,
};

#[test]
fn what_a_dump_costs_is_laid_out_before_the_first_byte_is_fetched() {
	let board = Board::of(&Wall, &LISTEN, &(1 << 30)).unwrap_or_else(|_| unreachable!());

	for stage in LISTEN {
		assert!(board.start(stage).is_ok(), "{}", stage.title());
	}
}

#[test]
fn only_the_musicbrainz_dump_ends_in_artist_relations() {
	let listen = Board::of(&Wall, &LISTEN, &(1 << 30)).unwrap_or_else(|_| unreachable!());
	let music_brainz =
		Board::of(&Wall, &MUSIC_BRAINZ, &(1 << 30)).unwrap_or_else(|_| unreachable!());

	assert!(listen.start(Stage::Relation).is_err());
	assert!(music_brainz.start(Stage::Relation).is_ok());
}

#[test]
fn a_title_never_outgrows_the_column_it_is_printed_in() {
	for stage in MUSIC_BRAINZ {
		assert!(stage.title().len() <= WIDTH, "{}", stage.title());
	}
}
