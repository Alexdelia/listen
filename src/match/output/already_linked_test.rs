use console::strip_ansi_codes;

use crate::{r#match::output::already_linked::already_linked, world::test_support::Refusing};

#[test]
fn a_kept_link_names_its_service() {
	let mut out = Vec::new();

	already_linked(&mut out, "soundcloud").unwrap();

	assert_eq!(
		strip_ansi_codes(&String::from_utf8(out).unwrap()),
		"soundcloud link already on musicbrainz\n"
	);
}

#[test]
fn a_refused_line_is_an_error() {
	assert_eq!(
		already_linked(&mut Refusing, "bandcamp")
			.unwrap_err()
			.to_string(),
		"refused"
	);
}
