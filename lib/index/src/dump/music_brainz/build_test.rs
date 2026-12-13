use std::{
	fs,
	io::{self, Write},
};

use listen_process::{Stream, test_support::Script};

use crate::{
	decide::Refuse,
	dump::{
		music_brainz::build,
		rsync::HOST,
		test_support::{
			ARCHIVE, ARCHIVE_BODY, DUMP, Served, Staged, edge_count, reply_list, staged,
		},
	},
	test_support::{
		accept::Accept,
		argument,
		clock::fixed,
		refusing::Refusing,
		reply::{failed, printed, spawned},
		said::said,
		unable::Unable,
	},
};

const BANNER: &str = "\nartist relations: musicbrainz dump 20260101-000000, 15 B, 2 tables kept, archive deleted after\n";

struct Fading {
	left: usize,
	written: Vec<u8>,
}

impl Fading {
	const fn after(lines: usize) -> Self {
		Self {
			left: lines,
			written: Vec::new(),
		}
	}
}

impl Write for Fading {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		if buf == b"\n" {
			if self.left == 0 {
				return Err(io::Error::other("faded"));
			}
			self.left = self.left.saturating_sub(1);
		}

		self.written.extend_from_slice(buf);

		Ok(buf.len())
	}
}

fn keeping(dump: &Staged, name: &str) -> String {
	format!(
		"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
		dump.root.join(name).display()
	)
}

fn built(dump: &Staged, script: &Script, err: &mut dyn Write, keep: bool) -> miette::Result<()> {
	let served = dump.served();

	build(
		&served.mirror(script, &fixed()),
		err,
		keep,
		&dump.root,
		&dump.link,
		&Accept,
	)
}

fn program_list(script: &Script) -> Vec<String> {
	script
		.calls()
		.iter()
		.map(|call| call.program().to_string_lossy().into_owned())
		.collect()
}

#[test]
fn a_dump_is_downloaded_verified_unpacked_and_loaded_into_the_link() {
	let dump = staged("build_whole");
	let script = Script::new(reply_list());
	let mut err = Vec::new();

	built(&dump, &script, &mut err, false).unwrap();

	assert_eq!(edge_count(&dump.link), 2);
	assert_eq!(said(&err), BANNER);
	assert_eq!(
		program_list(&script),
		["rsync", "rsync", "rsync", "sha256sum", "tar"]
	);
}

#[test]
fn the_dump_is_looked_up_listed_pulled_and_its_checksum_fetched_from_the_published_url() {
	let dump = staged("build_calls");
	let script = Script::new(reply_list());

	built(&dump, &script, &mut Vec::new(), false).unwrap();

	let url = format!("{HOST}/data/fullexport/{DUMP}/");
	let archive = dump.root.join("mbdump.tar.bz2");
	let call_list = script.calls();
	assert_eq!(
		call_list[0].argument_slice(),
		[
			"--quiet",
			&format!("{HOST}/data/fullexport/LATEST"),
			&dump.root.join("LATEST").to_string_lossy()
		]
	);
	assert_eq!(call_list[1].argument_slice(), ["--list-only", &url]);
	assert!(!archive.exists());
	assert_eq!(
		argument::of(&call_list[2]),
		[
			"--quiet".to_owned(),
			format!("{url}SHA256SUMS"),
			dump.root.join("SHA256SUMS").to_string_lossy().into_owned()
		]
	);
	assert_eq!(
		call_list[3].argument_slice(),
		["--check", "--ignore-missing", "SHA256SUMS"]
	);
	assert_eq!(call_list[4].program(), "tar");
	assert_eq!(call_list[4].stdin_stream(), Some(Stream::Piped));
	assert_eq!(script.fed(), [ARCHIVE_BODY.to_vec()]);
}

#[test]
fn what_was_downloaded_and_unpacked_is_deleted_once_loaded() {
	let dump = staged("build_deleted");

	built(&dump, &Script::new(reply_list()), &mut Vec::new(), false).unwrap();

	assert!(!dump.root.join("LATEST").exists());
	assert!(!dump.root.join("SHA256SUMS").exists());
	assert!(!dump.root.join("mbdump.tar.bz2").exists());
	assert!(!dump.root.join("mb").exists());
}

#[test]
fn what_was_downloaded_and_unpacked_stays_when_keeping_and_each_one_says_so() {
	let dump = staged("build_kept");
	let mut err = Vec::new();

	built(&dump, &Script::new(reply_list()), &mut err, true).unwrap();

	assert_eq!(
		said(&err),
		format!(
			"{}{BANNER}{}{}{}",
			keeping(&dump, "LATEST"),
			keeping(&dump, "SHA256SUMS"),
			keeping(&dump, "mbdump.tar.bz2"),
			keeping(&dump, "mb")
		)
	);
	assert!(dump.root.join("mb").exists());
	assert!(dump.root.join("mbdump.tar.bz2").exists());
}

#[test]
fn a_dump_that_cannot_be_looked_up_is_not_listed() {
	let dump = staged("build_unlooked");
	let script = Script::new(Vec::new());

	let error = built(&dump, &script, &mut Vec::new(), false).unwrap_err();

	assert!(error.to_string().starts_with("failed to execute rsync"));
	assert_eq!(script.calls().len(), 1);
}

#[test]
fn a_dump_whose_listing_fails_is_not_downloaded() {
	let dump = staged("build_unlisted");
	let script = Script::new(vec![printed(""), failed(23, "boom\n")]);

	let error = built(&dump, &script, &mut Vec::new(), false).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("rsync could not list {HOST}/data/fullexport/{DUMP}/\nboom")
	);
}

#[test]
fn a_dump_without_the_archive_is_an_error() {
	let dump = staged("build_unarchived");
	let script = Script::new(vec![
		printed(""),
		printed("-rw-r--r-- 9 2026/01/01 00:00:00 mbdump-derived.tar.bz2\n"),
	]);

	let error = built(&dump, &script, &mut Vec::new(), false).unwrap_err();

	assert_eq!(
		error.to_string(),
		"no mbdump.tar.bz2 inside 20260101-000000"
	);
}

#[test]
fn a_dump_bigger_than_the_free_space_is_not_downloaded() {
	let dump = staged("build_short");
	let script = Script::new(vec![
		printed(""),
		printed("-rw-r--r-- 18446744073709551615 2026/01/01 00:00:00 mbdump.tar.bz2\n"),
	]);

	let error = built(&dump, &script, &mut Vec::new(), false).unwrap_err();

	assert!(error.to_string().starts_with("the dump needs"), "{error}");
	assert_eq!(script.calls().len(), 2);
}

#[test]
fn a_banner_that_cannot_be_said_stops_before_asking() {
	let dump = staged("build_unsaid");
	let script = Script::new(reply_list());
	let mut err = Refusing::to_say("artist relations");

	let error = built(&dump, &script, &mut err, false).unwrap_err();

	assert_eq!(error.to_string(), "refused to say artist relations");
	assert_eq!(script.calls().len(), 2);
}

#[test]
fn a_refused_download_is_cancelled_and_says_the_relations_are_required() {
	let dump = staged("build_refused");
	let script = Script::new(reply_list());

	let served = dump.served();

	let error = build(
		&served.mirror(&script, &fixed()),
		&mut Vec::new(),
		false,
		&dump.root,
		&dump.link,
		&Refuse,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "cancelled");
	assert_eq!(script.calls().len(), 2);
}

#[test]
fn a_question_that_cannot_be_asked_stops_the_download() {
	let dump = staged("build_unasked");
	let script = Script::new(reply_list());

	let served = dump.served();

	let error = build(
		&served.mirror(&script, &fixed()),
		&mut Vec::new(),
		false,
		&dump.root,
		&dump.link,
		&Unable,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "no terminal to ask on");
}

#[test]
fn a_download_that_fails_is_not_verified() {
	let dump = staged("build_unpulled");
	let mut reply_list = reply_list();
	reply_list.truncate(2);
	fs::remove_file(dump.root.join(ARCHIVE)).unwrap();

	let error = build(
		&Served::refusing().mirror(&Script::new(reply_list), &fixed()),
		&mut Vec::new(),
		false,
		&dump.root,
		&dump.link,
		&Accept,
	)
	.unwrap_err();

	assert!(
		error.to_string().ends_with("mbdump.tar.bz2 answered 404"),
		"{error}"
	);
}

#[test]
fn an_archive_that_does_not_match_its_checksum_is_not_unpacked() {
	let dump = staged("build_corrupt");
	let mut reply_list = reply_list();
	reply_list[3] = failed(1, "mbdump.tar.bz2: FAILED\n");
	let script = Script::new(reply_list);

	let error = built(&dump, &script, &mut Vec::new(), false).unwrap_err();

	assert_eq!(
		error.to_string(),
		"a downloaded archive does not match its published checksum"
	);
	assert_eq!(script.calls().len(), 4);
}

#[test]
fn an_archive_tar_cannot_unpack_is_not_loaded() {
	let dump = staged("build_unpacked");
	let mut reply_list = reply_list();
	reply_list[4] = spawned(2, "", "tar: unexpected eof");
	let script = Script::new(reply_list);

	let error = built(&dump, &script, &mut Vec::new(), false).unwrap_err();

	assert_eq!(
		error.to_string(),
		"tar could not unpack mbdump.tar.bz2\ntar: unexpected eof"
	);
	assert!(!dump.link.exists());
}

#[test]
fn tables_that_cannot_be_loaded_leave_no_link_and_keep_the_download() {
	let dump = staged("build_unloaded");
	fs::write(dump.root.join("mb").join("artist"), "1\tnot-a-uuid\n2\t2\n").unwrap();

	let error = built(&dump, &Script::new(reply_list()), &mut Vec::new(), false).unwrap_err();

	assert!(error.to_string().contains("not-a-uuid"), "{error}");
	assert!(!dump.link.exists());
	assert!(dump.root.join("mbdump.tar.bz2").exists());
}

#[test]
fn a_kept_archive_that_cannot_be_announced_fails_the_run() {
	let dump = staged("build_archive_unsaid");
	let mut err = Fading::after(3);

	let error = built(&dump, &Script::new(reply_list()), &mut err, true).unwrap_err();

	assert_eq!(error.to_string(), "faded");
	assert_eq!(
		said(&err.written),
		format!(
			"{}{BANNER}{}{}",
			keeping(&dump, "LATEST"),
			keeping(&dump, "SHA256SUMS"),
			keeping(&dump, "mbdump.tar.bz2").trim_end()
		)
	);
	assert!(dump.link.exists());
}

#[test]
fn kept_tables_that_cannot_be_announced_fail_the_run() {
	let dump = staged("build_table_unsaid");
	let mut err = Fading::after(4);

	let error = built(&dump, &Script::new(reply_list()), &mut err, true).unwrap_err();

	assert_eq!(error.to_string(), "faded");
	assert_eq!(
		said(&err.written),
		format!(
			"{}{BANNER}{}{}{}",
			keeping(&dump, "LATEST"),
			keeping(&dump, "SHA256SUMS"),
			keeping(&dump, "mbdump.tar.bz2"),
			keeping(&dump, "mb").trim_end()
		)
	);
	assert!(dump.link.exists());
}
