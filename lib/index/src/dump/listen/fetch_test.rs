use std::io::Write;

use listen_process::test_support::Script;

use crate::{
	decide::{Decide, Refuse},
	dump::rsync::HOST,
	dump::test_support::Served,
	progress,
	test_support::{
		accept::Accept,
		argument,
		clock::fixed,
		refusing::Refusing,
		reply::{failed, printed},
		said::said,
		unable::Unable,
	},
};

use super::{
	Listen,
	download::Download,
	fetch::{fetch, fetch_named},
	offer::Offer,
	test_support::{
		ARCHIVE, Asking, CHECKSUM, DUMP, Planted, STAMP_VALUE, checksummed, fetch_reply_list,
		planted, program_list, published_reply, url,
	},
};

const OFFER: Offer = Offer {
	default: true,
	reason: "no index yet",
};
const BANNER: &str = "no index yet\n";

fn banner(dump: &Planted) -> String {
	let bytes = progress::bytes(dump.size());

	format!("\nlisten dump {DUMP}: {bytes}, +{bytes} unpacked, deleted once index built\n{BANNER}")
}

fn named(
	dump: &Planted,
	script: &Script,
	err: &mut dyn Write,
	keep: bool,
	decide: &dyn Decide,
) -> miette::Result<Option<Listen>> {
	let served = dump.served();

	fetch_named(
		&served.mirror(script, &fixed()),
		err,
		keep,
		&Download {
			dump: DUMP,
			offer: &OFFER,
			root: &dump.root,
		},
		decide,
	)
}

fn newest(dump: &Planted, script: &Script, err: &mut dyn Write) -> miette::Result<Option<Listen>> {
	let served = dump.served();

	fetch(
		&served.mirror(script, &fixed()),
		err,
		false,
		&dump.root,
		&OFFER,
		&Accept,
	)
}

fn listed_only(line: &str) -> Script {
	Script::new(vec![printed(line)])
}

#[test]
fn a_published_dump_is_pulled_checked_unpacked_and_named_after_its_timestamp() {
	let dump = planted("whole");
	checksummed(&dump);
	let script = Script::new(fetch_reply_list(dump.size()));
	let mut err = Vec::new();

	let listen = named(&dump, &script, &mut err, false, &Accept)
		.unwrap()
		.unwrap();

	assert_eq!(listen.name, STAMP_VALUE);
	assert_eq!(listen.dir, dump.root.join("listen"));
	assert!(listen.dir.join("0.parquet").exists());
	assert!(!dump.root.join(ARCHIVE).exists());
	assert!(!dump.root.join(CHECKSUM).exists());
	assert_eq!(said(&err), banner(&dump));
	assert_eq!(program_list(&script), ["rsync", "rsync", "sha256sum"]);
}

#[test]
fn the_archive_and_its_checksum_come_from_the_directory_the_dump_is_published_in() {
	let dump = planted("calls");
	checksummed(&dump);
	let script = Script::new(fetch_reply_list(dump.size()));

	drop(named(&dump, &script, &mut Vec::new(), false, &Accept).unwrap());

	let call_list = script.calls();
	assert_eq!(argument::of(&call_list[0]), ["--list-only", &url()]);
	assert_eq!(
		argument::of(&call_list[1]),
		[
			"--quiet".to_owned(),
			format!("{}{CHECKSUM}", url()),
			dump.root.join(CHECKSUM).to_string_lossy().into_owned()
		]
	);
	assert_eq!(
		argument::of(&call_list[2]),
		["--check", "--ignore-missing", CHECKSUM]
	);
}

#[test]
fn the_download_is_asked_with_the_default_the_offer_carries() {
	let dump = planted("default");
	let asking = Asking::answering(true);

	drop(
		named(
			&dump,
			&Script::new(fetch_reply_list(dump.size())),
			&mut Vec::new(),
			false,
			&asking,
		)
		.unwrap(),
	);

	assert_eq!(asking.asked(), [("download".to_owned(), true)]);
}

#[test]
fn a_refused_download_pulls_nothing() {
	let dump = planted("refused");
	let script = Script::new(fetch_reply_list(dump.size()));
	let mut err = Vec::new();

	let taken = named(&dump, &script, &mut err, false, &Refuse).unwrap();

	assert!(taken.is_none());
	assert_eq!(program_list(&script), ["rsync"]);
	assert!(!dump.root.join(ARCHIVE).exists());
	assert_eq!(said(&err), banner(&dump));
}

#[test]
fn a_question_nobody_can_answer_stops_the_download() {
	let dump = planted("unable");
	let script = Script::new(fetch_reply_list(dump.size()));

	let error = named(&dump, &script, &mut Vec::new(), false, &Unable).unwrap_err();

	assert_eq!(error.to_string(), "no terminal to ask on");
	assert_eq!(script.calls().len(), 1);
}

#[test]
fn a_dump_line_that_cannot_be_said_stops_the_download_before_the_question() {
	let dump = planted("unsaid");
	let asking = Asking::answering(true);
	let mut err = Refusing::to_say("listen dump");

	let error = named(
		&dump,
		&Script::new(fetch_reply_list(dump.size())),
		&mut err,
		false,
		&asking,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused to say listen dump");
	assert_eq!(asking.asked(), []);
}

#[test]
fn a_directory_listing_no_archive_is_reported() {
	let dump = planted("no_archive");
	let script = listed_only("-rw-r--r-- 9 2026/07/12 00:00:04 notes.txt\n");

	let error = named(&dump, &script, &mut Vec::new(), false, &Accept).unwrap_err();

	assert_eq!(error.to_string(), format!("no .tar inside {}", url()));
}

#[test]
fn a_directory_that_cannot_be_listed_is_reported() {
	let dump = planted("unlisted");

	let error = named(&dump, &Script::new(vec![]), &mut Vec::new(), false, &Accept).unwrap_err();

	assert!(error.to_string().starts_with("failed to execute rsync"));
}

#[test]
fn a_dump_larger_than_the_free_space_is_refused_once_the_question_is_answered() {
	let dump = planted("short");
	let script =
		listed_only("-rw-r--r-- 9,000,000,000,000,000,000 2026/07/12 00:00:04 listens.tar\n");
	let asking = Asking::answering(true);

	let error = named(&dump, &script, &mut Vec::new(), false, &asking).unwrap_err();

	assert!(error.to_string().starts_with("the dump needs"));
	assert_eq!(asking.asked(), [("download".to_owned(), true)]);
	assert_eq!(script.calls().len(), 1);
}

#[test]
fn an_archive_that_cannot_be_transferred_is_never_checked() {
	let dump = planted("unpulled");
	let served = Served::refusing();
	let script = Script::new(vec![printed(&listing(&dump))]);

	let error = fetch_named(
		&served.mirror(&script, &fixed()),
		&mut Vec::new(),
		false,
		&Download {
			dump: DUMP,
			offer: &OFFER,
			root: &dump.root,
		},
		&Accept,
	)
	.unwrap_err();

	assert!(
		error
			.to_string()
			.ends_with(&format!("{ARCHIVE} answered 404")),
		"{error}"
	);
	assert_eq!(script.calls().len(), 1);
}

#[test]
fn an_archive_that_arrives_shorter_than_published_is_not_unpacked() {
	let dump = planted("short_arrival");
	let served = dump.served();
	let script = Script::new(vec![printed(&format!(
		"-rw-r--r-- {size} 2026/07/12 00:00:04 {ARCHIVE}\n",
		size = dump.size() + 1
	))]);

	let error = fetch_named(
		&served.mirror(&script, &fixed()),
		&mut Vec::new(),
		false,
		&Download {
			dump: DUMP,
			offer: &OFFER,
			root: &dump.root,
		},
		&Accept,
	)
	.unwrap_err();

	assert!(error.to_string().contains("no longer holds"), "{error}");
	assert!(!dump.root.join("listen").exists());
}

#[test]
fn a_checksum_rsync_cannot_fetch_stops_the_dump() {
	let dump = planted("unfetched");
	let script = Script::new(vec![printed(&listing(&dump)), failed(23, "gone")]);

	let error = named(&dump, &script, &mut Vec::new(), false, &Accept).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("rsync could not fetch {}{CHECKSUM}\ngone", url())
	);
}

#[test]
fn an_archive_whose_checksum_does_not_match_is_never_unpacked() {
	let dump = planted("mismatch");
	checksummed(&dump);
	let script = Script::new(vec![
		printed(&listing(&dump)),
		printed(""),
		failed(1, "listens.tar: FAILED\n"),
	]);

	let error = named(&dump, &script, &mut Vec::new(), false, &Accept).unwrap_err();

	assert_eq!(
		error.to_string(),
		"a downloaded archive does not match its published checksum"
	);
	assert!(!dump.root.join("listen").exists());
}

#[test]
fn a_kept_archive_and_checksum_stay_and_are_said_to_be_kept() {
	let dump = planted("kept");
	checksummed(&dump);
	let mut err = Vec::new();

	drop(
		named(
			&dump,
			&Script::new(fetch_reply_list(dump.size())),
			&mut err,
			true,
			&Accept,
		)
		.unwrap(),
	);

	assert!(dump.root.join(ARCHIVE).exists());
	assert!(dump.root.join(CHECKSUM).exists());
	assert_eq!(
		said(&err),
		format!(
			"{}DECLARATIVE_LISTEN_KEEP is set, keeping {checksum}\nDECLARATIVE_LISTEN_KEEP is set, keeping {archive}\n",
			banner(&dump),
			checksum = dump.root.join(CHECKSUM).display(),
			archive = dump.root.join(ARCHIVE).display()
		)
	);
}

#[test]
fn an_archive_that_cannot_be_said_to_be_kept_is_reported() {
	let dump = planted("keeping");
	let mut err = Refusing::to_say("keeping");

	let error = named(
		&dump,
		&Script::new(fetch_reply_list(dump.size())),
		&mut err,
		true,
		&Accept,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused to say keeping");
	assert!(dump.root.join(ARCHIVE).exists());
}

#[test]
fn the_newest_published_dump_is_the_one_fetched() {
	let dump = planted("newest");
	let mut reply_list = vec![published_reply(&[
		"listenbrainz-dump-2592-20260705-000003-full",
		DUMP,
		"LATEST",
	])];
	reply_list.extend(fetch_reply_list(dump.size()));
	let script = Script::new(reply_list);

	let listen = newest(&dump, &script, &mut Vec::new()).unwrap().unwrap();

	assert_eq!(listen.name, STAMP_VALUE);
	assert_eq!(
		argument::of(&script.calls()[0]),
		["--list-only", &format!("{HOST}/listenbrainz/fullexport/")]
	);
	assert_eq!(argument::of(&script.calls()[1]), ["--list-only", &url()]);
}

#[test]
fn nothing_published_is_nothing_to_fetch() {
	let dump = planted("nothing");

	let error = newest(
		&dump,
		&Script::new(vec![published_reply(&["LATEST"])]),
		&mut Vec::new(),
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		"nothing published under listenbrainz/fullexport"
	);
}

#[test]
fn a_module_that_cannot_be_listed_fetches_nothing() {
	let dump = planted("unpublished");
	let script = Script::new(vec![failed(5, "refused")]);

	let error = newest(&dump, &script, &mut Vec::new()).unwrap_err();

	assert!(error.to_string().starts_with("rsync could not list"));
}

fn listing(dump: &Planted) -> String {
	format!(
		"-rw-r--r-- {size} 2026/07/12 00:00:04 {ARCHIVE}\n",
		size = dump.size()
	)
}
