use musicbrainz_rs::entity::url::Url;

use crate::streaming_source::StreamingSource;

fn recognized(url: &str) -> Result<StreamingSource, &'static str> {
	StreamingSource::try_from(url)
}

#[test]
fn a_soundcloud_url_is_a_soundcloud_source() {
	assert!(matches!(
		recognized("https://soundcloud.com/artist/track"),
		Ok(StreamingSource::SoundCloud)
	));
}

#[test]
fn a_youtube_url_is_a_youtube_source() {
	assert!(matches!(
		recognized("https://www.youtube.com/watch?v=abc"),
		Ok(StreamingSource::YouTube)
	));
}

#[test]
fn a_youtube_music_url_is_a_youtube_music_source() {
	assert!(matches!(
		recognized("https://music.youtube.com/watch?v=abc"),
		Ok(StreamingSource::YouTubeMusic)
	));
}

#[test]
fn a_bandcamp_track_is_a_bandcamp_source() {
	assert!(matches!(
		recognized("https://swkabc.bandcamp.com/track/bad-apple"),
		Ok(StreamingSource::Bandcamp)
	));
}

#[test]
fn a_bandcamp_album_is_no_source() {
	assert_eq!(
		recognized("https://swkabc.bandcamp.com/album/touhou-remix").err(),
		Some("unsupported streaming source")
	);
}

#[test]
fn a_url_of_no_source_is_unsupported() {
	assert_eq!(
		recognized("https://example.com/track").err(),
		Some("unsupported streaming source")
	);
}

#[test]
fn a_musicbrainz_url_is_recognized_by_the_resource_it_holds() {
	let url = Url {
		id: String::from("id"),
		resource: String::from("https://soundcloud.com/artist/track"),
		tags: None,
		relations: None,
	};

	assert!(matches!(
		StreamingSource::try_from(&url),
		Ok(StreamingSource::SoundCloud)
	));
}
