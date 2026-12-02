use crate::dump::rsync::list::parse;

#[test]
fn a_listing_line_yields_a_name_and_a_size() {
	let entry = parse("-rw-r--r-- 205,073,162,240 2026/07/16 19:30:43 dump.tar");

	assert_eq!(
		entry.as_ref().map(|entry| entry.name.as_str()),
		Some("dump.tar")
	);
	assert_eq!(entry.map(|entry| entry.size), Some(205_073_162_240));
}

#[test]
fn a_directory_line_yields_its_name() {
	let entry = parse("drwxr-xr-x 4,096 2026/07/16 19:59:37 listenbrainz-dump-2593-full");

	assert_eq!(
		entry.map(|entry| entry.name),
		Some("listenbrainz-dump-2593-full".to_string())
	);
}

#[test]
fn the_current_and_parent_directory_are_skipped() {
	assert!(parse("drwxr-xr-x 4,096 2026/07/16 19:49:39 .").is_none());
	assert!(parse("drwxr-xr-x 4,096 2026/07/16 19:49:39 ..").is_none());
}

#[test]
fn a_short_line_is_not_a_listing() {
	assert!(parse("").is_none());
	assert!(parse("receiving file list ... done").is_none());
}
