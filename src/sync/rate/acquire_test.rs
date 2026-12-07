use listen_agent::test_support::Answer;
use listen_process::test_support::Script;

use crate::{
	endpoint::test_support::Local,
	sync::{
		rate::{Login, Pending, acquire, cache::Submitted},
		test_support::{client, plant_refresh, wire},
	},
	test_support::Scratch,
	world::test_support::mute,
};

const GRANTED: &[u8] = br#"{"access_token":"A","refresh_token":"R","expires_in":3600}"#;

#[test]
fn a_stored_login_is_exchanged_for_a_bearer() {
	let local = Local::in_turn(vec![Answer::new(200, GRANTED)]);
	let scratch = Scratch::new("rate_acquire");
	plant_refresh(scratch.path());
	let pending = Pending {
		client: client(),
		rating: Vec::new(),
		submitted: Submitted::new(),
		cache_root: scratch.path().to_path_buf(),
		wire: wire(&local),
	};
	let term = mute();

	let bearer = acquire(
		&pending,
		&mut Login {
			err: &mut Vec::new(),
			out: &mut Vec::new(),
			run: &Script::new(Vec::new()),
			term: &term,
		},
	)
	.expect("the stored login is exchanged");

	assert_eq!(bearer.as_deref(), Some("A"));
	assert_eq!(local.server.path_list(), ["/oauth2/token"]);
}
