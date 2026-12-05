use std::{
	fs,
	os::unix::process::ExitStatusExt as _,
	process::{ExitStatus, Output},
	sync::Arc,
	time::{Duration, SystemTime},
};

use listen_agent::test_support::Answer;
use listen_clock::test_support::Manual;
use listen_process::test_support::{Reply, Script};

use crate::{
	meta_brainz::test_support::permissive,
	outlier::{
		request::Request,
		session::session,
		test_support::{Ground, listen_stat, recording, served},
	},
	world::{World, test_support::RefusingOn},
};

const MBID: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";
const THIRTY_DAY: u64 = 2_592_000;
const FAILED: i32 = 256;

fn request(username: Option<&str>, refresh: bool) -> Request<'_> {
	Request {
		api: true,
		interactive: false,
		refresh,
		username,
	}
}

fn git(status: i32, stdout: &str, stderr: &str) -> Script {
	Script::new(vec![Reply::Output(Output {
		status: ExitStatus::from_raw(status),
		stdout: stdout.as_bytes().to_vec(),
		stderr: stderr.as_bytes().to_vec(),
	})])
}

fn added_at_the_epoch() -> Script {
	git(
		0,
		&format!("0\n+\t(s: \"{MBID}\", q: 4, playlist: []),\n"),
		"",
	)
}

fn aged(world: &mut World, run: Script) {
	world.clock = Arc::new(Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_secs(THIRTY_DAY))
			.expect("a time after the epoch"),
	));
	world.run = Box::new(run);
}

fn declared(ground: &Ground) {
	ground.declare(&format!("[(s: \"{MBID}\", q: 4, playlist: [])]"));
}

fn once_listened() -> Answer {
	listen_stat(
		1,
		&[recording(
			Some(MBID),
			1,
			"Fairy Dance",
			"UNDEAD CORPORATION",
		)],
	)
}

#[test]
fn the_report_counts_what_the_server_listed_against_what_the_declaration_holds() {
	let ground = Ground::new("session_report");
	declared(&ground);
	let (mut world, heard, server) = served(vec![once_listened()]);
	aged(&mut world, added_at_the_epoch());

	session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(Some("rob"), false),
	)
	.unwrap();

	assert_eq!(
		console::strip_ansi_codes(&heard.out.text()),
		"fetched 1 recording for rob\n\n\
		matched 1/1 declared recording\n\
		\nmedian listen/day per q (declared)\n\
		q4: 0.0333    1100%\n\
		\n0 outlier\nnone\n\
		\n0 listen not in file\nnone\n"
	);
	assert_eq!(heard.err.text(), "");
	assert_eq!(
		server.path_list(),
		["/1/stats/user/rob/recordings?range=all_time&count=1000&offset=0"]
	);
}

#[test]
fn a_username_given_is_remembered_in_the_cache() {
	let ground = Ground::new("session_remembered");
	declared(&ground);
	let (mut world, _heard, _server) = served(vec![once_listened()]);
	aged(&mut world, added_at_the_epoch());

	session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(Some("rob"), false),
	)
	.unwrap();

	assert_eq!(
		fs::read_to_string(ground.cache().join("username")).unwrap(),
		"rob"
	);
	assert!(ground.cache().join("listen").join("rob.json").is_file());
}

#[test]
fn no_username_given_reads_the_one_remembered() {
	let ground = Ground::new("session_remembered_read");
	declared(&ground);
	fs::write(ground.cache().join("username"), "rob").unwrap();
	let (mut world, heard, server) = served(vec![once_listened()]);
	aged(&mut world, added_at_the_epoch());

	session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(None, false),
	)
	.unwrap();

	assert!(heard.out.text().starts_with("fetched 1 recording for rob"));
	assert!(server.path_list()[0].contains("/rob/"));
}

#[test]
fn a_second_run_reads_the_listen_stat_the_first_one_cached() {
	let ground = Ground::new("session_cached");
	declared(&ground);
	let (mut world, _heard, _server) = served(vec![once_listened()]);
	aged(&mut world, added_at_the_epoch());
	session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(Some("rob"), false),
	)
	.unwrap();
	let (mut again, heard, server) = served(Vec::new());
	aged(&mut again, added_at_the_epoch());

	session(
		&mut again,
		&ground.place(),
		&permissive(),
		request(Some("rob"), false),
	)
	.unwrap();

	assert!(
		console::strip_ansi_codes(&heard.out.text())
			.starts_with("cached listen stat for rob (--refresh to update)")
	);
	assert_eq!(server.path_list(), Vec::<String>::new());
}

#[test]
fn a_username_the_cache_cannot_read_stops_the_run_before_anything_else() {
	let ground = Ground::new("session_username");
	declared(&ground);
	let path = ground.cache().join("username");
	fs::create_dir_all(&path).unwrap();
	let (mut world, heard, server) = served(Vec::new());

	let error = session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(None, false),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), format!("cannot read {}", path.display()));
	assert_eq!(heard.out.text(), "");
	assert_eq!(server.path_list(), Vec::<String>::new());
}

#[test]
fn a_declaration_that_cannot_be_read_stops_the_run_after_the_username() {
	let ground = Ground::new("session_declaration");
	fs::remove_file(ground.declaration()).unwrap();
	let (mut world, heard, server) = served(Vec::new());

	let error = session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(Some("rob"), false),
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", ground.declaration().display())
	);
	assert_eq!(
		fs::read_to_string(ground.cache().join("username")).unwrap(),
		"rob"
	);
	assert_eq!(heard.out.text(), "");
	assert_eq!(server.path_list(), Vec::<String>::new());
}

#[test]
fn a_server_that_refuses_stops_the_run_before_git_is_asked() {
	let ground = Ground::new("session_refused");
	declared(&ground);
	let (mut world, heard, _server) = served(vec![Answer::new(404, b"no such user")]);
	aged(&mut world, git(FAILED, "", "never asked"));

	let error = session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(Some("rob"), false),
	)
	.unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with("failed to fetch listen stats for rob")
	);
	assert_eq!(heard.out.text(), "");
}

#[test]
fn a_git_that_fails_stops_the_run_after_the_listens_were_told() {
	let ground = Ground::new("session_git");
	declared(&ground);
	let (mut world, heard, _server) = served(vec![once_listened()]);
	aged(&mut world, git(FAILED, "", "fatal: not a git repository"));

	let error = session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(Some("rob"), false),
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!(
			"git log failed for {}\nfatal: not a git repository",
			ground.declaration().display()
		)
	);
	assert!(heard.out.text().contains("fetched 1 recording for rob"));
}

#[test]
fn an_out_that_refuses_stops_the_report() {
	let ground = Ground::new("session_out_refused");
	declared(&ground);
	let (mut world, _heard, _server) = served(vec![once_listened()]);
	aged(&mut world, added_at_the_epoch());
	world.out = Box::new(RefusingOn("matched"));

	let error = session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(Some("rob"), false),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_interactive_session_with_no_outlier_says_none_then_the_undeclared() {
	let ground = Ground::new("session_interactive");
	declared(&ground);
	let (mut world, heard, _server) = served(vec![once_listened()]);
	aged(&mut world, added_at_the_epoch());

	session(
		&mut world,
		&ground.place(),
		&permissive(),
		Request {
			interactive: true,
			..request(Some("rob"), false)
		},
	)
	.unwrap();

	assert!(
		console::strip_ansi_codes(&heard.out.text())
			.ends_with("\n0 outlier\nnone\n\n0 listen not in file\nnone\n")
	);
}

#[test]
fn a_dump_cache_that_cannot_be_read_stops_the_run_before_the_listens() {
	let ground = Ground::new("session_dump_unreadable");
	declared(&ground);
	fs::create_dir_all(ground.cache().join("own").join("rob.json")).unwrap();
	let (mut world, heard, server) = served(Vec::new());

	let error = session(
		&mut world,
		&ground.place(),
		&permissive(),
		Request {
			api: false,
			..request(Some("rob"), false)
		},
	)
	.unwrap_err();

	assert!(error.to_string().starts_with("cannot read "));
	assert_eq!(heard.out.text(), "");
	assert_eq!(server.path_list(), Vec::<String>::new());
}
