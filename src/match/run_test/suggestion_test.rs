use listen_prompt::test_support::typing::typing;

use crate::{
	r#match::test_support::{
		Bench, RECORDING_LINE, SOUNDCLOUD, declaration_in, entry_with, linked, matched, play,
		play_on, recording_with,
	},
	test_support::Scratch,
	world::test_support::RefusingOn,
};

#[test]
fn a_declared_recording_is_suggested_once_its_q_is_said() {
	let bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());

	let played = play_on("declared_kept", &bench, "", false, &entry_with("2"));

	assert!(played.declared.unwrap());
	assert_eq!(played.suggested, [Some(SOUNDCLOUD.to_owned())]);
	assert_eq!(bench.suggested.ended(), ["attached"]);
}

#[test]
fn what_the_suggestion_says_lands_on_out_after_the_declare() {
	let mut bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());
	bench.suggested.said = Some("suggested");

	let played = play("suggestion_said", &bench, "", false);

	assert!(played.declared.unwrap());
	assert_eq!(
		played.out,
		format!("{RECORDING_LINE}soundcloud link already on musicbrainz\nsuggested\n")
	);
}

#[test]
fn a_suggestion_that_cannot_be_written_fails_the_match() {
	let mut bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());
	bench.suggested.said = Some("suggested");
	let scratch = Scratch::new("suggestion_refused");
	let (_keyboard, term) = typing("").expect("the keystroke is typed");

	let (declared, suggested) = matched(
		&bench,
		&declaration_in(&scratch),
		&mut RefusingOn("suggested"),
		&term,
		false,
	);

	assert_eq!(declared.unwrap_err().to_string(), "refused");
	assert_eq!(suggested, [Some(SOUNDCLOUD.to_owned())]);
}
