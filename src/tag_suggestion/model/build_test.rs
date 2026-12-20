use std::{
	ffi::OsString,
	fs,
	io::{self, Cursor, Read},
	os::unix::process::ExitStatusExt as _,
	path::{Path, PathBuf},
	process::ExitStatus,
};

use console::{Term, strip_ansi_codes};
use indicatif::ProgressBar;
use listen_process::{Call, Run as _, Running, test_support::Script};
use listen_prompt::test_support::typing::typing;

use crate::{
	tag_suggestion::{
		model::{
			build::{DIR, PROGRAM, agreed, fingerprint, finished, follow, ready, watched},
			log::Log,
			program::Program,
			test_support::plant_runtime,
		},
		test_support::{KitParts, exited, spawned},
	},
	test_support::Scratch,
	world::test_support::{RefusingOn, mute},
};

const NOTHING_ANSWERS: &str = "http://127.0.0.1:1";
const DRY_RUN: &[u8] = include_bytes!("fixture/dry_run.log");
const BUILD: &[u8] = include_bytes!("fixture/build.log");
const FAILURE: &[u8] = include_bytes!("fixture/failure.log");

struct Broken;

impl Read for Broken {
	fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
		Err(io::Error::other("broken pipe"))
	}
}

fn ensured(
	cache_root: &Path,
	script: &Script,
	out: &mut dyn io::Write,
	term: &Term,
) -> miette::Result<Option<PathBuf>> {
	let parts = KitParts::pointed_at(NOTHING_ANSWERS);
	let mut kit = parts.kit(out, script, term);

	match ready(cache_root, &kit)? {
		Program::Built(program) => Ok(Some(program)),
		Program::Unbuilt(planned) => agreed(cache_root, &mut kit, &planned),
	}
}

fn model(scratch: &Scratch) -> PathBuf {
	scratch.path().join(DIR)
}

fn argument_list(script: &Script) -> Vec<Vec<OsString>> {
	script
		.calls()
		.iter()
		.map(|call| call.argument_slice().to_vec())
		.collect()
}

fn ends_with(argument: &[OsString], tail: &[&str]) -> bool {
	argument.ends_with(&tail.iter().map(OsString::from).collect::<Vec<_>>())
}

#[test]
fn the_fingerprint_is_the_same_for_the_same_expression() {
	assert_eq!(fingerprint(), fingerprint());
	assert_eq!(fingerprint().len(), 16);
}

#[test]
fn a_runtime_built_from_the_same_expression_skips_nix() {
	let scratch = Scratch::new("build_current");
	plant_runtime(&model(&scratch), &fingerprint());
	let script = Script::new(Vec::new());

	let program = ensured(scratch.path(), &script, &mut Vec::new(), &mute()).unwrap();

	assert_eq!(program, Some(model(&scratch).join("runtime").join(PROGRAM)));
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_runtime_built_from_another_expression_is_built_again_without_asking_when_nothing_is_missing() {
	let scratch = Scratch::new("build_outdated");
	plant_runtime(&model(&scratch), "0000000000000000");
	let script = Script::new(vec![exited(0, b"", b""), spawned(0, BUILD)]);
	let mut out = Vec::new();

	let program = ensured(scratch.path(), &script, &mut out, &mute()).unwrap();

	let runtime = model(&scratch).join("runtime");
	assert_eq!(program, Some(runtime.join(PROGRAM)));
	assert_eq!(out, Vec::<u8>::new());
	let argument = argument_list(&script);
	assert_eq!(script.calls()[0].program(), "nix");
	assert!(ends_with(&argument[0], &["--dry-run", "--no-link"]));
	assert!(ends_with(
		&argument[1],
		&["--out-link", &runtime.to_string_lossy()]
	));
	assert_eq!(
		fs::read_to_string(model(&scratch).join("runtime.hash")).unwrap(),
		fingerprint()
	);
}

#[test]
fn a_build_with_derivations_to_build_is_announced_and_runs_once_agreed() {
	let scratch = Scratch::new("build_agreed");
	let script = Script::new(vec![exited(0, b"", DRY_RUN), spawned(0, BUILD)]);
	let (_keyboard, term) = typing("y").expect("the keystroke is typed");
	let mut out = Vec::new();

	let program = ensured(scratch.path(), &script, &mut out, &term).unwrap();

	assert!(program.is_some());
	assert_eq!(script.calls().len(), 2);
	assert_eq!(
		strip_ansi_codes(&String::from_utf8(out).unwrap()),
		"the tag suggestion model needs 2 derivation(s) built and 0 path(s) fetched\n  sample-first\n  sample-second\n"
	);
}

#[test]
fn a_build_declined_builds_nothing() {
	let scratch = Scratch::new("build_declined");
	let script = Script::new(vec![exited(0, b"", DRY_RUN)]);
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");

	let program = ensured(scratch.path(), &script, &mut Vec::new(), &term).unwrap();

	assert_eq!(program, None);
	assert_eq!(script.calls().len(), 1);
	assert!(!model(&scratch).join("runtime.hash").exists());
}

#[test]
fn ready_hands_back_the_plan_without_asking_when_derivations_must_be_built() {
	let scratch = Scratch::new("build_ready_unbuilt");
	let script = Script::new(vec![exited(0, b"", DRY_RUN)]);
	let parts = KitParts::pointed_at(NOTHING_ANSWERS);
	let mut out = Vec::new();
	let term = mute();

	let program = ready(scratch.path(), &parts.kit(&mut out, &script, &term)).unwrap();

	let Program::Unbuilt(planned) = program else {
		panic!("a model with derivations to build is not ready");
	};
	assert!(planned.expected() > 0);
	assert_eq!(out, Vec::<u8>::new());
	assert_eq!(script.calls().len(), 1);
}

#[test]
fn an_announcement_that_cannot_be_written_stops_before_asking() {
	let scratch = Scratch::new("build_unannounced");
	let script = Script::new(vec![exited(0, b"", DRY_RUN)]);

	let error = ensured(
		scratch.path(),
		&script,
		&mut RefusingOn("derivation(s)"),
		&mute(),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn nix_that_cannot_run_is_an_error() {
	let scratch = Scratch::new("build_no_nix");

	let error = ensured(
		scratch.path(),
		&Script::new(Vec::new()),
		&mut Vec::new(),
		&mute(),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "failed to execute nix");
}

#[test]
fn an_expression_nix_cannot_evaluate_is_an_error_carrying_what_nix_said() {
	let scratch = Scratch::new("build_unevaluated");
	let said = br#"@nix {"action":"msg","msg":"syntax error"}"#;
	let script = Script::new(vec![exited(1, b"", said)]);

	let error = ensured(scratch.path(), &script, &mut Vec::new(), &mute()).unwrap_err();

	assert_eq!(
		error.to_string(),
		"failed to evaluate the tag suggestion model\nsyntax error"
	);
}

#[test]
fn a_build_nix_cannot_start_is_an_error() {
	let scratch = Scratch::new("build_unstarted");
	let script = Script::new(vec![exited(0, b"", b"")]);

	let error = ensured(scratch.path(), &script, &mut Vec::new(), &mute()).unwrap_err();

	assert_eq!(error.to_string(), "failed to execute nix");
}

#[test]
fn a_failing_build_reports_what_nix_said_last() {
	let scratch = Scratch::new("build_failing");
	let script = Script::new(vec![exited(0, b"", b""), spawned(1, FAILURE)]);

	let error = ensured(scratch.path(), &script, &mut Vec::new(), &mute()).unwrap_err();

	let message = error.to_string();
	assert!(message.starts_with("failed to build the tag suggestion model\n"));
	assert!(message.contains("builder failed with exit code 3"));
	assert!(!model(&scratch).join("runtime.hash").exists());
}

#[test]
fn a_stamp_that_cannot_be_read_is_an_error() {
	let scratch = Scratch::new("build_unreadable_stamp");
	plant_runtime(&model(&scratch), "");
	let stamp = model(&scratch).join("runtime.hash");
	fs::remove_file(&stamp).unwrap();
	fs::create_dir_all(&stamp).unwrap();

	let error = ensured(
		scratch.path(),
		&Script::new(Vec::new()),
		&mut Vec::new(),
		&mute(),
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", stamp.display())
	);
}

#[test]
fn a_model_dir_that_cannot_hold_the_runtime_is_an_error() {
	let scratch = Scratch::new("build_blocked");
	let dir = scratch.path().join("maest");
	fs::write(&dir, b"in the way").unwrap();
	let script = Script::new(vec![exited(0, b"", b"")]);

	let error = ensured(scratch.path(), &script, &mut Vec::new(), &mute()).unwrap_err();

	assert!(error.to_string().starts_with("cannot create "), "{error}");
	assert_eq!(script.calls().len(), 1);
}

#[test]
fn a_line_that_is_not_utf8_does_not_stop_the_build_log_from_being_followed() {
	let mut stderr = b"\xff\xfe broken\n".to_vec();
	stderr.extend_from_slice(br#"@nix {"action":"msg","msg":"after the broken line"}"#);
	let mut log = Log::default();

	follow(Cursor::new(stderr), &mut log, &ProgressBar::hidden()).unwrap();

	assert_eq!(log.said(), ["after the broken line"]);
}

fn child_of(script: &Script) -> Box<dyn Running> {
	script.spawn(&Call::new("nix")).unwrap()
}

#[test]
fn a_build_without_its_stderr_piped_is_an_error_left_unwaited() {
	let script = Script::new(vec![spawned(0, b"")]);
	let mut child = child_of(&script);

	let error = watched(child.as_mut(), None, &ProgressBar::hidden()).unwrap_err();

	assert_eq!(error.to_string(), "no stderr from nix");
	assert_eq!(script.killed(), 0);
}

#[test]
fn a_build_whose_stderr_breaks_is_killed_before_it_is_waited_for() {
	let script = Script::new(vec![spawned(0, b"")]);
	let mut child = child_of(&script);

	let error = watched(
		child.as_mut(),
		Some(Box::new(Broken)),
		&ProgressBar::hidden(),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "cannot read nix stderr");
	assert_eq!(script.killed(), 1);
}

#[test]
fn a_build_followed_to_its_end_is_not_killed() {
	let script = Script::new(vec![spawned(0, b"")]);
	let mut child = child_of(&script);

	watched(
		child.as_mut(),
		Some(Box::new(Cursor::new(BUILD.to_vec()))),
		&ProgressBar::hidden(),
	)
	.unwrap();

	assert_eq!(script.killed(), 0);
}

#[test]
fn a_build_whose_log_could_not_be_read_is_an_error() {
	let error = finished(
		Err(io::Error::other("broken pipe")),
		Ok(ExitStatus::from_raw(0)),
		&Log::default(),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "cannot read nix stderr");
}

#[test]
fn a_build_that_could_not_be_waited_for_is_an_error() {
	let error = finished(Ok(()), Err(io::Error::other("gone")), &Log::default()).unwrap_err();

	assert_eq!(error.to_string(), "failed to wait for nix");
}
