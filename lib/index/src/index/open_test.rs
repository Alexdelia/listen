use std::{fs, path::PathBuf};

use crate::{
	index::{
		layout::{
			ARTIST_LINK, RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_LISTEN, USER_STAT,
			shard,
		},
		meta::write,
		open::open,
		test_support::{BUILT_FROM, meta, parquet},
	},
	test_support::scratch,
};

fn laid_out(tag: &str) -> PathBuf {
	let dir = scratch::of("open", tag);
	write(&dir, &meta()).unwrap();

	for part in [
		RECORDING,
		RECORDING_ARTIST,
		RECORDING_LISTENER,
		USER_STAT,
		ARTIST_LINK,
	] {
		parquet(&dir.join(part));
	}
	fs::create_dir_all(dir.join(USER_LISTEN)).unwrap();
	parquet(&dir.join(USER_LISTEN).join(shard(0)));

	dir
}

#[test]
fn an_index_is_opened_with_a_view_per_part_and_the_meta_it_was_written_with() {
	let dir = laid_out("whole");

	let index = open(&dir).unwrap();

	assert_eq!(index.meta.dump, BUILT_FROM);
	for view in [
		"recording",
		"recording_artist",
		"recording_listener",
		"user_listen",
		"user_stat",
		"artist_link",
	] {
		let rows: i64 = index
			.db
			.query_row(&format!("select count(*) from {view}"), [], |row| {
				row.get(0)
			})
			.unwrap();
		assert_eq!(rows, 1, "{view}");
	}
}

#[test]
fn a_directory_without_a_meta_is_not_an_index() {
	let dir = scratch::of("open", "metaless");

	let error = open(&dir).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", dir.join("meta.json").display())
	);
}

#[test]
fn an_index_whose_session_cannot_spill_is_not_opened() {
	let dir = laid_out("unspillable");
	fs::write(dir.join("spill"), "a file").unwrap();

	let error = open(&dir).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", dir.join("spill").display())
	);
}

#[test]
fn an_index_missing_a_part_is_not_opened() {
	let dir = laid_out("partless");
	fs::remove_file(dir.join(USER_STAT)).unwrap();

	drop(open(&dir).unwrap_err());
}

#[test]
fn an_index_whose_directory_name_holds_a_quote_is_opened() {
	let dir = laid_out("it's quoted");

	let index = open(&dir).unwrap();

	let rows: i64 = index
		.db
		.query_row("select count(*) from user_listen", [], |row| row.get(0))
		.unwrap();
	assert_eq!(rows, 1);
}
