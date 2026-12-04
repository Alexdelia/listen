use std::fs;

use crate::{
	declaration::Source,
	outlier::{
		cache::listen::{read, write},
		fetch::{Listen, ListenCount},
		test_support::Scratch,
	},
};

fn count() -> ListenCount {
	ListenCount::from([(
		Source::from_u128(1),
		Listen {
			artist: "UNDEAD CORPORATION".to_owned(),
			count: 3,
			track: "Fairy Dance".to_owned(),
		},
	)])
}

#[test]
fn a_listen_stat_never_written_reads_as_nothing() {
	let scratch = Scratch::new("cache_listen_absent");

	assert!(read(scratch.path(), "rob").unwrap().is_none());
}

#[test]
fn a_listen_stat_written_reads_back_from_the_listen_directory_of_the_cache() {
	let scratch = Scratch::new("cache_listen_round");

	write(scratch.path(), "rob", &count()).unwrap();

	assert!(scratch.path().join("listen").join("rob.json").is_file());
	let back = read(scratch.path(), "rob").unwrap().unwrap();
	let listen = &back[&Source::from_u128(1)];
	assert_eq!(listen.count, 3);
	assert_eq!(listen.track, "Fairy Dance");
	assert_eq!(listen.artist, "UNDEAD CORPORATION");
}

#[test]
fn a_listen_stat_that_cannot_be_read_names_its_path() {
	let scratch = Scratch::new("cache_listen_unreadable");
	let path = scratch.path().join("listen").join("rob.json");
	fs::create_dir_all(&path).unwrap();

	let error = read(scratch.path(), "rob").err().unwrap();

	assert_eq!(error.to_string(), format!("cannot read {}", path.display()));
}

#[test]
fn a_listen_stat_that_cannot_be_written_names_its_path() {
	let scratch = Scratch::new("cache_listen_unwritable");
	let path = scratch.path().join("listen").join("rob.json");
	fs::create_dir_all(&path).unwrap();

	let error = write(scratch.path(), "rob", &count()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", path.display())
	);
}
