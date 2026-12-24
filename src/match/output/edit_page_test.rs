use crate::r#match::output::edit_page::edit_page;

const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";

#[test]
fn the_form_is_filled_with_the_song_its_type_and_the_song_again_as_the_note() {
	assert_eq!(
		edit_page(
			"https://musicbrainz.org",
			MBID,
			"https://music.youtube.com/watch?v=song"
		),
		"https://musicbrainz.org/recording/6a04afe4-cf2f-4052-a1e5-b6eea14eaefd/edit\
		?edit-recording.url.0.text=https%3A%2F%2Fmusic.youtube.com%2Fwatch%3Fv%3Dsong\
		&edit-recording.url.0.link_type_id=268\
		&edit-recording.edit_note=https%3A%2F%2Fmusic.youtube.com%2Fwatch%3Fv%3Dsong"
	);
}

#[test]
fn a_song_url_holding_query_syntax_stays_one_value() {
	assert_eq!(
		edit_page("https://musicbrainz.org", MBID, "https://a.b/?v=1&t=2#x y"),
		"https://musicbrainz.org/recording/6a04afe4-cf2f-4052-a1e5-b6eea14eaefd/edit\
		?edit-recording.url.0.text=https%3A%2F%2Fa.b%2F%3Fv%3D1%26t%3D2%23x%20y\
		&edit-recording.url.0.link_type_id=268\
		&edit-recording.edit_note=https%3A%2F%2Fa.b%2F%3Fv%3D1%26t%3D2%23x%20y"
	);
}
