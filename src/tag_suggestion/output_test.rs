use crate::tag_suggestion::{
	output::{CARRIED, LABEL, UPVOTED, items, percent, rows},
	select::Suggestion,
};

fn suggestion(name: &str, score: f32, carried: bool) -> Suggestion {
	Suggestion {
		name: name.to_string(),
		score,
		carried,
	}
}

#[test]
fn a_score_is_shown_as_a_rounded_percent() {
	assert_eq!(percent(0.724), "72");
	assert_eq!(percent(0.725_1), "73");
	assert_eq!(percent(1.0), "100");
}

#[test]
fn every_suggestion_gets_its_own_row_under_the_label_in_the_order_given() {
	let rows = rows(
		&[
			suggestion("vaporwave", 0.72, false),
			suggestion("future funk", 0.41, false),
		],
		&[],
	);

	assert_eq!(rows.len(), 3);
	assert!(rows[0].contains(LABEL));
	assert!(rows[1].contains("vaporwave") && rows[1].contains("72%"));
	assert!(rows[2].contains("future funk") && rows[2].contains("41%"));
}

#[test]
fn names_are_padded_so_the_percents_line_up() {
	let rows = rows(
		&[
			suggestion("pop", 0.42, false),
			suggestion("pop rock", 0.18, false),
		],
		&[],
	);

	assert_eq!(rows[1].find('%'), rows[2].find('%'));
}

#[test]
fn only_a_genre_already_on_musicbrainz_says_so() {
	let rows = rows(
		&[
			suggestion("j-rock", 0.47, true),
			suggestion("pop", 0.42, false),
		],
		&[],
	);

	assert!(rows[1].contains(CARRIED));
	assert!(!rows[2].contains(CARRIED));
}

#[test]
fn an_item_to_check_is_the_row_without_its_indent() {
	let suggestions = [suggestion("vaporwave", 0.72, true)];

	assert_eq!(
		rows(&suggestions, &[])[1],
		format!("  {}", items(&suggestions)[0])
	);
}

#[test]
fn only_a_genre_upvoted_says_so() {
	let rows = rows(
		&[
			suggestion("j-rock", 0.47, true),
			suggestion("pop", 0.42, false),
		],
		&["pop"],
	);

	assert!(!rows[1].contains(UPVOTED));
	assert!(rows[2].contains(UPVOTED));
}

#[test]
fn nothing_to_suggest_is_said_on_one_row() {
	let rows = rows(&[], &[]);

	assert_eq!(rows.len(), 1);
	assert!(rows[0].contains("nothing to suggest"));
}
