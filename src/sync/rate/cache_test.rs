use std::fs;

use crate::{
	sync::{
		rate::cache::{Submitted, read, write},
		test_support::source,
	},
	test_support::Scratch,
	world::test_support::Refusing,
};

#[test]
fn a_missing_cache_reads_empty() {
	let scratch = Scratch::new("rate_cache_missing");
	let mut err = Vec::new();

	let submitted = read(scratch.path(), &mut err).expect("read");

	assert_eq!(submitted, Submitted::new());
	assert_eq!(err, Vec::<u8>::new());
}

#[test]
fn a_corrupt_cache_warns_and_reads_empty() {
	let scratch = Scratch::new("rate_cache_corrupt");
	let path = scratch.path().join("rating.json");
	fs::write(&path, "{").expect("a corrupt cache is planted");
	let mut err = Vec::new();

	let submitted = read(scratch.path(), &mut err).expect("read");

	assert!(submitted.is_empty());
	assert_eq!(
		console::strip_ansi_codes(&String::from_utf8(err).expect("text")),
		format!(
			"corrupt rating cache {}, treating as empty\nEOF while parsing an object at line 1 column 1\n",
			path.display()
		)
	);
}

#[test]
fn a_corrupt_cache_warning_refused_is_an_error() {
	let scratch = Scratch::new("rate_cache_corrupt_refused");
	fs::write(scratch.path().join("rating.json"), "{").expect("a corrupt cache is planted");

	assert_eq!(
		read(scratch.path(), &mut Refusing)
			.expect_err("a refused warning is an error")
			.to_string(),
		"refused"
	);
}

#[test]
fn an_unreadable_cache_is_an_error() {
	let scratch = Scratch::new("rate_cache_unreadable");
	let path = scratch.path().join("rating.json");
	fs::create_dir_all(&path).expect("a dir stands where the cache would");

	let error =
		read(scratch.path(), &mut Vec::new()).expect_err("a dir cannot be read as the cache");

	assert_eq!(error.to_string(), format!("cannot read {}", path.display()));
}

#[test]
fn a_written_cache_reads_back() {
	let scratch = Scratch::new("rate_cache_round_trip");
	let submitted = Submitted::from([(source(1), 50), (source(2), 100)]);

	write(scratch.path(), &submitted).expect("written");

	assert_eq!(
		read(scratch.path(), &mut Vec::new()).expect("read"),
		submitted
	);
}
