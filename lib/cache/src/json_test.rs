use std::fs;

use serde::{Deserialize, Serialize, Serializer, ser::Error as _};

use crate::{
	json::{EXT, read, write},
	test_support::scratch_dir::ScratchDir,
};

#[derive(Debug, Deserialize, PartialEq)]
#[serde(from = "u32")]
struct Payload {
	encodable: bool,
	value: u32,
}

impl Payload {
	fn encodable(value: u32) -> Self {
		Self {
			value,
			encodable: true,
		}
	}

	fn unencodable() -> Self {
		Self {
			value: 0,
			encodable: false,
		}
	}
}

impl From<u32> for Payload {
	fn from(value: u32) -> Self {
		Self::encodable(value)
	}
}

impl Serialize for Payload {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		if !self.encodable {
			return Err(S::Error::custom("unencodable"));
		}

		self.value.serialize(serializer)
	}
}

#[test]
fn the_json_extension_is_json() {
	assert_eq!(EXT, "json");
}

#[test]
fn a_missing_file_reads_nothing() {
	let scratch = ScratchDir::new("json_missing");

	let read: Option<Payload> =
		read(&scratch.path().join("absent.json")).expect("a missing file is fine");

	assert_eq!(read, None);
}

#[test]
fn what_was_written_reads_back_and_the_parents_are_created() {
	let scratch = ScratchDir::new("json_round_trip");
	let file = scratch.path().join("deep").join("value.json");

	write(&file, &Payload::encodable(7)).expect("written");

	assert_eq!(
		read::<Payload>(&file).expect("read"),
		Some(Payload::encodable(7))
	);
}

#[test]
fn unparsable_content_reads_nothing() {
	let scratch = ScratchDir::new("json_unparsable");
	let file = scratch.path().join("broken.json");
	fs::write(&file, "{ not json").expect("a file");

	assert_eq!(
		read::<Payload>(&file).expect("unparsable is not an error"),
		None
	);
}

#[test]
fn a_directory_cannot_be_read_as_a_cache() {
	let scratch = ScratchDir::new("json_read_directory");

	let error = read::<Payload>(scratch.path()).expect_err("a directory is not a file");

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", scratch.path().display())
	);
}

#[test]
fn a_value_json_cannot_encode_fails_before_touching_the_file() {
	let scratch = ScratchDir::new("json_encode");
	let file = scratch.path().join("value.json");

	let error = write(&file, &Payload::unencodable()).expect_err("the payload refuses to encode");

	assert_eq!(error.to_string(), "failed to encode cache");
	assert!(!file.exists());
}

#[test]
fn a_directory_cannot_be_written_as_a_cache() {
	let scratch = ScratchDir::new("json_write_directory");

	let error =
		write(scratch.path(), &Payload::encodable(1)).expect_err("a directory is not a file");

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", scratch.path().display())
	);
}

#[test]
fn a_cache_below_a_file_cannot_be_prepared() {
	let scratch = ScratchDir::new("json_below_file");
	let blocker = scratch.path().join("blocker");
	fs::write(&blocker, "").expect("a file");

	let error = write(&blocker.join("value.json"), &Payload::encodable(1))
		.expect_err("a file has no children");

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", blocker.display())
	);
}
