use std::{fs, path::PathBuf};

use indicatif::ProgressBar;
use listen_process::test_support::Script;

use crate::test_support::{
	argument,
	reply::{failed, printed, spawned},
	said::said,
	scratch,
};

use super::{
	pull::pull,
	test_support::{archive_of, pending},
};

const STEM: &str = "2636-20260822-000002";
const DUMP_URL: &str = "rsync://data.metabrainz.org/musicbrainz/listenbrainz/incremental/listenbrainz-dump-2636-20260822-000002-incremental/";

fn staged(tag: &str) -> PathBuf {
	let dir = scratch::of("pull", tag);
	fs::write(
		dir.join(format!("{}.sha256", archive_of(STEM))),
		"0123  archive.tar\n",
	)
	.unwrap();

	dir
}

fn bar() -> ProgressBar {
	let bar = ProgressBar::hidden();
	bar.set_length(2048);

	bar
}

fn program_list(script: &Script) -> Vec<String> {
	script
		.calls()
		.iter()
		.map(|call| call.program().to_string_lossy().into_owned())
		.collect()
}

fn checked_replies() -> Script {
	Script::new(vec![
		spawned(0, "  1,024  50%  1.00MB/s 0:00:01\n", ""),
		printed(""),
		printed("archive.tar: OK\n"),
	])
}

#[test]
fn a_chain_archive_is_pulled_then_checked_against_its_checksum() {
	let dir = staged("whole");
	let script = checked_replies();
	let (downloading, verifying) = (bar(), bar());
	let mut err = Vec::new();

	pull(
		&script,
		&mut err,
		false,
		&dir,
		&pending(STEM, 2048),
		&downloading,
		&verifying,
	)
	.unwrap();

	assert_eq!(program_list(&script), ["rsync", "rsync", "sha256sum"]);
	let pulled = argument::of(&script.calls()[0]);
	assert_eq!(pulled[4], format!("{DUMP_URL}{}", archive_of(STEM)));
	assert_eq!(
		pulled[5],
		dir.join(archive_of(STEM)).to_string_lossy().into_owned()
	);
	assert_eq!(downloading.position(), 1024);
	assert_eq!(verifying.position(), 1);
	assert!(!dir.join(format!("{}.sha256", archive_of(STEM))).exists());
	assert_eq!(said(&err), "");
}

#[test]
fn a_kept_checksum_is_said_to_be_kept() {
	let dir = staged("kept");
	let mut err = Vec::new();

	pull(
		&checked_replies(),
		&mut err,
		true,
		&dir,
		&pending(STEM, 2048),
		&bar(),
		&bar(),
	)
	.unwrap();

	assert_eq!(
		said(&err),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			dir.join(format!("{}.sha256", archive_of(STEM))).display()
		)
	);
}

#[test]
fn an_archive_rsync_cannot_pull_is_never_checked() {
	let dir = staged("unpulled");
	let script = Script::new(vec![spawned(23, "", "connection reset")]);
	let verifying = bar();

	let error = pull(
		&script,
		&mut Vec::new(),
		false,
		&dir,
		&pending(STEM, 2048),
		&bar(),
		&verifying,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "rsync failed\nconnection reset");
	assert_eq!(script.calls().len(), 1);
	assert_eq!(verifying.position(), 0);
}

#[test]
fn an_archive_whose_checksum_does_not_match_is_not_counted_verified() {
	let dir = staged("mismatch");
	let script = Script::new(vec![
		spawned(0, "", ""),
		printed(""),
		failed(1, "archive.tar: FAILED\n"),
	]);
	let verifying = bar();

	let error = pull(
		&script,
		&mut Vec::new(),
		false,
		&dir,
		&pending(STEM, 2048),
		&bar(),
		&verifying,
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		"a downloaded archive does not match its published checksum"
	);
	assert_eq!(verifying.position(), 0);
}
