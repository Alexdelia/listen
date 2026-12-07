use indicatif::ProgressDrawTarget;

use crate::sync::{
	channel::Action,
	progress::{Count, board::Board},
};

const EACH: Count = Count {
	fetch: 5,
	gain: 5,
	playlist: 5,
	rating: 5,
	remove: 5,
};

fn shown(board: &Board) -> Vec<(String, u64, Option<u64>, bool)> {
	board
		.staged_list
		.iter()
		.map(|staged| {
			(
				staged.stage.title().to_owned(),
				staged.bar.position(),
				staged.bar.length(),
				staged.bar.is_finished(),
			)
		})
		.collect()
}

fn moved_by(action: &Action) -> Vec<u64> {
	let board = Board::new(EACH, ProgressDrawTarget::hidden()).unwrap();

	board.moved(action);

	shown(&board)
		.into_iter()
		.map(|(_, position, _, _)| position)
		.collect()
}

#[test]
fn each_action_moves_its_own_bar() {
	assert_eq!(moved_by(&Action::SubmitRating(3)), [3, 0, 0, 0, 0, 0, 0]);
	assert_eq!(moved_by(&Action::RemoveFile), [0, 1, 0, 0, 0, 0, 0]);
	assert_eq!(moved_by(&Action::FetchMusicBrainz), [0, 0, 1, 0, 0, 0, 0]);
	assert_eq!(moved_by(&Action::FetchStreaming), [0, 0, 0, 1, 0, 0, 0]);
	assert_eq!(moved_by(&Action::AddMetadata), [0, 0, 0, 0, 1, 0, 0]);
	assert_eq!(moved_by(&Action::AddGain), [0, 0, 0, 0, 0, 1, 0]);
	assert_eq!(moved_by(&Action::SyncPlaylist), [0, 0, 0, 0, 0, 0, 1]);
	assert_eq!(moved_by(&Action::ReadTag), [0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn the_bars_stack_in_order_each_as_long_as_its_count() {
	let board = Board::new(
		Count {
			fetch: 1,
			gain: 2,
			playlist: 3,
			rating: 4,
			remove: 5,
		},
		ProgressDrawTarget::hidden(),
	)
	.unwrap();

	assert_eq!(
		shown(&board)
			.into_iter()
			.map(|(title, _, length, _)| (title, length))
			.collect::<Vec<_>>(),
		[
			("rating", 4),
			("remove", 5),
			("fetch", 1),
			("download", 1),
			("metadata", 1),
			("gain", 2),
			("playlist", 3),
		]
		.map(|(title, length)| (title.to_owned(), Some(length)))
	);
}

#[test]
fn only_a_bar_with_something_to_count_is_finished() {
	let board = Board::new(Count { fetch: 0, ..EACH }, ProgressDrawTarget::hidden()).unwrap();

	board.finished();

	assert_eq!(
		shown(&board)
			.into_iter()
			.map(|(_, _, _, finished)| finished)
			.collect::<Vec<_>>(),
		[true, true, false, false, false, true, true]
	);
}
