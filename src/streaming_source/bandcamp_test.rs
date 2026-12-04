use crate::streaming_source::bandcamp::is_track;

#[test]
fn an_artist_track_is_a_track() {
	assert!(is_track("https://swkabc.bandcamp.com/track/bad-apple"));
}

#[test]
fn an_album_is_not_a_track() {
	assert!(!is_track("https://swkabc.bandcamp.com/album/touhou-remix"));
}

#[test]
fn an_artist_page_is_not_a_track() {
	assert!(!is_track("https://swkabc.bandcamp.com/"));
}

#[test]
fn the_bare_domain_is_not_a_track() {
	assert!(!is_track("https://bandcamp.com/discover/electronic"));
}

#[test]
fn a_lookalike_domain_is_not_a_track() {
	assert!(!is_track("https://notbandcamp.com/track/bad-apple"));
}

#[test]
fn http_is_not_a_track() {
	assert!(!is_track("http://swkabc.bandcamp.com/track/bad-apple"));
}

#[test]
fn an_artist_host_with_no_path_is_not_a_track() {
	assert!(!is_track("https://swkabc.bandcamp.com"));
}
