use std::fs;

use crate::{
	declaration::Source,
	outlier::{
		cache::dump::{read, write},
		dump::Held,
		fetch::{Listen, ListenCount},
		test_support::Scratch,
	},
};

fn held() -> Held {
	Held {
		dump: "2026-07-12".to_owned(),
		reached: String::new(),
		through: None,
		gap: Vec::new(),
		covered: 5,
		count: ListenCount::from([(
			Source::from_u128(1),
			Listen {
				artist: "UNDEAD CORPORATION".to_owned(),
				count: 3,
				track: "Fairy Dance".to_owned(),
			},
		)]),
		fold: None,
	}
}

#[test]
fn a_dump_never_written_reads_as_nothing() {
	let scratch = Scratch::new("cache_dump_absent");

	assert!(read(scratch.path(), "rob").unwrap().is_none());
}

#[test]
fn a_dump_written_reads_back_from_the_own_directory_of_the_cache() {
	let scratch = Scratch::new("cache_dump_round");

	write(scratch.path(), "rob", &held()).unwrap();

	assert!(scratch.path().join("own").join("rob.json").is_file());
	let back = read(scratch.path(), "rob").unwrap().unwrap();
	assert_eq!(back.dump, "2026-07-12");
	assert_eq!(back.covered, 5);
	assert_eq!(back.count.len(), 1);
}

#[test]
fn a_dump_that_cannot_be_read_names_its_path() {
	let scratch = Scratch::new("cache_dump_unreadable");
	let path = scratch.path().join("own").join("rob.json");
	fs::create_dir_all(&path).unwrap();

	let error = read(scratch.path(), "rob").err().unwrap();

	assert_eq!(error.to_string(), format!("cannot read {}", path.display()));
}

#[test]
fn a_dump_that_cannot_be_written_names_its_path() {
	let scratch = Scratch::new("cache_dump_unwritable");
	let path = scratch.path().join("own").join("rob.json");
	fs::create_dir_all(&path).unwrap();

	let error = write(scratch.path(), "rob", &held()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", path.display())
	);
}
