use listen_agent::test_support::Answer;

use crate::r#match::{
	linked::{Linked, Seen, resolve, resolve_with},
	test_support::{Bench, SONG_LINE, failed, printed},
	verify,
};

fn song() -> Seen {
	Seen::Song(verify::Info {
		artist: Some("Ateam".to_owned()),
		duration: Some(239),
		media_type: Some("video".to_owned()),
		track: Some("Bad Apple!!".to_owned()),
	})
}

fn gone(replacement: Option<&str>) -> Seen {
	Seen::Gone {
		replacement: replacement.map(str::to_owned),
	}
}

fn resolved(ids: &[&str], see: impl Fn(&str) -> Seen) -> Linked {
	resolve_with(ids.iter().map(|id| (*id).to_owned()).collect(), &mut |id| {
		Ok(see(id))
	})
	.unwrap()
}

fn url(linked: Linked) -> Option<String> {
	match linked {
		Linked::Song(found) | Linked::Replacement(found) => Some(found.url),
		Linked::Video | Linked::Dead => None,
	}
}

#[test]
fn a_song_listed_after_a_video_is_kept() {
	let linked = resolved(&["video", "song"], |id| {
		if id == "song" { song() } else { Seen::Video }
	});

	assert!(matches!(linked, Linked::Song(_)));
	assert_eq!(url(linked), Some(verify::watch("song")));
}

#[test]
fn the_first_song_listed_wins_over_a_later_one() {
	let linked = resolved(&["first", "second"], |_| song());

	assert_eq!(url(linked), Some(verify::watch("first")));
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
	assert_eq!(url(linked), Some(verify::watch("alive")));
}

#[test]
fn only_videos_ask_for_an_upgrade() {
	let linked = resolved(&["one", "two"], |_| Seen::Video);

	assert!(matches!(linked, Linked::Video));
	assert_eq!(url(linked), None);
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

#[test]
fn a_link_listed_twice_after_dying_is_not_seen_again() {
	let mut seen = Vec::new();

	let linked = resolve_with(vec!["dead".to_owned(), "dead".to_owned()], &mut |id| {
		seen.push(id.to_owned());
		Ok(gone(None))
	})
	.unwrap();

	assert!(matches!(linked, Linked::Dead));
	assert_eq!(seen, ["dead"]);
}

#[test]
fn a_dead_youtube_music_link_is_followed_to_the_song_its_page_names() {
	let bench = Bench::new(
		vec![Answer::new(
			200,
			b"<link rel=\"canonical\" href=\"https://music.youtube.com/watch?v=alive\">",
		)],
		vec![failed("gone"), printed(SONG_LINE)],
	);

	let linked = resolve(&bench.lookup(), vec!["dead".to_owned()]).expect("the link is followed");

	assert_eq!(url(linked), Some(verify::watch("alive")));
	assert_eq!(bench.local.server.path_list(), ["/watch?v=dead"]);
	assert_eq!(
		bench
			.script
			.calls()
			.iter()
			.map(|call| call.argument_slice().last().cloned())
			.collect::<Vec<_>>(),
		[
			Some(verify::watch("dead").into()),
			Some(verify::watch("alive").into())
		]
	);
}

#[test]
fn a_youtube_music_video_asks_for_an_upgrade() {
	let bench = Bench::new(Vec::new(), vec![printed("a clip\tNA\tNA\tvideo\tNA\n")]);

	let linked = resolve(&bench.lookup(), vec!["clip".to_owned()]).expect("the link is seen");

	assert!(matches!(linked, Linked::Video));
	assert_eq!(bench.script.calls().len(), 1);
}

#[test]
fn a_yt_dlp_that_cannot_run_fails_the_resolution() {
	let bench = Bench::new(Vec::new(), Vec::new());

	assert!(resolve(&bench.lookup(), vec!["any".to_owned()]).is_err());
}

#[test]
fn a_dead_link_whose_page_cannot_be_read_fails_the_resolution() {
	let bench = Bench::new(vec![Answer::new(200, &[0xff])], vec![failed("gone")]);

	assert!(resolve(&bench.lookup(), vec!["dead".to_owned()]).is_err());
}
