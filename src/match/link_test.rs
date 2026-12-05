use musicbrainz_rs::entity::recording::Recording;

use crate::r#match::link::{Streaming, streaming, url, video_id};

fn recording(relation: &str) -> Recording {
	serde_json::from_str(&format!(
		r#"{{
				"id": "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd",
				"title": "Distortion!!",
				"length": 203000,
				"video": false,
				"disambiguation": "",
				"relations": [{relation}]
			}}"#
	))
	.unwrap()
}

fn url_relation(relation_type: &str, resource: &str) -> String {
	ended_url_relation(relation_type, resource, false)
}

fn ended_url_relation(relation_type: &str, resource: &str, ended: bool) -> String {
	format!(
		r#"{{
				"type": "{relation_type}",
				"type-id": "00000000-0000-0000-0000-000000000000",
				"direction": "forward",
				"target-type": "url",
				"ended": {ended},
				"url": {{
					"id": "11111111-1111-1111-1111-111111111111",
					"resource": "{resource}"
				}}
			}}"#
	)
}

#[test]
fn a_free_streaming_youtube_music_link_is_picked_up() {
	let recording = recording(&url_relation(
		"free streaming",
		"https://music.youtube.com/watch?v=YiMJM0Bthv4",
	));

	assert!(matches!(
		streaming(&recording),
		Some(Streaming::YouTubeMusic(ids)) if ids == ["YiMJM0Bthv4"]
	));
}

#[test]
fn a_paid_streaming_youtube_music_link_is_picked_up_too() {
	let recording = recording(&url_relation(
		"streaming",
		"https://music.youtube.com/watch?v=YiMJM0Bthv4",
	));

	assert!(matches!(
		streaming(&recording),
		Some(Streaming::YouTubeMusic(ids)) if ids == ["YiMJM0Bthv4"]
	));
}

#[test]
fn a_paid_streaming_soundcloud_link_is_picked_up_too() {
	let recording = recording(&url_relation(
		"streaming",
		"https://soundcloud.com/artist/track",
	));

	assert!(matches!(streaming(&recording), Some(Streaming::SoundCloud)));
}

#[test]
fn a_plain_youtube_link_is_not_a_streaming_source() {
	let recording = recording(&url_relation(
		"free streaming",
		"https://www.youtube.com/watch?v=Xy6lZxoJ4ts",
	));

	assert!(streaming(&recording).is_none());
}

#[test]
fn an_unrelated_relation_type_is_ignored() {
	let recording = recording(&url_relation(
		"purchase for download",
		"https://music.youtube.com/watch?v=YiMJM0Bthv4",
	));

	assert!(streaming(&recording).is_none());
}

#[test]
fn an_ended_streaming_link_is_ignored() {
	let recording = recording(&ended_url_relation(
		"free streaming",
		"https://music.youtube.com/watch?v=-_jTtUZIufs",
		true,
	));

	assert!(streaming(&recording).is_none());
}

#[test]
fn a_live_streaming_link_wins_over_an_ended_one_of_the_same_source() {
	let recording = recording(&format!(
		"{ended},{live}",
		ended = ended_url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=-_jTtUZIufs",
			true
		),
		live = url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=LaZIDFaobMU"
		),
	));

	assert!(matches!(
		streaming(&recording),
		Some(Streaming::YouTubeMusic(ids)) if ids == ["LaZIDFaobMU"]
	));
}

#[test]
fn a_free_streaming_bandcamp_track_is_picked_up() {
	let recording = recording(&url_relation(
		"free streaming",
		"https://swkabc.bandcamp.com/track/bad-apple",
	));

	assert!(matches!(streaming(&recording), Some(Streaming::Bandcamp)));
}

#[test]
fn the_url_of_the_linked_source_is_the_one_handed_on() {
	let recording = recording(&format!(
		"{youtube},{soundcloud}",
		youtube = url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=YiMJM0Bthv4"
		),
		soundcloud = url_relation("streaming", "https://soundcloud.com/artist/track"),
	));

	assert_eq!(
		url(&recording, &Streaming::SoundCloud),
		Some("https://soundcloud.com/artist/track".to_owned())
	);
	assert_eq!(url(&recording, &Streaming::Bandcamp), None);
}

#[test]
fn a_bandcamp_album_is_not_a_streaming_source() {
	let recording = recording(&url_relation(
		"free streaming",
		"https://swkabc.bandcamp.com/album/bad-apple",
	));

	assert!(streaming(&recording).is_none());
}

#[test]
fn youtube_music_wins_over_bandcamp() {
	let recording = recording(&format!(
		"{bandcamp},{youtube}",
		bandcamp = url_relation(
			"free streaming",
			"https://swkabc.bandcamp.com/track/bad-apple"
		),
		youtube = url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=YiMJM0Bthv4"
		),
	));

	assert!(matches!(
		streaming(&recording),
		Some(Streaming::YouTubeMusic(ids)) if ids == ["YiMJM0Bthv4"]
	));
}

#[test]
fn bandcamp_wins_over_plain_youtube() {
	let recording = recording(&format!(
		"{youtube},{bandcamp}",
		youtube = url_relation(
			"free streaming",
			"https://www.youtube.com/watch?v=Xy6lZxoJ4ts"
		),
		bandcamp = url_relation(
			"free streaming",
			"https://swkabc.bandcamp.com/track/bad-apple"
		),
	));

	assert!(matches!(streaming(&recording), Some(Streaming::Bandcamp)));
}

#[test]
fn soundcloud_wins_over_youtube_music_across_relation_types() {
	let recording = recording(&format!(
		"{youtube},{soundcloud}",
		youtube = url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=YiMJM0Bthv4"
		),
		soundcloud = url_relation("streaming", "https://soundcloud.com/artist/track"),
	));

	assert!(matches!(streaming(&recording), Some(Streaming::SoundCloud)));
}

#[test]
fn every_youtube_music_link_is_kept_in_musicbrainz_order() {
	let recording = recording(&format!(
		"{video},{song}",
		video = url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=QKdZDgHOmog"
		),
		song = url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=C6NOCEYCv3M"
		),
	));

	assert!(matches!(
		streaming(&recording),
		Some(Streaming::YouTubeMusic(ids)) if ids == ["QKdZDgHOmog", "C6NOCEYCv3M"]
	));
}

#[test]
fn a_youtube_music_link_listed_twice_is_tried_once() {
	let recording = recording(&format!(
		"{free},{paid}",
		free = url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=C6NOCEYCv3M"
		),
		paid = url_relation("streaming", "https://music.youtube.com/watch?v=C6NOCEYCv3M"),
	));

	assert!(matches!(
		streaming(&recording),
		Some(Streaming::YouTubeMusic(ids)) if ids == ["C6NOCEYCv3M"]
	));
}

#[test]
fn soundcloud_still_wins_over_several_youtube_music_links() {
	let recording = recording(&format!(
		"{video},{soundcloud},{song}",
		video = url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=QKdZDgHOmog"
		),
		soundcloud = url_relation("streaming", "https://soundcloud.com/artist/track"),
		song = url_relation(
			"free streaming",
			"https://music.youtube.com/watch?v=C6NOCEYCv3M"
		),
	));

	assert!(matches!(streaming(&recording), Some(Streaming::SoundCloud)));
}

#[test]
fn each_streaming_link_is_named_for_the_terminal() {
	assert_eq!(Streaming::Bandcamp.name(), "bandcamp");
	assert_eq!(Streaming::SoundCloud.name(), "soundcloud");
	assert_eq!(Streaming::YouTubeMusic(Vec::new()).name(), "youtube music");
}

#[test]
fn a_youtube_music_url_that_is_no_watch_page_has_no_video_id() {
	assert_eq!(
		video_id("https://music.youtube.com/playlist?list=abc"),
		None
	);
}
