use std::cell::RefCell;

use crate::{streaming_source::StreamingSource, sync::download_order::sort};

const SONG: &str = "https://music.youtube.com/watch?v=C6NOCEYCv3M";
const VIDEO: &str = "https://music.youtube.com/watch?v=QKdZDgHOmog";
const SOUNDCLOUD: &str = "https://soundcloud.com/artist/track";

fn urls(listed: &[&str]) -> Vec<(StreamingSource, String)> {
	listed
		.iter()
		.map(|url| (StreamingSource::try_from(*url).unwrap(), (*url).to_owned()))
		.collect()
}

fn sorted_probing(listed: &[&str]) -> (Vec<String>, Vec<String>) {
	let probed = RefCell::new(Vec::new());
	let mut urls = urls(listed);
	sort(&mut urls, |url| {
		probed.borrow_mut().push(url.to_owned());
		url == SONG
	});

	(
		urls.into_iter().map(|(_, url)| url).collect(),
		probed.into_inner(),
	)
}

fn sorted(listed: &[&str]) -> Vec<String> {
	sorted_probing(listed).0
}

#[test]
fn a_song_is_tried_before_a_video_musicbrainz_lists_ahead_of_it() {
	assert_eq!(sorted(&[VIDEO, SONG]), [SONG, VIDEO]);
}

#[test]
fn a_song_already_listed_first_stays_first() {
	assert_eq!(sorted(&[SONG, VIDEO]), [SONG, VIDEO]);
}

#[test]
fn the_host_priority_still_outranks_being_a_song() {
	assert_eq!(
		sorted(&[VIDEO, SONG, SOUNDCLOUD]),
		[SOUNDCLOUD, SONG, VIDEO]
	);
}

#[test]
fn a_lone_youtube_music_link_is_never_probed() {
	assert_eq!(
		sorted_probing(&[VIDEO, SOUNDCLOUD]),
		(vec![SOUNDCLOUD.to_owned(), VIDEO.to_owned()], Vec::new())
	);
}
