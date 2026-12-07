use std::{fs, path::PathBuf};

use listen_process::test_support::Script;

use crate::{
	dump::rsync::digest::{DIGEST_LEN, checksum, digest_owner, lone_digest, verify},
	test_support::{
		refusing::Refusing,
		reply::{failed, printed},
		said::said,
		scratch,
	},
};

const PAYLOAD_DIGEST: &str = "239f59ed55e737c77147cf55ad0c1b030b6d7ee748a7426952f9b852d5a935e5";
const CORRUPT: &str = "a downloaded archive does not match its published checksum";

fn published(tag: &str, sums: &str, text: &str) -> PathBuf {
	let dir = scratch::of("rsync", tag);
	fs::write(dir.join(sums), text).unwrap();

	dir
}

#[test]
fn a_published_file_holding_only_a_digest_is_a_lone_digest() {
	assert_eq!(lone_digest(PAYLOAD_DIGEST), Some(PAYLOAD_DIGEST));
	assert_eq!(
		lone_digest(&format!("{PAYLOAD_DIGEST}\n")),
		Some(PAYLOAD_DIGEST)
	);
	assert_eq!(lone_digest(&format!("{PAYLOAD_DIGEST}  dump.tar")), None);
	assert_eq!(lone_digest("not a digest"), None);
}

#[test]
fn a_lone_digest_names_the_archive_it_covers() {
	assert_eq!(digest_owner("dump.tar.sha256"), "dump.tar");
	assert_eq!(digest_owner("SHA256SUMS"), "SHA256SUMS");
}

#[test]
fn an_archive_matching_its_lone_digest_verifies() {
	let dir = published("lone", "dump.tar.sha256", &format!("{PAYLOAD_DIGEST}\n"));
	let script = Script::new(vec![printed(&format!("{PAYLOAD_DIGEST}  dump.tar\n"))]);

	verify(&script, &mut Vec::new(), &dir, "dump.tar.sha256").unwrap();

	let call = script.calls().remove(0);
	assert_eq!(call.program(), "sha256sum");
	assert_eq!(call.argument_slice(), ["dump.tar"]);
	assert_eq!(call.dir_path(), Some(dir.as_path()));
}

#[test]
fn a_digest_is_compared_whatever_its_letter_case() {
	let dir = published("lone_case", "dump.tar.sha256", PAYLOAD_DIGEST);
	let script = Script::new(vec![printed(&PAYLOAD_DIGEST.to_uppercase())]);

	verify(&script, &mut Vec::new(), &dir, "dump.tar.sha256").unwrap();
}

#[test]
fn an_archive_against_another_lone_digest_is_corrupt() {
	let dir = published("lone_corrupt", "dump.tar.sha256", &"0".repeat(DIGEST_LEN));
	let script = Script::new(vec![printed(&format!("{PAYLOAD_DIGEST}  dump.tar\n"))]);

	let error = verify(&script, &mut Vec::new(), &dir, "dump.tar.sha256").unwrap_err();

	assert_eq!(error.to_string(), CORRUPT);
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some(format!("delete it under {} and run again", dir.display()))
	);
}

#[test]
fn a_sha256sum_that_prints_no_digest_is_corrupt() {
	let dir = published("lone_blank", "dump.tar.sha256", PAYLOAD_DIGEST);
	let script = Script::new(vec![printed("")]);

	let error = verify(&script, &mut Vec::new(), &dir, "dump.tar.sha256").unwrap_err();

	assert_eq!(error.to_string(), CORRUPT);
}

#[test]
fn a_sha256sum_that_cannot_read_the_archive_says_why() {
	let dir = published("lone_unread", "dump.tar.sha256", PAYLOAD_DIGEST);
	let script = Script::new(vec![failed(
		1,
		"sha256sum: dump.tar: No such file or directory\n",
	)]);

	let error = verify(&script, &mut Vec::new(), &dir, "dump.tar.sha256").unwrap_err();

	assert_eq!(
		error.to_string(),
		"sha256sum could not read dump.tar\nsha256sum: dump.tar: No such file or directory"
	);
}

#[test]
fn a_sha256sum_that_cannot_start_cannot_check_a_lone_digest_either() {
	let dir = published("lone_unstarted", "dump.tar.sha256", PAYLOAD_DIGEST);

	let error = verify(
		&Script::new(Vec::new()),
		&mut Vec::new(),
		&dir,
		"dump.tar.sha256",
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "failed to execute sha256sum");
}

#[test]
fn a_checksum_is_named_after_the_archive_it_covers() {
	assert_eq!(checksum("dump.tar"), "dump.tar.sha256");
}

#[test]
fn an_archive_listed_in_a_checksum_list_verifies() {
	let dir = published(
		"list",
		"SHA256SUMS",
		&format!("{PAYLOAD_DIGEST} *dump.tar\n"),
	);
	let script = Script::new(vec![printed("dump.tar: OK\n")]);

	verify(&script, &mut Vec::new(), &dir, "SHA256SUMS").unwrap();

	let call = script.calls().remove(0);
	assert_eq!(call.program(), "sha256sum");
	assert_eq!(
		call.argument_slice(),
		["--check", "--ignore-missing", "SHA256SUMS"]
	);
	assert_eq!(call.dir_path(), Some(dir.as_path()));
}

#[test]
fn an_archive_the_checksum_list_disowns_is_corrupt() {
	let dir = published(
		"list_corrupt",
		"SHA256SUMS",
		&format!("{PAYLOAD_DIGEST} *dump.tar\n"),
	);
	let script = Script::new(vec![failed(1, "dump.tar: FAILED\n")]);

	let error = verify(&script, &mut Vec::new(), &dir, "SHA256SUMS").unwrap_err();

	assert_eq!(error.to_string(), CORRUPT);
}

#[test]
fn a_sha256sum_that_cannot_start_is_not_taken_for_a_corrupt_archive() {
	let dir = published("list_unstarted", "SHA256SUMS", "dump.tar\n");
	let script = Script::new(Vec::new());

	let error = verify(&script, &mut Vec::new(), &dir, "SHA256SUMS").unwrap_err();

	assert_eq!(error.to_string(), "failed to execute sha256sum");
}

#[test]
fn a_checksum_that_cannot_be_read_names_the_file() {
	let dir = scratch::of("rsync", "unreadable");
	fs::create_dir_all(dir.join("SHA256SUMS")).unwrap();

	let error = verify(
		&Script::new(Vec::new()),
		&mut Vec::new(),
		&dir,
		"SHA256SUMS",
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", dir.join("SHA256SUMS").display())
	);
}

#[test]
fn a_missing_checksum_skips_verification() {
	let dir = scratch::of("rsync", "absent");
	let script = Script::new(Vec::new());
	let mut err = Vec::new();

	verify(&script, &mut err, &dir, "SHA256SUMS").unwrap();

	assert_eq!(
		said(&err),
		"no SHA256SUMS alongside the archive, verification skipped\n"
	);
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_skipped_verification_that_cannot_be_said_fails_the_run() {
	let dir = scratch::of("rsync", "absent_unsaid");
	let mut err = Refusing::to_say("alongside");

	let error = verify(&Script::new(Vec::new()), &mut err, &dir, "SHA256SUMS").unwrap_err();

	assert_eq!(error.to_string(), "refused to say alongside");
}
