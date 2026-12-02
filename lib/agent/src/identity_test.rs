use crate::identity::{CLIENT, USER_AGENT};

#[test]
fn user_agent_is_what_music_brainz_asks_for() {
	assert_eq!(
		USER_AGENT,
		"Alexdelia_declarative_listen/0.1.0 ( https://github.com/Alexdelia/listen )"
	);
}

#[test]
fn client_is_application_dash_version() {
	assert_eq!(CLIENT, "Alexdelia_declarative_listen-0.1.0");
}

#[test]
fn client_holds_one_dash_so_either_split_yields_the_version() {
	assert_eq!(CLIENT.matches('-').count(), 1);
	assert_eq!(CLIENT.split_once('-'), CLIENT.rsplit_once('-'));
}
