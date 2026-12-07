use std::fs;

use crate::{
	listener::cache::{Named, read, write},
	test_support::scratch,
};

#[test]
fn a_name_is_cached_under_the_listener_directory_of_the_cache() {
	let cache = scratch::of("listener_cache", "path");

	write(
		&cache,
		"Alexdelia",
		&Named {
			id: Some(35598),
			reach: Some(20_260_823_000_003),
		},
	)
	.unwrap();

	assert_eq!(
		fs::read_to_string(cache.join("listener").join("Alexdelia.json")).unwrap(),
		r#"{"id":35598,"reach":20260823000003}"#
	);
}

#[test]
fn a_cached_name_is_read_back() {
	let cache = scratch::of("listener_cache", "round_trip");
	write(
		&cache,
		"Alexdelia",
		&Named {
			id: None,
			reach: Some(7),
		},
	)
	.unwrap();

	let named = read(&cache, "Alexdelia").unwrap().unwrap();

	assert_eq!(named.id, None);
	assert_eq!(named.reach, Some(7));
}

#[test]
fn a_name_cached_before_the_reach_was_remembered_still_reads() {
	let cache = scratch::of("listener_cache", "legacy");
	fs::create_dir_all(cache.join("listener")).unwrap();
	fs::write(cache.join("listener").join("Alexdelia.json"), r#"{"id":5}"#).unwrap();

	let named = read(&cache, "Alexdelia").unwrap().unwrap();

	assert_eq!(named.id, Some(5));
	assert_eq!(named.reach, None);
}

#[test]
fn a_name_never_cached_reads_as_nothing() {
	let cache = scratch::of("listener_cache", "absent");

	assert!(read(&cache, "Alexdelia").unwrap().is_none());
}

#[test]
fn a_cache_entry_that_cannot_be_read_names_the_file() {
	let cache = scratch::of("listener_cache", "unreadable");
	let path = cache.join("listener").join("Alexdelia.json");
	fs::create_dir_all(&path).unwrap();

	let error = read(&cache, "Alexdelia").err().unwrap();

	assert_eq!(error.to_string(), format!("cannot read {}", path.display()));
}

#[test]
fn a_cache_entry_that_cannot_be_written_names_the_file() {
	let cache = scratch::of("listener_cache", "unwritable");
	let path = cache.join("listener").join("Alexdelia.json");
	fs::create_dir_all(&path).unwrap();

	let error = write(
		&cache,
		"Alexdelia",
		&Named {
			id: Some(1),
			reach: None,
		},
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", path.display())
	);
}
