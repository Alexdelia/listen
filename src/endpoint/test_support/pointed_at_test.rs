use crate::endpoint::Endpoint;

#[test]
fn an_endpoint_pointed_at_an_origin_sends_every_remote_there() {
	let endpoint = Endpoint::pointed_at("http://127.0.0.1:4242");

	assert_eq!(endpoint.hugging_face, "http://127.0.0.1:4242");
	assert_eq!(endpoint.listenbrainz_api, "http://127.0.0.1:4242/1");
	assert_eq!(endpoint.musicbrainz_authority, "127.0.0.1:4242");
	assert!(!endpoint.musicbrainz_https);
	assert_eq!(endpoint.musicbrainz_web, "http://127.0.0.1:4242");
	assert_eq!(endpoint.youtube_music, "http://127.0.0.1:4242");
}
