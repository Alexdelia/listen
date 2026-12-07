use indicatif::TermLike;

use crate::test_support::recording_term::RecordingTerm;

#[test]
fn nothing_is_recorded_before_anything_is_written() {
	assert_eq!(RecordingTerm::default().last(), None);
}

#[test]
fn the_last_thing_written_is_the_one_recorded() {
	let term = RecordingTerm::default();

	term.write_line("first").unwrap();
	term.write_str("second").unwrap();

	assert_eq!(term.last(), Some("second".to_owned()));
}

#[test]
fn a_clone_records_into_the_same_place() {
	let term = RecordingTerm::default();
	let shared: Box<dyn TermLike> = Box::new(term.clone());

	shared.write_line("shared").unwrap();

	assert_eq!(term.last(), Some("shared".to_owned()));
}

#[test]
fn moving_the_cursor_and_clearing_record_nothing() {
	let term = RecordingTerm::default();

	term.move_cursor_up(1).unwrap();
	term.move_cursor_down(1).unwrap();
	term.move_cursor_left(1).unwrap();
	term.move_cursor_right(1).unwrap();
	term.clear_line().unwrap();
	term.flush().unwrap();

	assert_eq!(term.last(), None);
	assert_eq!(term.width(), 80);
}

#[test]
fn blank_writes_are_not_recorded() {
	let term = RecordingTerm::default();

	term.write_str("\r").unwrap();
	term.write_line("   ").unwrap();
	term.write_line(" padded ").unwrap();
	term.write_str("   ").unwrap();

	assert_eq!(term.last(), Some("padded".to_owned()));
}
