use std::{fs, path::PathBuf};

use indicatif::ProgressBar;
use listen_process::test_support::Script;

use crate::{
	dump::test_support::Served,
	test_support::{
		argument,
		clock::fixed,
		reply::{failed, printed},
		said::said,
		scratch,
	},
};

use super::{
	pull::pull,
	test_support::{archive_of, pending},
};

const STEM: &str = "2636-20260822-000002";
const DUMP_URL: &str = "rsync://data.metabrainz.org/musicbrainz/listenbrainz/incremental/listenbrainz-dump-2636-20260822-000002-incremental/";
const SIZE: u64 = 2048;

fn staged(tag: &str) -> (PathBuf, Served) {
	let dir = scratch::of("pull", tag);
	let from = dir.join("from");
	fs::create_dir_all(&from).unwrap();
	fs::write(
		from.join(archive_of(STEM)),
		"x".repeat(usize::try_from(SIZE).unwrap()),
	)
	.unwrap();
	fs::write(
		dir.join(format!("{}.sha256", archive_of(STEM))),
		"0123  archive.tar\n",
	)
	.unwrap();

	let served = Served::of_dir(&from);

	(dir, served)
}

fn bar() -> ProgressBar {
	let bar = ProgressBar::hidden();
	bar.set_length(SIZE);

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
	Script::new(vec![printed(""), printed("archive.tar: OK\n")])
}

#[test]
fn a_chain_archive_is_pulled_then_checked_against_its_checksum() {
	let (dir, served) = staged("whole");
	let script = checked_replies();
	let (downloading, verifying) = (bar(), bar());
	let mut err = Vec::new();

	pull(
		&served.mirror(&script, &fixed()),
		&mut err,
		false,
		&dir,
		&pending(STEM, SIZE),
		&downloading,
		&verifying,
	)
	.unwrap();

	assert_eq!(program_list(&script), ["rsync", "sha256sum"]);
	assert_eq!(
		argument::of(&script.calls()[0])[1],
		format!("{DUMP_URL}{}.sha256", archive_of(STEM))
	);
	assert_eq!(
		fs::read(dir.join(archive_of(STEM))).unwrap(),
		"x".repeat(usize::try_from(SIZE).unwrap()).into_bytes()
	);
	assert_eq!(downloading.position(), SIZE);
	assert_eq!(verifying.position(), 1);
	assert!(!dir.join(format!("{}.sha256", archive_of(STEM))).exists());
	assert_eq!(said(&err), "");
}

#[test]
fn a_kept_checksum_is_said_to_be_kept() {
	let (dir, served) = staged("kept");
	let mut err = Vec::new();

	pull(
		&served.mirror(&checked_replies(), &fixed()),
		&mut err,
		true,
		&dir,
		&pending(STEM, SIZE),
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
fn an_archive_that_cannot_be_transferred_is_never_checked() {
	let (dir, _) = staged("unpulled");
	let script = Script::new(vec![]);
	let verifying = bar();

	let error = pull(
		&Served::refusing().mirror(&script, &fixed()),
		&mut Vec::new(),
		false,
		&dir,
		&pending(STEM, SIZE),
		&bar(),
		&verifying,
	)
	.unwrap_err();

	assert!(
		error
			.to_string()
			.ends_with(&format!("{} answered 404", archive_of(STEM))),
		"{error}"
	);
	assert_eq!(script.calls().len(), 0);
	assert_eq!(verifying.position(), 0);
}

#[test]
fn an_archive_whose_checksum_does_not_match_is_not_counted_verified() {
	let (dir, served) = staged("mismatch");
	let script = Script::new(vec![printed(""), failed(1, "archive.tar: FAILED\n")]);
	let verifying = bar();

	let error = pull(
		&served.mirror(&script, &fixed()),
		&mut Vec::new(),
		false,
		&dir,
		&pending(STEM, SIZE),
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
