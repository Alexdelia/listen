use std::fmt;

use ron::{Serializer, error::SpannedError};
use serde::Serialize as _;

use crate::declaration::{Entry, Q_MAX};

const MBID: &str = "6678f68f-0e56-4105-a83c-50dc0361b73f";

struct Budget {
	left: usize,
}

impl fmt::Write for Budget {
	fn write_str(&mut self, s: &str) -> fmt::Result {
		self.left = self.left.checked_sub(s.len()).ok_or(fmt::Error)?;
		Ok(())
	}
}

fn read(quality: u8) -> Result<Entry, SpannedError> {
	ron::from_str(&format!("(s: \"{MBID}\", q: {quality}, playlist: [])"))
}

#[test]
fn a_quality_past_the_top_is_refused_naming_the_range() {
	let refused = read(Q_MAX + 1).unwrap_err();

	assert_eq!(refused.code.to_string(), "q5 out of range 0..=4");
}

#[test]
fn a_quality_that_is_no_small_number_is_refused() {
	drop(ron::from_str::<Entry>(&format!("(s: \"{MBID}\", q: 300, playlist: [])")).unwrap_err());
	drop(
		ron::from_str::<Entry>(&format!("(s: \"{MBID}\", q: \"two\", playlist: [])")).unwrap_err(),
	);
}

#[test]
fn the_top_quality_is_read() {
	assert_eq!(read(Q_MAX).unwrap().quality, Q_MAX);
}

#[test]
fn an_entry_writes_its_keys_in_the_declared_order() {
	let entry = read(2).unwrap();

	assert_eq!(
		ron::to_string(&entry).unwrap(),
		format!("(s:\"{MBID}\",q:2,playlist:[])")
	);
}

fn written_within(left: usize, entry: &Entry) -> ron::Result<()> {
	entry.serialize(&mut Serializer::new(Budget { left }, None)?)
}

#[test]
fn a_writer_failing_anywhere_in_an_entry_fails_the_whole_write() {
	let entry = read(2).unwrap();
	let length = ron::to_string(&entry).unwrap().len();

	for left in 0..length {
		assert!(written_within(left, &entry).is_err(), "{left}");
	}
	written_within(length, &entry).unwrap();
}
