use crate::outlier::song::title::stripped;

#[test]
fn a_bracket_ending_the_title_is_taken_off() {
	assert_eq!(
		stripped("Nameless World (official video)"),
		"nameless world"
	);
}

#[test]
fn a_bracket_opening_the_title_is_taken_off() {
	assert_eq!(
		stripped("[C94] Instrumental Collection"),
		"instrumental collection"
	);
}

#[test]
fn brackets_at_both_ends_are_taken_off_whatever_they_hold() {
	assert_eq!(
		stripped("[C94] Instrumental Collection Vol.1 [Album XFD]"),
		"instrumental collection vol 1"
	);
}

#[test]
fn a_nested_bracket_is_taken_off_as_a_whole() {
	assert_eq!(stripped("Song (a (b) c)"), "song");
}

#[test]
fn a_bracket_in_the_middle_stays() {
	assert_eq!(stripped("I (Can't) See You"), "i can t see you");
}

#[test]
fn a_closing_bracket_nothing_opened_stays() {
	assert_eq!(stripped("Song a)"), "song a");
}

#[test]
fn an_opening_bracket_nothing_closes_stays() {
	assert_eq!(stripped("(Song a"), "song a");
}

#[test]
fn a_closing_bracket_nothing_opened_stops_the_stripping_of_the_opening_one() {
	assert_eq!(stripped("[Song] a]"), "song a");
}

#[test]
fn an_opening_bracket_is_taken_off_with_what_it_closes_only() {
	assert_eq!(stripped("(Song a)) b"), "b");
}

#[test]
fn version_words_are_taken_off_the_end_only() {
	assert_eq!(stripped("Live and Let Die"), "live and let die");
	assert_eq!(
		stripped("Everything Will Freeze inst ver"),
		"everything will freeze"
	);
}

#[test]
fn a_katakana_version_marker_is_taken_off_the_end() {
	assert_eq!(
		stripped("Everything Will Freeze \u{30a4}\u{30f3}\u{30b9}\u{30c8}"),
		"everything will freeze"
	);
}

#[test]
fn a_full_width_bracket_is_taken_off() {
	assert_eq!(stripped("Bad Apple!! \u{ff08}Remix\u{ff09}"), "bad apple");
}

#[test]
fn a_title_made_of_brackets_alone_is_empty() {
	assert_eq!(stripped("(live)"), "");
}
