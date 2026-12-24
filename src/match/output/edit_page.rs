use crate::r#match::percent_encode::percent_encode;

const FREE_STREAMING: u16 = 268;

pub(super) fn edit_page(web: &str, mbid: &str, song: &str) -> String {
	let encoded_song = percent_encode(song);

	format!(
		"{web}/recording/{mbid}/edit\
		?edit-recording.url.0.text={encoded_song}\
		&edit-recording.url.0.link_type_id={FREE_STREAMING}\
		&edit-recording.edit_note={encoded_song}"
	)
}
