use crate::streaming_source::StreamingSource;

#[test]
fn every_source_is_served_from_its_own_host() {
	assert_eq!(StreamingSource::SoundCloud.host(), "soundcloud.com");
	assert_eq!(StreamingSource::YouTube.host(), "www.youtube.com");
	assert_eq!(StreamingSource::YouTubeMusic.host(), "music.youtube.com");
	assert_eq!(StreamingSource::Bandcamp.host(), "bandcamp.com");
}

#[test]
fn the_base_url_of_a_source_is_its_host_over_https() {
	assert_eq!(
		StreamingSource::YouTubeMusic.base_url(),
		"https://music.youtube.com"
	);
	assert_eq!(
		StreamingSource::SoundCloud.base_url(),
		"https://soundcloud.com"
	);
}

#[test]
fn a_source_with_a_lower_priority_number_is_downloaded_from_first() {
	assert_eq!(StreamingSource::SoundCloud.priority(), 0);
	assert_eq!(StreamingSource::YouTubeMusic.priority(), 1);
	assert_eq!(StreamingSource::Bandcamp.priority(), 2);
	assert_eq!(StreamingSource::YouTube.priority(), 3);
}
