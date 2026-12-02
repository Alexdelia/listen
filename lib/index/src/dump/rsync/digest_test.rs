use std::{fs, path::Path};

use crate::dump::rsync::digest::{DIGEST_LEN, digest_owner, lone_digest, verify};

const PAYLOAD: &[u8] = b"payload";
const PAYLOAD_DIGEST: &str = "239f59ed55e737c77147cf55ad0c1b030b6d7ee748a7426952f9b852d5a935e5";

fn archive(dir: &Path, sums: &str, published: &str) {
	let _ = fs::write(dir.join("dump.tar"), PAYLOAD);
	let _ = fs::write(dir.join(sums), published);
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
	let dir = crate::test_support::scratch::of("rsync", "lone");
	archive(&dir, "dump.tar.sha256", &format!("{PAYLOAD_DIGEST}\n"));

	assert!(verify(&dir, "dump.tar.sha256").is_ok());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_archive_against_another_lone_digest_is_corrupt() {
	let dir = crate::test_support::scratch::of("rsync", "lone_corrupt");
	archive(&dir, "dump.tar.sha256", &"0".repeat(DIGEST_LEN));

	assert!(verify(&dir, "dump.tar.sha256").is_err());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_archive_listed_in_a_checksum_list_verifies() {
	let dir = crate::test_support::scratch::of("rsync", "list");
	archive(&dir, "SHA256SUMS", &format!("{PAYLOAD_DIGEST} *dump.tar\n"));

	assert!(verify(&dir, "SHA256SUMS").is_ok());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_checksum_skips_verification() {
	let dir = crate::test_support::scratch::of("rsync", "absent");

	assert!(verify(&dir, "SHA256SUMS").is_ok());
	let _ = fs::remove_dir_all(&dir);
}
