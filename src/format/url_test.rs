use console::{Style, strip_ansi_codes};

use crate::format::url::paint;

const ID: &str = "07070707-0707-0707-0707-070707070707";

fn plain() -> Style {
	Style::new().cyan().force_styling(true)
}

#[test]
fn a_musicbrainz_url_bolds_its_uuid_only() {
	let url = format!("https://musicbrainz.org/recording/{ID}/edit");

	assert_eq!(
		paint(&url, &plain()),
		format!(
			"{}{}{}",
			plain().apply_to("https://musicbrainz.org/recording/"),
			plain().bold().apply_to(ID),
			plain().apply_to("/edit"),
		)
	);
}

#[test]
fn a_uuid_ending_the_url_leaves_no_empty_tail() {
	let url = format!("https://musicbrainz.org/recording/{ID}");

	assert_eq!(
		paint(&url, &plain()),
		format!(
			"{}{}",
			plain().apply_to("https://musicbrainz.org/recording/"),
			plain().bold().apply_to(ID),
		)
	);
}

#[test]
fn a_musicbrainz_url_without_a_uuid_is_plain() {
	let url = "https://musicbrainz.org/oauth2/authorize?client_id=x";

	assert_eq!(paint(url, &plain()), plain().apply_to(url).to_string());
}

#[test]
fn a_uuid_outside_musicbrainz_is_not_bold() {
	let url = format!("https://listenbrainz.org/playlist/{ID}");

	assert_eq!(paint(&url, &plain()), plain().apply_to(&url).to_string());
}

#[test]
fn the_text_of_the_url_is_kept() {
	let url = format!("https://musicbrainz.org/recording/{ID}/edit");

	assert_eq!(strip_ansi_codes(&crate::format::url::url(&url)), url);
}
