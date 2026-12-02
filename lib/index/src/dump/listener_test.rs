use crate::dump::{
	listener::{Published, lined, needle, published_of, unread},
	rsync,
};

const LINE: &str = r#"{"user_id":35598,"user_name":"Alexdelia","timestamp":1787362067,"track_metadata":{"track_name":"Fairy Dance","artist_name":"UNDEAD CORPORATION"}}"#;
const OTHER: &str = r#"{"user_id":123,"user_name":"someone","timestamp":1787362067,"track_metadata":{"track_name":"SWIM","artist_name":"BTS"}}"#;

fn lines(line: &[&str]) -> String {
	format!("{}\n", line.join("\n"))
}

#[test]
fn a_listen_dumped_under_a_name_gives_the_number_it_was_listened_under() {
	assert_eq!(
		lined(lines(&[OTHER, LINE]).as_bytes(), "Alexdelia").unwrap_or_default(),
		Some(35598)
	);
}

#[test]
fn a_name_nobody_listened_under_is_named_by_nothing() {
	assert_eq!(
		lined(lines(&[OTHER, LINE]).as_bytes(), "nobody").unwrap_or_default(),
		None
	);
}

#[test]
fn a_name_another_name_merely_starts_with_is_not_a_match() {
	assert_eq!(
		lined(lines(&[LINE]).as_bytes(), "Alexdel").unwrap_or_default(),
		None
	);
}

#[test]
fn a_line_that_is_no_listen_is_read_past() {
	assert_eq!(
		lined(
			lines(&["not json at all", OTHER, LINE]).as_bytes(),
			"Alexdelia"
		)
		.unwrap_or_default(),
		Some(35598)
	);
}

#[test]
fn a_name_carrying_what_json_escapes_is_looked_for_as_it_is_written() {
	assert_eq!(
		needle(r#"quo"te"#).unwrap_or_default(),
		r#""user_name":"quo\"te""#
	);
}

#[test]
fn a_dump_published_past_the_one_already_read_is_read_in_turn() {
	assert!(unread(
		&Published {
			url: String::new(),
			size: 0,
			reach: 20_260_823_000_003,
		},
		Some(20_260_822_000_003)
	));
}

#[test]
fn a_dump_no_newer_than_the_one_already_read_is_left_alone() {
	assert!(!unread(
		&Published {
			url: String::new(),
			size: 0,
			reach: 20_260_822_000_003,
		},
		Some(20_260_822_000_003)
	));
}

#[test]
fn every_dump_is_worth_reading_when_none_was_read_before() {
	assert!(unread(
		&Published {
			url: String::new(),
			size: 0,
			reach: 20_260_822_000_003,
		},
		None
	));
}

#[test]
fn only_the_listens_of_the_dump_are_read_through() {
	assert_eq!(
		published_of(&rsync::Entry {
			name: "listenbrainz-dump-2637-20260823-000003-incremental/\
				listenbrainz-listens-dump-2637-20260823-000003-incremental.tar.zst"
				.to_string(),
			size: 221_113_842,
		})
		.map(|published| published.reach),
		Some(20_260_823_000_003)
	);
}
