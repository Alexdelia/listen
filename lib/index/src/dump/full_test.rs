use std::{
	fs,
	path::{Path, PathBuf},
};

use listen_process::test_support::Script;

use crate::{
	decide::Refuse,
	progress,
	test_support::{
		accept::Accept, clock::fixed, locked::Locked, reply::failed, said::said, scratch,
	},
};

use super::{
	full::{discard, listen, repair, repairable, unpacked},
	listen::test_support::{
		Asking, DUMP, Planted, STAMP_VALUE, checksummed, fetch_reply_list, planted, program_list,
		published_reply,
	},
	test_support::Served,
};

const BASELINE: &str = "2026-07-05 00:00:03.000000+00:00";
const NO_INDEX: &str = "no index yet, the whole dump is read once to build one";
const HOLED: &str = "the index has a hole no incremental can fill, only a full dump repairs it";

fn banner(dump: &Planted, reason: &str) -> String {
	let bytes = progress::bytes(dump.size());

	format!(
		"\nlisten dump {DUMP}: {bytes}, +{bytes} unpacked, deleted once index built\n{reason}\n"
	)
}

fn unpacked_dump(dump: &Planted) -> PathBuf {
	let dir = dump.root.join("listen");
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join("0.parquet"), "").unwrap();

	dir
}

fn cache_that_is_a_file(tag: &str) -> PathBuf {
	let cache = scratch::of("full", tag).join("cache");
	fs::write(&cache, "").unwrap();

	cache
}

fn cannot_create(cache: &Path) -> String {
	format!("cannot create {}", cache.join("dump").display())
}

fn fetch_script(dump: &Planted) -> Script {
	let mut reply_list = vec![published_reply(&[DUMP])];
	reply_list.extend(fetch_reply_list(dump.size()));

	Script::new(reply_list)
}

#[test]
fn a_dump_already_unpacked_is_taken_without_asking_anyone() {
	let dump = planted("found");
	let dir = unpacked_dump(&dump);
	let script = Script::new(vec![]);
	let asking = Asking::answering(true);
	let served = dump.served();

	let taken = listen(
		&served.mirror(&script, &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache,
		&asking,
	)
	.unwrap();

	assert_eq!(taken.dir, dir);
	assert_eq!(program_list(&script), Vec::<String>::new());
	assert_eq!(asking.asked(), []);
}

#[test]
fn no_dump_unpacked_means_the_newest_published_one_is_fetched_for_want_of_an_index() {
	let dump = planted("fetched");
	checksummed(&dump);
	let script = fetch_script(&dump);
	let asking = Asking::answering(true);
	let mut err = Vec::new();
	let served = dump.served();

	let taken = listen(
		&served.mirror(&script, &fixed()),
		&mut err,
		false,
		&dump.cache,
		&asking,
	)
	.unwrap();

	assert_eq!(taken.name, STAMP_VALUE);
	assert_eq!(said(&err), banner(&dump, NO_INDEX));
	assert_eq!(asking.asked(), [("download".to_owned(), true)]);
	assert_eq!(
		program_list(&script),
		["rsync", "rsync", "rsync", "sha256sum"]
	);
}

#[test]
fn a_fetch_nobody_agrees_to_is_a_cancellation() {
	let dump = planted("cancelled");
	let served = dump.served();

	let error = listen(
		&served.mirror(&fetch_script(&dump), &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache,
		&Refuse,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "cancelled");
}

#[test]
fn a_fetch_that_fails_is_reported() {
	let dump = planted("failed");
	let served = dump.served();

	let error = listen(
		&served.mirror(&Script::new(vec![failed(5, "refused")]), &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache,
		&Accept,
	)
	.unwrap_err();

	assert!(error.to_string().starts_with("rsync could not list"));
}

#[test]
fn an_unpacked_dump_that_cannot_be_listed_is_reported() {
	let dump = planted("unreadable");
	let dir = unpacked_dump(&dump);
	let unreadable = Locked::unreadable(&dir);
	let served = dump.served();

	let error = listen(
		&served.mirror(&Script::new(vec![]), &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache,
		&Accept,
	)
	.unwrap_err();

	drop(unreadable);
	assert_eq!(error.to_string(), format!("cannot list {}", dir.display()));
}

#[test]
fn a_cache_that_is_a_file_cannot_hold_the_dump_to_fetch() {
	let cache = cache_that_is_a_file("listen");
	let served = Served::refusing();

	let error = listen(
		&served.mirror(&Script::new(vec![]), &fixed()),
		&mut Vec::new(),
		false,
		&cache,
		&Accept,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), cannot_create(&cache));
}

#[test]
fn nothing_unpacked_is_no_dump() {
	let dump = planted("nothing");

	assert!(unpacked(&dump.cache).unwrap().is_none());
}

#[test]
fn an_unpacked_dump_is_found_in_the_cache() {
	let dump = planted("present");
	let dir = unpacked_dump(&dump);

	assert_eq!(
		unpacked(&dump.cache).unwrap().map(|found| found.dir),
		Some(dir)
	);
}

#[test]
fn a_cache_that_is_a_file_holds_no_unpacked_dump() {
	let cache = cache_that_is_a_file("unpacked");

	let error = unpacked(&cache).unwrap_err();

	assert_eq!(error.to_string(), cannot_create(&cache));
}

#[test]
fn a_dump_is_released_unless_it_is_kept() {
	let dump = planted("discarded");
	let dir = unpacked_dump(&dump);
	let found = unpacked(&dump.cache).unwrap().unwrap();
	let mut err = Vec::new();

	discard(&mut err, &found, true).unwrap();
	assert!(dir.exists());

	discard(&mut err, &found, false).unwrap();
	assert!(!dir.exists());
	assert_eq!(
		said(&err),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\nindex built, releasing its 0 B dump\n",
			dir.display()
		)
	);
}

#[test]
fn a_dump_published_past_the_baseline_is_what_repairs_a_hole() {
	let dump = planted("repairable");
	let script = Script::new(vec![published_reply(&[DUMP])]);

	assert_eq!(
		repairable(&script, &dump.cache, BASELINE)
			.unwrap()
			.as_deref(),
		Some(DUMP)
	);
}

#[test]
fn a_dump_that_is_the_baseline_repairs_nothing() {
	let dump = planted("current");
	let script = Script::new(vec![published_reply(&[DUMP])]);

	assert_eq!(
		repairable(&script, &dump.cache, "2026-07-12 00:00:04.001868+00:00").unwrap(),
		None
	);
}

#[test]
fn a_dump_declined_before_is_not_offered_again() {
	let dump = planted("declined");
	fs::write(dump.root.join("declined-full"), format!("{DUMP}\n")).unwrap();
	let script = Script::new(vec![published_reply(&[DUMP])]);

	assert_eq!(repairable(&script, &dump.cache, BASELINE).unwrap(), None);
}

#[test]
fn another_dump_declined_before_does_not_hide_this_one() {
	let dump = planted("other_declined");
	fs::write(dump.root.join("declined-full"), "another-dump").unwrap();
	let script = Script::new(vec![published_reply(&[DUMP])]);

	assert_eq!(
		repairable(&script, &dump.cache, BASELINE)
			.unwrap()
			.as_deref(),
		Some(DUMP)
	);
}

#[test]
fn a_baseline_that_cannot_be_read_repairs_nothing() {
	let dump = planted("unreadable_baseline");

	let error = repairable(&Script::new(vec![]), &dump.cache, "not a timestamp").unwrap_err();

	assert_eq!(
		error.to_string(),
		"cannot read the timestamp not a timestamp"
	);
}

#[test]
fn a_cache_that_is_a_file_holds_no_dump_to_repair_from() {
	let cache = cache_that_is_a_file("repairable");

	let error = repairable(&Script::new(vec![]), &cache, BASELINE).unwrap_err();

	assert_eq!(error.to_string(), cannot_create(&cache));
}

#[test]
fn a_listing_that_fails_repairs_nothing() {
	let dump = planted("repairable_failed");
	let script = Script::new(vec![failed(5, "refused")]);

	let error = repairable(&script, &dump.cache, BASELINE).unwrap_err();

	assert!(error.to_string().starts_with("rsync could not list"));
}

#[test]
fn a_hole_is_repaired_from_the_dump_it_was_offered_for_want_of_a_better_one() {
	let dump = planted("repaired");
	checksummed(&dump);
	let script = Script::new(fetch_reply_list(dump.size()));
	let asking = Asking::answering(true);
	let mut err = Vec::new();
	let served = dump.served();

	let taken = repair(
		&served.mirror(&script, &fixed()),
		&mut err,
		false,
		&dump.cache,
		DUMP,
		&asking,
	)
	.unwrap()
	.unwrap();

	assert_eq!(taken.name, STAMP_VALUE);
	assert_eq!(said(&err), banner(&dump, HOLED));
	assert_eq!(asking.asked(), [("download".to_owned(), false)]);
	assert!(!dump.root.join("declined-full").exists());
}

#[test]
fn a_repair_nobody_agrees_to_is_declined_for_good() {
	let dump = planted("repair_declined");
	let served = dump.served();

	let taken = repair(
		&served.mirror(&Script::new(fetch_reply_list(dump.size())), &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache,
		DUMP,
		&Refuse,
	)
	.unwrap();

	assert!(taken.is_none());
	let offered_again = repairable(
		&Script::new(vec![published_reply(&[DUMP])]),
		&dump.cache,
		BASELINE,
	)
	.unwrap();
	assert_eq!(offered_again, None);
}

#[test]
fn a_decline_that_cannot_be_remembered_is_reported() {
	let dump = planted("repair_unwritable");
	fs::create_dir_all(dump.root.join("declined-full")).unwrap();
	let served = dump.served();

	let error = repair(
		&served.mirror(&Script::new(fetch_reply_list(dump.size())), &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache,
		DUMP,
		&Refuse,
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", dump.root.join("declined-full").display())
	);
}

#[test]
fn a_repair_whose_fetch_fails_is_reported_and_not_declined() {
	let dump = planted("repair_failed");
	let served = dump.served();

	let error = repair(
		&served.mirror(&Script::new(vec![]), &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache,
		DUMP,
		&Accept,
	)
	.unwrap_err();

	assert!(error.to_string().starts_with("failed to execute rsync"));
	assert!(!dump.root.join("declined-full").exists());
}

#[test]
fn a_cache_that_is_a_file_holds_no_dump_to_repair_into() {
	let cache = cache_that_is_a_file("repair");
	let served = Served::refusing();

	let error = repair(
		&served.mirror(&Script::new(vec![]), &fixed()),
		&mut Vec::new(),
		false,
		&cache,
		DUMP,
		&Accept,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), cannot_create(&cache));
}
