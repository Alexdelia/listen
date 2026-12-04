use listen_agent::test_support::Answer;

use crate::{
	declaration::Source,
	endpoint::test_support::Local,
	recommend::weekly::fetch::{created_for, playlist},
};

const PLAYLIST: &str = "33333333-3333-3333-3333-333333333333";

#[test]
fn the_playlists_created_for_a_user_are_asked_a_thousand_at_a_time() {
	let local = Local::in_turn(vec![Answer::new(200, b"playlists")]);

	let body = created_for(&local.remote(), "rob").expect("a 200 answer");

	assert_eq!(body, "playlists");
	assert_eq!(
		local.server.path_list(),
		["/1/user/rob/playlists/createdfor?count=1000"]
	);
}

#[test]
fn a_playlist_is_asked_for_by_its_mbid() {
	let local = Local::in_turn(vec![Answer::new(200, b"tracks")]);
	let mbid: Source = PLAYLIST.parse().expect("a uuid");

	let body = playlist(&local.remote(), mbid).expect("a 200 answer");

	assert_eq!(body, "tracks");
	assert_eq!(
		local.server.path_list(),
		[format!("/1/playlist/{PLAYLIST}")]
	);
}

#[test]
fn a_refused_playlist_list_says_which_user_it_was_for() {
	let local = Local::in_turn(vec![Answer::new(404, b"no such user")]);

	let error = created_for(&local.remote(), "rob").expect_err("a 404 is an error");

	assert_eq!(
		error.to_string(),
		"failed to fetch the playlists created for rob\n404 Not Found\nno such user"
	);
}

#[test]
fn a_refused_playlist_says_which_playlist_it_was() {
	let local = Local::in_turn(vec![Answer::new(500, b"broken")]);
	let mbid: Source = PLAYLIST.parse().expect("a uuid");

	let error = playlist(&local.remote(), mbid).expect_err("a 500 is an error");

	assert_eq!(
		error.to_string(),
		format!("failed to fetch playlist {PLAYLIST}\n500 Internal Server Error\nbroken")
	);
}
