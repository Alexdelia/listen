use std::path::Path;

use crate::{OVER, Source, test_support::scripted::Scripted};

#[test]
fn a_source_shows_where_it_reads_and_not_what_it_reads_through() {
	let scripted = Scripted::new("source_source", Vec::new());
	let source = Source {
		cache: Path::new("/cache"),
		keep: true,
		over: "http://listens.test",
		..scripted.source()
	};

	assert_eq!(
		format!("{source:?}"),
		"Source { cache: \"/cache\", keep: true, over: \"http://listens.test\", .. }"
	);
}

#[test]
fn the_listens_dump_is_read_over_the_metabrainz_mirror_by_default() {
	assert_eq!(OVER, "https://data.metabrainz.org/pub/musicbrainz");
}
