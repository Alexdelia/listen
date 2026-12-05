use std::{
	fs,
	os::unix::{fs::symlink, process::ExitStatusExt as _},
	process::{ExitStatus, Output},
};

use listen_process::test_support::{Reply, Script};

use crate::{
	declaration::Source,
	outlier::{interactive::play::Player, test_support::Ground},
};

const FAILED: i32 = 256;

fn replied(status: i32, stderr: &str) -> Reply {
	Reply::Output(Output {
		status: ExitStatus::from_raw(status),
		stderr: stderr.as_bytes().to_vec(),
		stdout: Vec::new(),
	})
}

fn ok() -> Reply {
	replied(0, "")
}

fn file_of(mbid: Source) -> String {
	format!("{mbid}.mp3")
}

fn download(ground: &Ground, mbid: Source) {
	fs::write(ground.recording().join(file_of(mbid)), b"").unwrap();
}

fn said(script: &Script) -> Vec<String> {
	script
		.calls()
		.iter()
		.map(|call| {
			let mut word_list = vec![call.program().to_string_lossy().into_owned()];
			word_list.extend(
				call.argument_slice()
					.iter()
					.map(|argument| argument.to_string_lossy().into_owned()),
			);
			word_list.join(" ")
		})
		.collect()
}

#[test]
fn play_finds_the_root_mpc_indexes_then_inserts_next_play() {
	let ground = Ground::new("play_root");
	download(&ground, Source::from_u128(1));
	let file = file_of(Source::from_u128(1));
	let script = Script::new(vec![replied(FAILED, ""), ok(), ok(), ok(), ok()]);

	Player::new(&script, ground.recording())
		.play(Source::from_u128(1))
		.unwrap();

	assert_eq!(
		said(&script),
		[
			format!("mpc listall {file}"),
			format!("mpc listall recording/{file}"),
			format!("mpc insert recording/{file}"),
			"mpc next".to_owned(),
			"mpc play".to_owned(),
		]
	);
}

#[test]
fn known_root_is_not_searched_again() {
	let ground = Ground::new("play_known");
	download(&ground, Source::from_u128(1));
	let file = file_of(Source::from_u128(1));
	let script = Script::new(vec![ok(), ok(), ok(), ok(), ok(), ok(), ok()]);
	let mut player = Player::new(&script, ground.recording());

	player.play(Source::from_u128(1)).unwrap();
	player.play(Source::from_u128(1)).unwrap();

	assert_eq!(
		said(&script)[4..],
		[
			format!("mpc insert {file}"),
			"mpc next".to_owned(),
			"mpc play".to_owned()
		]
	);
}

#[test]
fn unindexed_recording_is_an_error() {
	let ground = Ground::new("play_unindexed");
	download(&ground, Source::from_u128(1));
	let script = Script::new(Vec::new());

	let error = Player::new(&script, ground.recording())
		.play(Source::from_u128(1))
		.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("mpc does not index {}", Source::from_u128(1))
	);
	assert!(
		said(&script)
			.iter()
			.all(|call| call.starts_with("mpc listall "))
	);
}

#[test]
fn mpc_failure_carries_its_stderr() {
	let ground = Ground::new("play_failed");
	download(&ground, Source::from_u128(1));
	let file = file_of(Source::from_u128(1));
	let script = Script::new(vec![ok(), replied(FAILED, "error: no such song")]);

	let error = Player::new(&script, ground.recording())
		.play(Source::from_u128(1))
		.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("mpc insert {file}\nerror: no such song")
	);
}

#[test]
fn mpc_that_cannot_run_is_said() {
	let ground = Ground::new("play_unrun");
	download(&ground, Source::from_u128(1));
	let script = Script::new(vec![ok()]);

	let error = Player::new(&script, ground.recording())
		.play(Source::from_u128(1))
		.unwrap_err();

	assert_eq!(error.to_string(), "failed to execute mpc");
}

#[test]
fn a_recording_never_downloaded_cannot_be_resolved() {
	let ground = Ground::new("play_missing");
	let script = Script::new(Vec::new());

	let error = Player::new(&script, ground.recording())
		.play(Source::from_u128(1))
		.unwrap_err();

	assert!(error.to_string().starts_with("cannot resolve "));
	assert_eq!(script.calls().len(), 0);
}

#[test]
fn a_recording_outside_the_known_root_is_an_error() {
	let ground = Ground::new("play_outside");
	download(&ground, Source::from_u128(1));
	let elsewhere = ground.cache().join(format!("{}.mp3", Source::from_u128(2)));
	fs::write(&elsewhere, b"").unwrap();
	symlink(
		&elsewhere,
		ground
			.recording()
			.join(format!("{}.mp3", Source::from_u128(2))),
	)
	.unwrap();
	let script = Script::new(vec![ok(), ok(), ok(), ok()]);
	let mut player = Player::new(&script, ground.recording());
	player.play(Source::from_u128(1)).unwrap();

	let error = player.play(Source::from_u128(2)).unwrap_err();

	assert!(error.to_string().contains(" not under "));
}

#[test]
fn mpc_next_failure_stops_before_play() {
	let ground = Ground::new("play_next_failed");
	download(&ground, Source::from_u128(1));
	let script = Script::new(vec![ok(), ok(), replied(FAILED, "")]);

	let error = Player::new(&script, ground.recording())
		.play(Source::from_u128(1))
		.unwrap_err();

	assert_eq!(error.to_string(), "mpc next\n");
	assert_eq!(script.calls().len(), 3);
}
