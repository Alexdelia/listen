use std::{
	fs,
	path::{Path, PathBuf},
};

use indicatif::ProgressBar;

use crate::test_support::{refusing::Refusing, said::said, scratch};

use super::{
	dump::Incremental,
	open::{opened, release},
	pending::Pending,
	test_support::{archived, pending},
	unpack::stem,
};

const STEM: &str = "2636-20260822-000002";
const FILE_LIST: [(&str, &str); 3] = [
	("SCHEMA_SEQUENCE", "1\n"),
	("START_TIMESTAMP", "2026-08-21 00:00:03.155180+00:00\n"),
	("END_TIMESTAMP", "2026-08-22 00:00:02.641933+00:00\n"),
];

fn staged(tag: &str, file_list: &[(&str, &str)]) -> (PathBuf, Pending) {
	let root = scratch::of("open", tag);
	let waiting = pending(STEM, 1);
	archived(&root, &waiting.archive, stem(&waiting.archive), file_list);

	(root, waiting)
}

fn opened_dump(root: &Path, dump: &Incremental) -> bool {
	dump.dir == root.join("incremental") && dump.dir.is_dir()
}

#[test]
fn an_archive_is_opened_into_the_window_it_covers_and_deleted() {
	let (root, waiting) = staged("whole", &FILE_LIST);
	let mut err = Vec::new();

	let dump = opened(&mut err, false, &root, &waiting, &ProgressBar::hidden()).unwrap();

	assert!(opened_dump(&root, &dump));
	assert_eq!(dump.name, waiting.name);
	assert_eq!(dump.number, 2636);
	assert_eq!(dump.start, "2026-08-21 00:00:03.155180+00:00");
	assert_eq!(dump.end, "2026-08-22 00:00:02.641933+00:00");
	assert!(!root.join(&waiting.archive).exists());
	assert_eq!(said(&err), "");
}

#[test]
fn a_kept_archive_stays_and_is_said_to_be_kept() {
	let (root, waiting) = staged("kept", &FILE_LIST);
	let mut err = Vec::new();

	drop(opened(&mut err, true, &root, &waiting, &ProgressBar::hidden()).unwrap());

	assert!(root.join(&waiting.archive).exists());
	assert_eq!(
		said(&err),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			root.join(&waiting.archive).display()
		)
	);
}

#[test]
fn an_archive_that_is_not_there_is_not_opened() {
	let root = scratch::of("open", "absent");

	let error = opened(
		&mut Vec::new(),
		false,
		&root,
		&pending(STEM, 1),
		&ProgressBar::hidden(),
	)
	.err()
	.unwrap();

	assert!(error.to_string().starts_with("cannot open "), "{error}");
}

#[test]
fn a_dump_of_another_schema_is_refused_once_its_archive_is_deleted() {
	let (root, waiting) = staged("schema", &[("SCHEMA_SEQUENCE", "2\n")]);

	let error = opened(
		&mut Vec::new(),
		false,
		&root,
		&waiting,
		&ProgressBar::hidden(),
	)
	.err()
	.unwrap();

	assert!(error.to_string().contains("schema 2"), "{error}");
	assert!(!root.join(&waiting.archive).exists());
}

#[test]
fn a_kept_archive_that_cannot_be_said_is_an_error() {
	let (root, waiting) = staged("refused", &FILE_LIST);
	let mut err = Refusing::to_say("keeping");

	let error = opened(&mut err, true, &root, &waiting, &ProgressBar::hidden())
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "refused to say keeping");
}

#[test]
fn a_released_dump_is_deleted() {
	let (root, waiting) = staged("released", &FILE_LIST);
	let dump = opened(
		&mut Vec::new(),
		false,
		&root,
		&waiting,
		&ProgressBar::hidden(),
	)
	.unwrap();
	let mut err = Vec::new();

	release(&mut err, false, &dump).unwrap();

	assert!(!dump.dir.exists());
	assert_eq!(said(&err), "");
}

#[test]
fn a_kept_dump_stays_and_is_said_to_be_kept() {
	let (root, waiting) = staged("dump_kept", &FILE_LIST);
	let dump = opened(
		&mut Vec::new(),
		false,
		&root,
		&waiting,
		&ProgressBar::hidden(),
	)
	.unwrap();
	let mut err = Vec::new();

	release(&mut err, true, &dump).unwrap();

	assert!(fs::exists(&dump.dir).unwrap());
	assert_eq!(
		said(&err),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			dump.dir.display()
		)
	);
}
