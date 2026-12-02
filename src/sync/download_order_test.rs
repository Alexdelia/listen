use crate::{streaming_source::StreamingSource, sync::download_order::sort};

const SONG: &str = "https://music.youtube.com/watch?v=C6NOCEYCv3M";
const VIDEO: &str = "https://music.youtube.com/watch?v=QKdZDgHOmog";
const SOUNDCLOUD: &str = "https://soundcloud.com/artist/track";

fn urls(listed: &[&str]) -> Vec<(StreamingSource, String)> {
	listed
		.iter()
		.map(|url| (StreamingSource::try_from(*url).unwrap(), (*url).to_string()))
		.collect()
}

fn sorted(listed: &[&str]) -> Vec<String> {
	let mut urls = urls(listed);
	sort(&mut urls, |url| url == SONG);
	urls.into_iter().map(|(_, url)| url).collect()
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
	let mut urls = urls(&[VIDEO, SOUNDCLOUD]);
	sort(&mut urls, |_| unreachable!());

	let order: Vec<_> = urls.into_iter().map(|(_, url)| url).collect();
	assert_eq!(order, [SOUNDCLOUD, VIDEO]);
}
