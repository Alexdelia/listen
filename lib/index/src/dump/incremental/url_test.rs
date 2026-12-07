use super::url::{dump_url, module_url, pattern};

#[test]
fn the_chain_is_published_under_one_module() {
	assert_eq!(
		module_url(),
		"rsync://data.metabrainz.org/musicbrainz/listenbrainz/incremental/"
	);
}

#[test]
fn a_dump_is_published_under_a_directory_of_its_name() {
	assert_eq!(
		dump_url("listenbrainz-dump-2636-20260822-000002-incremental"),
		"rsync://data.metabrainz.org/musicbrainz/listenbrainz/incremental/listenbrainz-dump-2636-20260822-000002-incremental/"
	);
}

#[test]
fn the_archives_of_the_chain_are_listed_by_the_pattern_they_are_named_after() {
	assert_eq!(pattern(), "listenbrainz-spark-dump-*-incremental.tar");
}
