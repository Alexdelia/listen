use std::{fs, path::PathBuf, time::Duration};

use jiff::{Timestamp, tz::Offset};
use listen_clock::Clock as _;

use crate::test_support::scratch;

use super::{INDEX_BUILT_ON, Tripwire};

fn guarded(name: &str) -> PathBuf {
	let dir = scratch::of("absorb_tripwire", name);
	let file = dir.join("guarded");
	fs::write(&file, b"guarded").unwrap();

	file
}

#[test]
fn reading_the_date_removes_what_the_tripwire_guards() {
	let file = guarded("date");
	let clock = Tripwire::over(file.clone());

	let date = Offset::UTC
		.to_datetime(Timestamp::try_from(clock.system()).unwrap())
		.date();

	assert_eq!(date.to_string(), INDEX_BUILT_ON);
	assert!(!file.exists());
	fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn the_instant_and_the_sleeps_follow_the_clock_underneath() {
	let file = guarded("sleep");
	let clock = Tripwire::over(file.clone());
	let before = clock.now();

	clock.sleep(Duration::from_secs(3));

	assert_eq!(clock.now().duration_since(before), Duration::from_secs(3));
	assert!(file.exists());
	fs::remove_dir_all(file.parent().unwrap()).unwrap();
}
