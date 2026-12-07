use std::fs;

use crate::{
	declaration::Source,
	recommend::{
		declined,
		skip::{Count, Reason, Skip},
		test_support::Ground,
	},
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
	assert!(skip.fresh(mbid(9)));

	assert_eq!(
		skip.count(),
		Count {
			declared: 2,
			declined: 2
		}
	);
}

#[test]
fn a_recording_admitted_is_shown_once_and_a_duplicate_after() {
	let mut skip = skip();

	assert_eq!(skip.admit(mbid(9)), None);
	assert_eq!(skip.admit(mbid(9)), Some(Reason::Duplicate));
}

#[test]
fn a_stale_recording_is_not_admitted() {
	let mut skip = skip();

	assert_eq!(skip.admit(mbid(1)), Some(Reason::Declared));
	assert_eq!(skip.admit(mbid(2)), Some(Reason::Declined));
}

#[test]
fn a_recording_is_seen_once_it_is_stale() {
	let mut skip = skip();

	assert!(skip.seen(mbid(1)));
	assert!(!skip.seen(mbid(9)));
	assert!(skip.fresh(mbid(9)));
	assert!(skip.seen(mbid(9)));
}

#[test]
fn the_skip_loads_what_is_declared_and_what_was_declined() {
	let ground = Ground::new("skip_load");
	ground.declare(&format!("[(s: \"{}\", q: 2, playlist: [])]", mbid(1)));
	declined::add(ground.cache(), mbid(2)).unwrap();

	let skip = Skip::load(ground.declaration(), ground.cache()).unwrap();

	assert_eq!(skip.stale(mbid(1)), Some(Reason::Declared));
	assert_eq!(skip.stale(mbid(2)), Some(Reason::Declined));
	assert_eq!(
		skip.count(),
		Count {
			declared: 1,
			declined: 1
		}
	);
}

#[test]
fn a_declaration_that_cannot_be_read_stops_the_load() {
	let ground = Ground::new("skip_load_undeclared");
	fs::remove_file(ground.declaration()).unwrap();

	let error = Skip::load(ground.declaration(), ground.cache())
		.err()
		.unwrap();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}

#[test]
fn a_declined_file_that_cannot_be_read_stops_the_load() {
	let ground = Ground::new("skip_load_undeclined");
	fs::create_dir_all(ground.cache().join("declined")).unwrap();

	let error = Skip::load(ground.declaration(), ground.cache())
		.err()
		.unwrap();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}
