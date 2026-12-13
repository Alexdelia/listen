use std::{fs, path::Path};

use listen_process::test_support::Script;

use crate::{
	dump::rsync::fetch::{forget, latest_marker, small},
	test_support::{
		locked::Locked,
		refusing::Refusing,
		reply::{failed, printed},
		said::said,
		scratch,
	},
};

const URL: &str = "rsync://host/module/archive.tar";
const MARKER_URL: &str = "rsync://data.metabrainz.org/musicbrainz/data/fullexport/LATEST";

fn text(path: &Path) -> String {
	path.to_string_lossy().into_owned()
}

#[test]
fn a_small_file_that_cannot_make_its_directory_is_never_fetched() {
	let dir = scratch::of("fetch", "small_blocked");
	fs::write(dir.join("blocker"), "").unwrap();
	let script = Script::new(vec![printed("")]);

	let error = small(&script, URL, &dir.join("blocker").join("LATEST")).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", dir.join("blocker").display())
	);
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_small_file_is_fetched_quietly_into_its_place() {
	let dir = scratch::of("fetch", "small");
	let into = dir.join("nested").join("LATEST");
	let script = Script::new(vec![printed("")]);

	small(&script, URL, &into).unwrap();

	let call = script.calls().remove(0);
	assert_eq!(call.argument_slice(), ["--quiet", URL, &text(&into)]);
	assert!(dir.join("nested").is_dir());
}

#[test]
fn a_small_file_that_cannot_be_fetched_names_the_url() {
	let dir = scratch::of("fetch", "small_failing");
	let script = Script::new(vec![failed(23, "no such file\n")]);

	let error = small(&script, URL, &dir.join("LATEST")).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("rsync could not fetch {URL}\nno such file")
	);
}

#[test]
fn a_destination_with_no_directory_needs_none_made() {
	let script = Script::new(vec![printed(""), printed("")]);

	small(&script, URL, Path::new("LATEST")).unwrap();
	small(&script, URL, Path::new("")).unwrap();

	assert_eq!(script.calls().len(), 2);
}

#[test]
fn the_latest_marker_names_the_dump_and_is_forgotten() {
	let dir = scratch::of("fetch", "marker");
	fs::write(dir.join("LATEST"), "  20260101-000000\n").unwrap();
	let script = Script::new(vec![printed("")]);
	let mut err = Vec::new();

	let name = latest_marker(&script, &mut err, false, "data/fullexport", &dir).unwrap();

	assert_eq!(name, "20260101-000000");
	assert!(!dir.join("LATEST").exists());
	assert_eq!(
		script.calls().remove(0).argument_slice(),
		["--quiet", MARKER_URL, &text(&dir.join("LATEST"))]
	);
}

#[test]
fn a_kept_latest_marker_stays_and_says_so() {
	let dir = scratch::of("fetch", "marker_kept");
	fs::write(dir.join("LATEST"), "20260101-000000").unwrap();
	let script = Script::new(vec![printed("")]);
	let mut err = Vec::new();

	let name = latest_marker(&script, &mut err, true, "data/fullexport", &dir).unwrap();

	assert_eq!(name, "20260101-000000");
	assert!(dir.join("LATEST").exists());
	assert_eq!(
		said(&err),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			dir.join("LATEST").display()
		)
	);
}

#[test]
fn a_latest_marker_that_rsync_did_not_leave_cannot_be_read() {
	let dir = scratch::of("fetch", "marker_absent");
	let script = Script::new(vec![printed("")]);
	let mut err = Vec::new();

	let error = latest_marker(&script, &mut err, false, "data/fullexport", &dir).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", dir.join("LATEST").display())
	);
}

#[test]
fn a_latest_marker_that_cannot_be_fetched_is_never_read() {
	let dir = scratch::of("fetch", "marker_unfetched");
	let script = Script::new(Vec::new());
	let mut err = Vec::new();

	let error = latest_marker(&script, &mut err, false, "data/fullexport", &dir).unwrap_err();

	assert!(error.to_string().starts_with("failed to execute rsync"));
}

#[test]
fn a_kept_marker_that_cannot_be_announced_fails_the_run() {
	let dir = scratch::of("fetch", "marker_unsaid");
	fs::write(dir.join("LATEST"), "20260101-000000").unwrap();
	let script = Script::new(vec![printed("")]);
	let mut err = Refusing::to_say("keeping");

	let error = latest_marker(&script, &mut err, true, "data/fullexport", &dir).unwrap_err();

	assert_eq!(error.to_string(), "refused to say keeping");
}

#[test]
fn forgetting_removes_each_name_that_is_there() {
	let dir = scratch::of("fetch", "forget");
	fs::write(dir.join("one"), "").unwrap();
	fs::write(dir.join("two"), "").unwrap();

	forget(&mut Vec::new(), false, &dir, &["one", "absent", "two"]).unwrap();

	assert!(!dir.join("one").exists());
	assert!(!dir.join("two").exists());
}

#[test]
fn forgetting_what_cannot_be_removed_fails_the_run() {
	let dir = scratch::of("fetch", "forget_locked");
	fs::write(dir.join("one"), "").unwrap();
	let locked = Locked::new(&dir);

	let error = forget(&mut Vec::new(), false, &dir, &["one"]).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot remove {}", dir.join("one").display())
	);
	drop(locked);
}
