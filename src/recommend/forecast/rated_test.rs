use std::fs;

use crate::{
	declaration::{Entry, Quality, Source},
	recommend::forecast::{rated::of, test_support::Scratch},
};

fn entry(byte: u8, quality: Quality) -> Entry {
	Entry {
		source: Source::from_bytes([byte; 16]),
		quality,
		playlist: Vec::new(),
	}
}

fn shown(byte: u8) -> String {
	format!(
		r#"{{"mbid":"{}","island":"x"}}"#,
		Source::from_bytes([byte; 16])
	)
}

#[test]
fn a_shown_pick_now_declared_is_rated_at_its_declared_q() {
	let scratch = Scratch::new("rated_shown");
	let island = scratch.path().join("island.jsonl");
	let forecast = scratch.path().join("forecast.jsonl");
	fs::write(&island, [shown(1), shown(2)].join("\n")).unwrap();
	fs::write(&forecast, shown(3)).unwrap();

	let rated = of(
		&[entry(1, 3), entry(3, 0), entry(9, 4)],
		&[island, forecast],
	)
	.unwrap();

	assert_eq!(
		rated,
		vec![
			(Source::from_bytes([1; 16]), 3),
			(Source::from_bytes([3; 16]), 0)
		]
	);
}

#[test]
fn a_missing_log_or_an_unreadable_line_is_skipped() {
	let scratch = Scratch::new("rated_broken");
	let broken = scratch.path().join("broken.jsonl");
	fs::write(&broken, ["not json".to_owned(), shown(1)].join("\n")).unwrap();
	let missing = scratch.path().join("missing.jsonl");

	let rated = of(&[entry(1, 2)], &[broken, missing]).unwrap();

	assert_eq!(rated, vec![(Source::from_bytes([1; 16]), 2)]);
}

#[test]
fn a_log_that_cannot_be_read_fails_the_rating() {
	let scratch = Scratch::new("rated_unreadable");

	let error = of(&[entry(1, 2)], &[scratch.path().to_path_buf()]).unwrap_err();

	assert!(error.to_string().contains("cannot read"), "{error}");
}
