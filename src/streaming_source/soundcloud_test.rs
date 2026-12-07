use std::path::Path;

use listen_process::Call;
use miette::miette;

use crate::streaming_source::soundcloud::command;

const URL: &str = "https://soundcloud.com/artist/track";

#[test]
fn the_call_downloads_the_url_as_an_mp3_named_after_the_path() {
	let call = command(Ok(String::from("cid")), URL, Path::new("/music/song.mp3"))
		.expect("a call is made");

	assert_eq!(
		call,
		Call::new("scdl").argument_list([
			"--hide-progress",
			"--client-id",
			"cid",
			"--onlymp3",
			"--extract-artist",
			"--path",
			"/music",
			"--name-format",
			"song",
			"-l",
			URL,
		])
	);
}

#[test]
fn a_missing_client_id_is_the_error_the_read_gave() {
	let error = command(
		Err(miette!("no client id")),
		URL,
		Path::new("/music/song.mp3"),
	)
	.expect_err("a missing client id is an error");

	assert_eq!(error.to_string(), "no client id");
}

#[test]
fn a_path_with_no_parent_folder_is_an_error() {
	let error =
		command(Ok(String::from("cid")), URL, Path::new("/")).expect_err("the root has no parent");

	assert_eq!(error.to_string(), "no parent folder for /");
}

#[test]
fn a_path_with_no_file_stem_is_an_error() {
	let error = command(Ok(String::from("cid")), URL, Path::new(".."))
		.expect_err("a path of dots has no stem");

	assert_eq!(error.to_string(), "no file stem for ..");
}
