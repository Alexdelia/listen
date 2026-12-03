use std::{fs, path::PathBuf};

use crate::{
	index::{
		self,
		layout::{ARTIST_LINK, RECORDING},
		test_support::{BUILT_FROM, complete},
	},
	standing::{ready, standing},
	test_support::scratch,
};

fn cache(tag: &str) -> PathBuf {
	scratch::of("standing", tag)
}

fn built(tag: &str) -> PathBuf {
	let cache = cache(tag);
	complete(&index::dir(&cache));

	cache
}

#[test]
fn a_cache_holding_no_index_is_not_ready() {
	assert!(!ready(&cache("nothing")));
}

#[test]
fn a_cache_holding_a_whole_index_is_ready() {
	assert!(ready(&built("ready")));
}

#[test]
fn an_index_missing_its_artist_link_is_not_ready() {
	let cache = built("unlinked");
	fs::remove_file(index::dir(&cache).join(ARTIST_LINK)).unwrap();

	assert!(!ready(&cache));
}

#[test]
fn a_cache_holding_no_index_has_nothing_as_it_stands() {
	assert!(standing(&cache("empty")).unwrap().is_none());
}

#[test]
fn an_index_missing_its_artist_link_has_nothing_as_it_stands() {
	let cache = built("unlinked_standing");
	fs::remove_file(index::dir(&cache).join(ARTIST_LINK)).unwrap();

	assert!(standing(&cache).unwrap().is_none());
}

#[test]
fn a_whole_index_is_opened_as_it_stands() {
	let index = standing(&built("opened")).unwrap().unwrap();

	assert_eq!(index.meta.dump, BUILT_FROM);
}

#[test]
fn an_index_that_cannot_be_opened_is_an_error() {
	let cache = built("corrupt");
	fs::write(index::dir(&cache).join(RECORDING), b"not a parquet footer").unwrap();

	let failure = standing(&cache).unwrap_err();

	assert!(format!("{failure:?}").contains(RECORDING), "{failure:?}");
}
