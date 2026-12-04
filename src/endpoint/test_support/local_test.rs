use listen_agent::test_support::Answer;

use crate::endpoint::test_support::Local;

#[test]
fn a_local_remote_talks_to_its_server_on_its_own_clock() {
	let local = Local::in_turn(vec![Answer::new(200, b"ok")]);
	let remote = local.remote();

	let mut response = remote
		.agent
		.get(format!("{}/1/ping", remote.endpoint.musicbrainz_web))
		.call()
		.expect("an answer");

	assert_eq!(response.body_mut().read_to_string().expect("a body"), "ok");
	assert_eq!(local.server.path_list(), ["/1/ping"]);
	assert_eq!(local.clock.slept(), Vec::new());
}
