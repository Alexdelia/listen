use crate::{
	declaration::Source,
	recommend::skip::{Count, Reason, Skip},
};

fn mbid(byte: u8) -> Source {
	Source::from_bytes([byte; 16])
}

fn skip() -> Skip {
	Skip::new(
		[mbid(1), mbid(3)].into_iter().collect(),
		[mbid(2), mbid(3)].into_iter().collect(),
	)
}

#[test]
fn a_declared_recording_is_stale_as_declared() {
	assert_eq!(skip().stale(mbid(1)), Some(Reason::Declared));
}

#[test]
fn a_declined_recording_is_stale_as_declined() {
	assert_eq!(skip().stale(mbid(2)), Some(Reason::Declined));
}

#[test]
fn a_recording_both_declared_and_declined_is_stale_as_declared() {
	assert_eq!(skip().stale(mbid(3)), Some(Reason::Declared));
}

#[test]
fn a_recording_shown_once_is_a_duplicate_the_second_time() {
	let mut skip = skip();

	assert!(skip.fresh(mbid(9)));
	assert_eq!(skip.stale(mbid(9)), Some(Reason::Duplicate));
	assert!(!skip.fresh(mbid(9)));
}

#[test]
fn the_count_is_what_was_loaded_not_what_was_shown() {
	let mut skip = skip();
	skip.fresh(mbid(9));

	assert_eq!(
		skip.count(),
		Count {
			declared: 2,
			declined: 2
		}
	);
}
