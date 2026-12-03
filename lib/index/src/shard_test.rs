use std::fs;

use crate::{
	shard::{held, of, quoted},
	test_support::scratch,
};

#[test]
fn a_shard_list_becomes_a_duckdb_array() {
	let shard = vec!["/dump/0.parquet".to_owned(), "/dump/1.parquet".to_owned()];

	assert_eq!(
		quoted(&shard),
		"['/dump/0.parquet','/dump/1.parquet']".to_owned()
	);
}

#[test]
fn a_single_shard_still_becomes_an_array() {
	assert_eq!(
		quoted(&["/dump/0.parquet".to_owned()]),
		"['/dump/0.parquet']".to_owned()
	);
}

#[test]
fn a_directory_with_no_parquet_is_refused() {
	let dir = scratch::of("shard", "empty");

	assert!(of(&dir).is_err());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_directory_with_no_parquet_holds_no_shard() {
	let dir = scratch::of("shard", "held");
	fs::write(dir.join("COPYING"), b"").unwrap();

	assert!(held(&dir).unwrap().is_none());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn only_parquet_counts_as_a_shard_and_the_order_is_stable() {
	let dir = scratch::of("shard", "mixed");
	for name in ["1.parquet", "0.parquet", "TIMESTAMP", "COPYING"] {
		fs::write(dir.join(name), b"").unwrap();
	}

	let shard = of(&dir).unwrap().path;

	assert_eq!(shard.len(), 2, "{shard:?}");
	assert!(shard[0].ends_with("0.parquet"), "{shard:?}");
	assert!(shard[1].ends_with("1.parquet"), "{shard:?}");
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn how_the_dump_is_sliced_is_read_off_what_the_shards_weigh() {
	let dir = scratch::of("shard", "weight");
	fs::write(dir.join("0.parquet"), b"payload").unwrap();
	fs::write(dir.join("1.parquet"), b"load").unwrap();

	assert_eq!(of(&dir).unwrap().bytes, 11);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_directory_that_cannot_be_listed_is_named_in_the_error() {
	let dir = scratch::of("shard", "absent").join("nothing");

	let failed = held(&dir).err().unwrap();

	assert_eq!(failed.to_string(), format!("cannot list {}", dir.display()));
	fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}

#[test]
fn a_dump_with_no_shard_says_where_it_looked() {
	let dir = scratch::of("shard", "nowhere");

	let failed = of(&dir).err().unwrap();

	assert_eq!(
		failed.to_string(),
		format!("no parquet shard under {}", dir.display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_directory_that_cannot_be_listed_is_refused_by_name() {
	let dir = scratch::of("shard", "unlistable").join("nothing");

	let failed = of(&dir).err().unwrap();

	assert_eq!(failed.to_string(), format!("cannot list {}", dir.display()));
	fs::remove_dir_all(dir.parent().unwrap()).unwrap();
}
