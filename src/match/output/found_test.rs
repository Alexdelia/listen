use console::strip_ansi_codes;

use crate::{
	r#match::{find::Found, output::found::found, verify::Info},
	world::test_support::{Refusing, RefusingOn},
};

const URL: &str = "https://music.youtube.com/watch?v=song";

fn song(duration: Option<i64>) -> Found {
	Found {
		info: Info {
			artist: Some("Ateam".to_owned()),
			duration,
			media_type: Some("song".to_owned()),
			track: Some("Bad Apple!!".to_owned()),
		},
		url: URL.to_owned(),
	}
}

fn shown(found_song: &Found, length: i64) -> String {
	let mut out = Vec::new();

	found(&mut out, found_song, length).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

#[test]
fn a_song_as_long_as_the_recording_shows_no_delta_then_its_url() {
	assert_eq!(
		shown(&song(Some(239)), 239),
		format!("Bad Apple!! - Ateam 3:59\n{URL}\n")
	);
}

#[test]
fn a_song_longer_than_the_recording_shows_its_delta() {
	assert_eq!(
		shown(&song(Some(240)), 239),
		format!("Bad Apple!! - Ateam 4:00 +1s\n{URL}\n")
	);
}

#[test]
fn a_song_shorter_than_the_recording_shows_its_delta() {
	assert_eq!(
		shown(&song(Some(238)), 239),
		format!("Bad Apple!! - Ateam 3:58 -1s\n{URL}\n")
	);
}

#[test]
fn a_song_without_track_artist_or_duration_shows_them_unknown() {
	let bare = Found {
		info: Info {
			artist: None,
			duration: None,
			media_type: None,
			track: None,
		},
		url: URL.to_owned(),
	};

	assert_eq!(shown(&bare, 239), format!("? - ? ?:??\n{URL}\n"));
}

#[test]
fn a_refused_song_line_is_an_error() {
	assert_eq!(
		found(&mut Refusing, &song(Some(239)), 239)
			.unwrap_err()
			.to_string(),
		"refused"
	);
}

#[test]
fn a_refused_url_line_is_an_error() {
	assert_eq!(
		found(&mut RefusingOn("watch"), &song(Some(239)), 239)
			.unwrap_err()
			.to_string(),
		"refused"
	);
}
