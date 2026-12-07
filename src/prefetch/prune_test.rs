use std::{
	fs::{self, File, Permissions},
	os::unix::fs::{PermissionsExt as _, symlink},
	path::Path,
	time::{Duration, SystemTime},
};

use listen_clock::test_support::Manual;
use uuid::Uuid;

use crate::prefetch::test_support::scratch;

const DAY: Duration = Duration::from_hours(24);

fn now() -> SystemTime {
	SystemTime::UNIX_EPOCH
		.checked_add(DAY.saturating_mul(20_000))
		.unwrap()
}

fn aged(path: &Path, age: Duration) {
	listen_cache::prepare(path).unwrap();
	fs::write(path, b"mp3").unwrap();
	File::options()
		.write(true)
		.open(path)
		.unwrap()
		.set_modified(now().checked_sub(age).unwrap())
		.unwrap();
}

#[test]
fn only_entries_older_than_thirty_days_are_pruned_partial_ones_included() {
	let prefetch = scratch("prune");
	let stale = prefetch.complete(Uuid::nil());
	let stale_partial = prefetch.partial(Uuid::nil());
	let fresh = prefetch.complete(Uuid::max());
	aged(&stale, 31 * DAY);
	aged(&stale_partial, 31 * DAY);
	aged(&fresh, 29 * DAY);

	prefetch.prune(&Manual::at(now())).unwrap();

	assert!(!stale.exists());
	assert!(!stale_partial.exists());
	assert!(fresh.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_clock_too_early_to_reach_back_thirty_days_prunes_nothing() {
	let prefetch = scratch("prune_early_clock");
	let entry = prefetch.complete(Uuid::nil());
	aged(&entry, 31 * DAY);
	let earliest = SystemTime::UNIX_EPOCH
		.checked_sub(Duration::from_secs(i64::MAX.unsigned_abs()))
		.unwrap();

	prefetch.prune(&Manual::at(earliest)).unwrap();

	assert!(entry.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn an_entry_gone_before_it_could_be_read_does_not_stop_the_rest_from_being_pruned() {
	let prefetch = scratch("prune_vanished");
	let stale = prefetch.complete(Uuid::nil());
	aged(&stale, 31 * DAY);
	symlink(
		prefetch.dir.join("adopted_meanwhile"),
		prefetch.complete(Uuid::max()),
	)
	.unwrap();

	prefetch.prune(&Manual::at(now())).unwrap();

	assert!(!stale.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn an_entry_that_cannot_be_inspected_is_an_error_naming_it() {
	let prefetch = scratch("prune_looped");
	let looped = prefetch.complete(Uuid::nil());
	fs::create_dir_all(&prefetch.dir).unwrap();
	symlink(&looped, &looped).unwrap();

	let error = prefetch.prune(&Manual::at(now())).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot inspect {}", looped.display())
	);
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_dir_in_the_prefetch_is_never_pruned() {
	let prefetch = scratch("prune_nested_dir");
	let nested = prefetch.dir.join("nested");
	fs::create_dir_all(&nested).unwrap();

	prefetch.prune(&Manual::at(now())).unwrap();

	assert!(nested.is_dir());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn pruning_a_prefetch_directory_that_does_not_exist_does_nothing() {
	scratch("prune_none").prune(&Manual::at(now())).unwrap();
}

#[test]
fn a_prefetch_dir_that_cannot_be_listed_is_an_error_naming_it() {
	let prefetch = scratch("prune_unlistable");
	fs::create_dir_all(&prefetch.dir).unwrap();
	fs::set_permissions(&prefetch.dir, Permissions::from_mode(0o000)).unwrap();

	let error = prefetch.prune(&Manual::at(now())).unwrap_err();

	fs::set_permissions(&prefetch.dir, Permissions::from_mode(0o755)).unwrap();
	assert_eq!(
		error.to_string(),
		format!("cannot list {}", prefetch.dir.display())
	);
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_stale_entry_that_cannot_be_removed_is_an_error_naming_it() {
	let prefetch = scratch("prune_stuck");
	let stale = prefetch.complete(Uuid::nil());
	aged(&stale, 31 * DAY);
	fs::set_permissions(&prefetch.dir, Permissions::from_mode(0o555)).unwrap();

	let error = prefetch.prune(&Manual::at(now())).unwrap_err();

	fs::set_permissions(&prefetch.dir, Permissions::from_mode(0o755)).unwrap();
	assert_eq!(
		error.to_string(),
		format!("cannot remove {}", stale.display())
	);
	assert!(stale.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}
