use crate::{
	env::{self, Var},
	music_brainz::auth::{Client, client, client::from_value},
	world::test_support::Refusing,
};

fn pair(client: &Client) -> (String, String) {
	(client.id.clone(), client.secret.clone())
}

fn text(err: Vec<u8>) -> String {
	String::from_utf8(err).expect("the writer holds text")
}

#[test]
fn both_credentials_make_a_client() {
	let mut err = Vec::<u8>::new();

	let made = from_value(
		Some(String::from("id")),
		Some(String::from("secret")),
		&mut err,
	)
	.expect("a client is made");

	assert_eq!(
		made.as_ref().map(pair),
		Some((String::from("id"), String::from("secret")))
	);
	assert_eq!(err, Vec::<u8>::new());
}

#[test]
fn a_missing_id_makes_no_client_and_says_nothing() {
	let mut err = Vec::<u8>::new();

	let made = from_value(None, Some(String::from("secret")), &mut err).expect("no client");

	assert!(made.is_none());
	assert_eq!(err, Vec::<u8>::new());
}

#[test]
fn a_missing_secret_makes_no_client_and_says_nothing() {
	let mut err = Vec::<u8>::new();

	let made = from_value(Some(String::from("id")), None, &mut err).expect("no client");

	assert!(made.is_none());
	assert_eq!(err, Vec::<u8>::new());
}

#[test]
fn an_id_holding_a_space_makes_no_client_and_says_so() {
	console::set_colors_enabled_stderr(false);
	let mut err = Vec::<u8>::new();

	let made = from_value(
		Some(String::from("two words")),
		Some(String::from("secret")),
		&mut err,
	)
	.expect("no client");

	assert!(made.is_none());
	assert_eq!(
		text(err),
		format!(
			"invalid {}, nothing is submitted to musicbrainz\n",
			Var::MusicBrainzClientId.key()
		)
	);
}

#[test]
fn a_secret_holding_a_newline_makes_no_client_and_says_so() {
	console::set_colors_enabled_stderr(false);
	let mut err = Vec::<u8>::new();

	let made = from_value(
		Some(String::from("id")),
		Some(String::from("secret\n")),
		&mut err,
	)
	.expect("no client");

	assert!(made.is_none());
	assert_eq!(
		text(err),
		format!(
			"invalid {}, nothing is submitted to musicbrainz\n",
			Var::MusicBrainzClientSecret.key()
		)
	);
}

#[test]
fn a_complaint_that_cannot_be_written_is_an_error() {
	let made = from_value(
		Some(String::from("two words")),
		Some(String::from("secret")),
		&mut Refusing,
	);

	assert_eq!(
		made.map(drop)
			.expect_err("a refusing writer fails")
			.to_string(),
		"refused"
	);
}

#[test]
fn a_secret_complaint_that_cannot_be_written_is_an_error() {
	let made = from_value(
		Some(String::from("id")),
		Some(String::from("two words")),
		&mut Refusing,
	);

	assert_eq!(
		made.map(drop)
			.expect_err("a refusing writer fails")
			.to_string(),
		"refused"
	);
}

#[test]
fn the_client_is_made_from_the_environment_the_run_stands_in() {
	let mut err = Vec::<u8>::new();

	let made = client(&mut err).expect("the environment is read");
	let expected = from_value(
		env::get_opt(Var::MusicBrainzClientId),
		env::get_opt(Var::MusicBrainzClientSecret),
		&mut Vec::new(),
	)
	.expect("the environment is read");

	assert_eq!(made.as_ref().map(pair), expected.as_ref().map(pair));
}
