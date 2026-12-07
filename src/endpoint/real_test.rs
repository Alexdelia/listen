use crate::endpoint::Endpoint;

#[test]
fn the_real_endpoint_holds_the_urls_the_run_talks_to_today() {
	let endpoint = Endpoint::real();

	assert_eq!(endpoint.hugging_face, "https://huggingface.co");
	assert_eq!(endpoint.listenbrainz_api, "https://api.listenbrainz.org/1");
	assert_eq!(endpoint.musicbrainz_authority, "musicbrainz.org");
	assert!(endpoint.musicbrainz_https);
	assert_eq!(endpoint.musicbrainz_web, "https://musicbrainz.org");
	assert_eq!(endpoint.youtube_music, "https://music.youtube.com");
}
