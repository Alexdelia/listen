use std::{fs, path::Path};

use serde::{Serialize, ser::Error as _};

use crate::recommend::{log::Log, test_support::Scratch};

struct Shown {
	mbid: u8,
}

impl Serialize for Shown {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer,
	{
		if self.mbid == 0 {
			return Err(S::Error::custom("unwritable"));
		}

		serializer.collect_map([("mbid", self.mbid)])
	}
}

fn read(path: &Path) -> Vec<String> {
	fs::read_to_string(path)
		.unwrap_or_default()
		.lines()
		.map(str::to_owned)
		.collect()
}

#[test]
fn an_entry_appended_to_a_file_lands_as_one_json_line() {
	let scratch = Scratch::new("log_append");
	let path = scratch.path().join("log.jsonl");
	let log = Log::file(path.clone());

	log.append(&Shown { mbid: 1 }).unwrap();
	log.append(&Shown { mbid: 2 }).unwrap();

	assert_eq!(read(&path), vec![r#"{"mbid":1}"#, r#"{"mbid":2}"#]);
}

#[test]
fn the_file_is_only_ever_appended_to() {
	let scratch = Scratch::new("log_keep");
	let path = scratch.path().join("log.jsonl");
	fs::write(&path, "already here\n").unwrap();

	Log::file(path.clone()).append(&Shown { mbid: 1 }).unwrap();

	assert_eq!(
		read(&path).first().map(String::as_str),
		Some("already here")
	);
	assert_eq!(read(&path).len(), 2);
}

#[test]
fn logging_off_accepts_every_entry() {
	Log::off().append(&Shown { mbid: 1 }).unwrap();
}

#[test]
fn a_file_the_log_cannot_open_fails_the_entry() {
	let scratch = Scratch::new("log_unopenable");
	let path = scratch.path().join("log.jsonl");
	fs::create_dir_all(&path).unwrap();

	let error = Log::file(path.clone())
		.append(&Shown { mbid: 1 })
		.unwrap_err();

	assert_eq!(error.to_string(), format!("cannot open {}", path.display()));
}

#[test]
fn an_entry_that_cannot_be_serialized_fails_before_the_file_is_touched() {
	let scratch = Scratch::new("log_unserializable");
	let path = scratch.path().join("log.jsonl");

	let error = Log::file(path.clone())
		.append(&Shown { mbid: 0 })
		.unwrap_err();

	assert_eq!(error.to_string(), "unwritable");
	assert!(!path.exists());
}
