use crate::r#match::find::text::{is_latin, normalize_title, romanize};

#[test]
fn a_title_is_lowercased_without_spacing_or_punctuation() {
	assert_eq!(normalize_title("Bad Apple!!"), "badapple");
}

#[test]
fn a_title_drops_what_brackets_enclose() {
	assert_eq!(
		normalize_title("Bad Apple!! (feat. nomico) [Remix] {live} <tv>"),
		"badapple"
	);
}

#[test]
fn a_stray_closing_bracket_keeps_the_rest() {
	assert_eq!(normalize_title(") Bad Apple"), "badapple");
}

#[test]
fn kana_romanizes() {
	assert_eq!(
		romanize("\u{3055}\u{304f}\u{3089}").as_deref(),
		Some("sakura")
	);
}

#[test]
fn kanji_empty_or_latin_text_has_no_romaji() {
	assert_eq!(romanize("\u{685c}"), None);
	assert_eq!(romanize(""), None);
	assert_eq!(romanize("sakura"), None);
}

#[test]
fn only_non_empty_romaji_is_latin() {
	assert!(is_latin("Bad Apple"));
	assert!(!is_latin("\u{3055}\u{304f}\u{3089}"));
	assert!(!is_latin(""));
}
