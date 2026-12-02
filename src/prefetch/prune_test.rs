use std::{
	fs::{self, File},
	path::Path,
	time::{Duration, SystemTime},
};

use uuid::Uuid;

use crate::prefetch::{prune::remove_if_present, test_support::scratch};

fn aged(path: &Path, age: Duration) {
	listen_cache::prepare(path).unwrap();
	fs::write(path, b"mp3").unwrap();
	File::options()
		.write(true)
		.open(path)
		.unwrap()
		.set_modified(SystemTime::now() - age)
		.unwrap();
}

#[test]
fn only_entries_older_than_thirty_days_are_pruned_partial_ones_included() {
	let prefetch = scratch("prune");
	let day = Duration::from_hours(24);
	let stale = prefetch.complete(Uuid::nil());
	let stale_partial = prefetch.partial(Uuid::nil());
	let fresh = prefetch.complete(Uuid::max());
	aged(&stale, 31 * day);
	aged(&stale_partial, 31 * day);
	aged(&fresh, 29 * day);

	prefetch.prune().unwrap();

	assert!(!stale.exists());
	assert!(!stale_partial.exists());
	assert!(fresh.exists());
	let _ = fs::remove_dir_all(&prefetch.dir);
}

#[test]
fn an_entry_gone_before_it_could_be_read_does_not_stop_the_rest_from_being_pruned() {
	let prefetch = scratch("prune_vanished");
	let stale = prefetch.complete(Uuid::nil());
	aged(&stale, Duration::from_hours(31 * 24));
	std::os::unix::fs::symlink(
		prefetch.dir.join("adopted_meanwhile"),
		prefetch.complete(Uuid::max()),
	)
	.unwrap();

	prefetch.prune().unwrap();

	assert!(!stale.exists());
	let _ = fs::remove_dir_all(&prefetch.dir);
}

#[test]
fn removing_what_is_already_gone_is_no_error() {
	let prefetch = scratch("prune_remove_gone");

	assert!(remove_if_present(&prefetch.complete(Uuid::nil())).is_ok());
}

#[test]
fn pruning_a_prefetch_directory_that_does_not_exist_does_nothing() {
	assert!(scratch("prune_none").prune().is_ok());
}
