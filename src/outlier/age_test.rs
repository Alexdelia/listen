use const_format::formatcp;

use crate::{
	declaration::Source,
	outlier::age::{SECOND_PER_DAY, parse_log, split_source},
};

const AAAA: &str = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
const BBBB: &str = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";
const CCCC: &str = "cccccccc-cccc-cccc-cccc-cccccccccccc";
const OLD: &str = "dddddddd-dddd-dddd-dddd-dddddddddddd";
const SWAP: &str = "eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee";
const BORN: &str = "ffffffff-ffff-ffff-ffff-ffffffffffff";

fn id(mbid: &str) -> Source {
	mbid.parse().unwrap_or_default()
}

const LOG: &str = formatcp!(
	"\
100000
diff --git a/listen.ron b/listen.ron
--- a/listen.ron
+++ b/listen.ron
@@ -0,0 +1,3 @@
+[
+\t(s: \"{AAAA}\", q: 4, playlist: []),
+\t// (s: \"{CCCC}\", q: 2, playlist: []),
300000
diff --git a/listen.ron b/listen.ron
--- a/listen.ron
+++ b/listen.ron
@@ -1,3 +1,4 @@
-\t(s: \"{AAAA}\", q: 4, playlist: []),
+\t(s: \"{AAAA}\", q: 2, playlist: []),
+\t(s: \"{BBBB}\", q: 1, playlist: []),
+\t(s: \"{CCCC}\", q: 2, playlist: []),"
);

#[test]
fn extract_source() {
	assert_eq!(
		split_source(formatcp!("\t(s: \"{AAAA}\", q: 4")),
		Some(("\t(s: \"\", q: 4".to_string(), id(AAAA)))
	);
}

#[test]
fn skip_comment() {
	assert_eq!(split_source(formatcp!("// (s: \"{CCCC}\", q: 2")), None);
}

#[test]
fn skip_invalid_mbid() {
	assert_eq!(split_source("\t(s: \"not-an-mbid\", q: 4"), None);
}

#[test]
fn no_source() {
	assert_eq!(split_source("["), None);
}

#[test]
fn edit_keeps_first_added_date() {
	let age = parse_log(LOG, 300_000 + 5 * SECOND_PER_DAY);

	assert_eq!(age.get(&id(AAAA)), Some(&7));
	assert_eq!(age.get(&id(BBBB)), Some(&5));
}

#[test]
fn uncommenting_counts_as_added() {
	let age = parse_log(LOG, 300_000 + 5 * SECOND_PER_DAY);

	assert_eq!(age.get(&id(CCCC)), Some(&5));
}

const SWAP_LOG: &str = formatcp!(
	"\
100000
diff --git a/listen.ron b/listen.ron
--- a/listen.ron
+++ b/listen.ron
@@ -0,0 +1,1 @@
+\t(s: \"{OLD}\", q: 2, playlist: [\"aggressive\"]),
300000
diff --git a/listen.ron b/listen.ron
--- a/listen.ron
+++ b/listen.ron
@@ -1,1 +1,2 @@
-\t(s: \"{OLD}\", q: 2, playlist: [\"aggressive\"]),
+\t(s: \"{SWAP}\", q: 2, playlist: [\"aggressive\"]),
+\t(s: \"{BORN}\", q: 2, playlist: []),"
);

#[test]
fn source_swap_inherits_first_added_date() {
	let age = parse_log(SWAP_LOG, 300_000 + 5 * SECOND_PER_DAY);

	assert_eq!(age.get(&id(SWAP)), Some(&7));
	assert_eq!(age.get(&id(BORN)), Some(&5));
}
