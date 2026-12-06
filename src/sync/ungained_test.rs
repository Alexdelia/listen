use std::sync::Arc;

use id3::{Tag, TagLike as _, Version, frame::ExtendedText};
use listen_process::test_support::Script;

use crate::{
	library::recording::path_in,
	sync::{
		test_support::{exited, source, tagged},
		ungained::ungained,
	},
	test_support::Scratch,
	world::test_support::Refusing,
};

fn gained(scratch: &Scratch, number: u128) {
	tagged(scratch.path(), source(number), "a title", "an artist");
	let path = path_in(scratch.path(), source(number));
	let mut tag = Tag::read_from_path(&path).unwrap();
	drop(tag.add_frame(ExtendedText {
		description: String::from("REPLAYGAIN_TRACK_GAIN"),
		value: String::from("-4.90 dB"),
	}));
	tag.write_to_path(&path, Version::Id3v24).unwrap();
}

#[test]
fn only_kept_recordings_carrying_no_gain_are_left_to_gain() {
	let scratch = Scratch::new("ungained_kept");
	tagged(scratch.path(), source(1), "a title", "an artist");
	gained(&scratch, 2);
	let script = Arc::new(Script::new(vec![exited(0, b"rsgain 3")]));
	let mut err = Vec::new();

	let left = ungained(
		script.as_ref(),
		&mut err,
		scratch.path(),
		vec![source(1), source(2)],
	)
	.unwrap();

	assert_eq!(left, Some(vec![path_in(scratch.path(), source(1))]));
	assert_eq!(err, Vec::<u8>::new());
}

#[test]
fn without_rsgain_nothing_is_left_to_gain_and_it_is_said() {
	let scratch = Scratch::new("ungained_no_rsgain");
	let mut err = Vec::new();

	let left = ungained(
		&Script::new(Vec::new()),
		&mut err,
		scratch.path(),
		vec![source(1)],
	)
	.unwrap();

	assert_eq!(left, None);
	let said = String::from_utf8(err).unwrap();
	assert!(said.contains("no replaygain is written this run"), "{said}");
}

#[test]
fn a_missing_rsgain_that_cannot_be_said_is_an_error() {
	let scratch = Scratch::new("ungained_refused");

	let error = ungained(
		&Script::new(Vec::new()),
		&mut Refusing,
		scratch.path(),
		Vec::new(),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}
