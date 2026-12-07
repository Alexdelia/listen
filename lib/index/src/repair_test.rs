use std::{fs, path::PathBuf};

use listen_process::test_support::Reply;

use crate::{
	decide::Refuse,
	index::{
		self, Gap,
		layout::META,
		meta,
		test_support::{BUILT_FROM, complete, meta as built_meta},
	},
	repair::repaired,
	test_support::{
		accept::Accept,
		full_dump::{self, fetch_reply_list, planted, published_reply},
		refusing::Refusing,
		said::said,
		scripted::Scripted,
		unable::Unable,
	},
};

const KEEPING: &str = "cannot read what is published, keeping the index as it stands";

fn holed(scripted: &Scripted) -> PathBuf {
	let dir = index::dir(scripted.cache());
	complete(&dir);
	meta::write(
		&dir,
		&index::Meta {
			gap: vec![Gap {
				from: BUILT_FROM.to_owned(),
				to: "2026-08-25 00:00:03.000000+00:00".to_owned(),
			}],
			..built_meta()
		},
	)
	.unwrap();

	dir
}

fn newer_published() -> Vec<Reply> {
	vec![published_reply(&[full_dump::NEWER])]
}

#[test]
fn an_index_without_a_hole_needs_no_repair() {
	let scripted = Scripted::new("repair_whole", Vec::new());
	let dir = index::dir(scripted.cache());
	complete(&dir);

	let listen = repaired(&dir, &scripted.source(), &mut Vec::new(), &Unable).unwrap();

	assert!(listen.is_none());
	assert_eq!(scripted.script().calls(), Vec::new());
}

#[test]
fn an_index_whose_meta_cannot_be_read_cannot_be_repaired() {
	let scripted = Scripted::new("repair_unmeta", Vec::new());
	let dir = holed(&scripted);
	fs::write(dir.join(META), b"not json").unwrap();

	let failure = repaired(&dir, &scripted.source(), &mut Vec::new(), &Unable).unwrap_err();

	assert!(failure.to_string().contains("cannot read"), "{failure}");
}

#[test]
fn a_listing_that_cannot_be_read_leaves_the_hole_as_it_stands_and_says_so() {
	let scripted = Scripted::new("repair_unlisted", Vec::new());
	let dir = holed(&scripted);
	let mut out = Vec::new();

	let listen = repaired(&dir, &scripted.source(), &mut out, &Unable).unwrap();

	assert!(listen.is_none());
	assert!(said(&out).starts_with(KEEPING), "{}", said(&out));
}

#[test]
fn a_writer_refusing_the_listing_failure_stops_the_repair() {
	let scripted = Scripted::new("repair_unsaid", Vec::new());
	let dir = holed(&scripted);

	let failure = repaired(
		&dir,
		&scripted.source(),
		&mut Refusing::to_say("cannot read what is published"),
		&Unable,
	)
	.unwrap_err();

	assert_eq!(
		failure.to_string(),
		"refused to say cannot read what is published"
	);
}

#[test]
fn a_hole_no_newer_dump_fills_is_left_as_it_stands() {
	let scripted = Scripted::new(
		"repair_nothing_newer",
		vec![published_reply(&[full_dump::DUMP])],
	);
	let dir = holed(&scripted);
	let mut out = Vec::new();

	let listen = repaired(&dir, &scripted.source(), &mut out, &Unable).unwrap();

	assert!(listen.is_none());
	assert_eq!(said(&out), "");
}

#[test]
fn a_newer_dump_is_fetched_to_repair_the_hole_when_the_person_agrees() {
	let scripted = Scripted::new(
		"repair_agreed",
		[newer_published(), fetch_reply_list()].concat(),
	);
	let dir = holed(&scripted);
	planted(scripted.cache(), full_dump::NEWER_STAMP);
	let mut out = Vec::new();

	let listen = repaired(&dir, &scripted.source(), &mut out, &Accept)
		.unwrap()
		.unwrap();

	assert_eq!(listen.name, full_dump::NEWER_STAMP);
	assert!(listen.dir.join("0.parquet").exists());
	let said = said(&out);
	assert!(
		said.contains("the index has a hole no incremental can fill, only a full dump repairs it"),
		"{said}"
	);
}

#[test]
fn a_dump_the_person_declined_is_remembered_and_not_asked_about_again() {
	let scripted = Scripted::new(
		"repair_declined",
		[
			newer_published(),
			fetch_reply_list().into_iter().take(1).collect(),
			newer_published(),
		]
		.concat(),
	);
	let dir = holed(&scripted);

	let first = repaired(&dir, &scripted.source(), &mut Vec::new(), &Refuse).unwrap();
	let again = repaired(&dir, &scripted.source(), &mut Vec::new(), &Unable).unwrap();

	assert!(first.is_none());
	assert!(again.is_none());
	assert_eq!(
		fs::read_to_string(scripted.cache().join("dump").join("declined-full")).unwrap(),
		full_dump::NEWER
	);
}

#[test]
fn a_dump_that_cannot_be_fetched_stops_the_repair() {
	let scripted = Scripted::new("repair_unfetched", newer_published());
	let dir = holed(&scripted);

	let failure = repaired(&dir, &scripted.source(), &mut Vec::new(), &Accept).unwrap_err();

	assert!(
		failure.to_string().starts_with("failed to execute rsync"),
		"{failure}"
	);
}

#[test]
fn a_repair_asked_to_keep_is_still_a_repair() {
	let scripted = Scripted::new(
		"repair_kept",
		[newer_published(), fetch_reply_list()].concat(),
	);
	let dir = holed(&scripted);
	planted(scripted.cache(), full_dump::NEWER_STAMP);
	let mut out = Vec::new();

	let listen = repaired(&dir, &scripted.kept(), &mut out, &Accept).unwrap();

	assert!(listen.is_some());
	assert!(
		said(&out).contains("DECLARATIVE_LISTEN_KEEP is set, keeping"),
		"{}",
		said(&out)
	);
}
