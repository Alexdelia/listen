use crate::music_brainz::auth::{Client, login::authorize_url};

#[test]
fn the_login_asks_for_every_scope_the_run_submits_under() {
	let client = Client {
		id: String::from("id"),
		secret: String::from("secret"),
	};

	assert!(authorize_url(&client).ends_with("&scope=rating+tag"));
}
