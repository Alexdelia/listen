use crate::r#match::{
	linked::{Linked, Seen, resolve_with},
	verify,
};

fn song() -> Seen {
	Seen::Song(verify::Info {
		track: Some("Bad Apple!!".to_string()),
		artist: Some("Ateam".to_string()),
		duration: Some(239),
		media_type: Some("video".to_string()),
	})
}

fn gone(replacement: Option<&str>) -> Seen {
	Seen::Gone {
		replacement: replacement.map(str::to_string),
	}
}

fn resolved(ids: &[&str], see: impl Fn(&str) -> Seen) -> Linked {
	resolve_with(ids.iter().map(|id| (*id).to_string()).collect(), |id| {
		Ok(see(id))
	})
	.unwrap()
}

fn url(linked: &Linked) -> Option<&str> {
	match linked {
		Linked::Song(found) | Linked::Replacement(found) => Some(found.url.as_str()),
		Linked::Video | Linked::Dead => None,
	}
}

#[test]
fn a_song_listed_after_a_video_is_kept() {
	let linked = resolved(&["video", "song"], |id| {
		if id == "song" { song() } else { Seen::Video }
	});

	assert!(matches!(linked, Linked::Song(_)));
	assert_eq!(url(&linked), Some(verify::watch("song").as_str()));
}

#[test]
fn the_first_song_listed_wins_over_a_later_one() {
	let linked = resolved(&["first", "second"], |_| song());

	assert_eq!(url(&linked), Some(verify::watch("first").as_str()));
}

#[test]
fn a_dead_link_redirecting_to_a_song_is_a_replacement() {
	let linked = resolved(&["dead"], |id| {
		if id == "dead" {
			gone(Some("alive"))
		} else {
			song()
		}
	});

	assert!(matches!(linked, Linked::Replacement(_)));
	assert_eq!(url(&linked), Some(verify::watch("alive").as_str()));
}

#[test]
fn only_videos_ask_for_an_upgrade() {
	let linked = resolved(&["one", "two"], |_| Seen::Video);

	assert!(matches!(linked, Linked::Video));
}

#[test]
fn a_video_beside_a_dead_link_still_asks_for_an_upgrade() {
	let linked = resolved(&["dead", "video"], |id| {
		if id == "dead" {
			gone(None)
		} else {
			Seen::Video
		}
	});

	assert!(matches!(linked, Linked::Video));
}

#[test]
fn links_redirecting_into_each_other_end_dead() {
	let linked = resolved(&["a", "b"], |id| {
		gone(Some(if id == "a" { "b" } else { "a" }))
	});

	assert!(matches!(linked, Linked::Dead));
}
