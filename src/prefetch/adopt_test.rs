use std::{fs, io, path::PathBuf};

use listen_cache::text;
use uuid::Uuid;

use crate::prefetch::{
	Prefetch,
	adopt::{COPYING, copied, moved},
	test_support::scratch,
};

const URL: &str = "https://music.youtube.com/watch?v=settled";
const OTHER: &str = "https://music.youtube.com/watch?v=other";

fn prefetched(prefetch: &Prefetch, url: &str) -> PathBuf {
	let complete = prefetch.complete(Uuid::nil());
	listen_cache::prepare(&complete).unwrap();
	fs::write(&complete, b"mp3").unwrap();
	text::write(&prefetch.origin(Uuid::nil()), url).unwrap();

	complete
}

#[test]
fn a_prefetched_recording_is_moved_into_a_target_directory_that_does_not_exist_yet() {
	let prefetch = scratch("adopt_complete");
	let complete = prefetched(&prefetch, URL);
	let target = prefetch
		.dir
		.join("output")
		.join("recording")
		.join("adopted.mp3");

	assert!(
		prefetch
			.adopt(Uuid::nil(), &target, &[OTHER.to_owned(), URL.to_owned()])
			.unwrap()
	);
	assert_eq!(fs::read(&target).unwrap(), b"mp3");
	assert!(!complete.exists());
	assert!(!prefetch.origin(Uuid::nil()).exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_recording_prefetched_from_a_url_it_no_longer_carries_is_left_alone() {
	let prefetch = scratch("adopt_stale_url");
	let complete = prefetched(&prefetch, URL);
	let target = prefetch.dir.join("adopted.mp3");

	assert!(
		!prefetch
			.adopt(Uuid::nil(), &target, &[OTHER.to_owned()])
			.unwrap()
	);
	assert!(!target.exists());
	assert!(complete.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_recording_carrying_no_url_yet_adopts_what_the_match_prefetched() {
	let prefetch = scratch("adopt_unlinked");
	drop(prefetched(&prefetch, URL));
	let target = prefetch.dir.join("adopted.mp3");

	assert!(prefetch.adopt(Uuid::nil(), &target, &[]).unwrap());
	assert_eq!(fs::read(&target).unwrap(), b"mp3");
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_prefetched_recording_whose_url_was_never_recorded_is_left_alone() {
	let prefetch = scratch("adopt_no_origin");
	drop(prefetched(&prefetch, URL));
	fs::remove_file(prefetch.origin(Uuid::nil())).unwrap();
	let target = prefetch.dir.join("adopted.mp3");

	assert!(!prefetch.adopt(Uuid::nil(), &target, &[]).unwrap());
	assert!(!target.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_copy_lands_under_its_target_name_only_once_complete() {
	let prefetch = scratch("adopt_copy");
	let from = prefetch.dir.join("from.mp3");
	let to = prefetch.dir.join("to.mp3");
	listen_cache::prepare(&from).unwrap();
	fs::write(&from, b"mp3").unwrap();

	copied(&from, &to).unwrap();

	assert_eq!(fs::read(&to).unwrap(), b"mp3");
	assert!(!to.with_extension(COPYING).exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_copy_that_fails_leaves_nothing_under_the_target_name() {
	let prefetch = scratch("adopt_copy_failed");
	let to = prefetch.dir.join("to.mp3");
	listen_cache::prepare(&to).unwrap();

	assert!(copied(&prefetch.dir.join("missing.mp3"), &to).is_err());
	assert!(!to.exists());
	assert!(!to.with_extension(COPYING).exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_recording_still_downloading_is_never_adopted() {
	let prefetch = scratch("adopt_partial");
	let source = Uuid::nil();
	let partial = prefetch.partial(source);
	listen_cache::prepare(&partial).unwrap();
	fs::write(&partial, b"half").unwrap();
	let target = prefetch.dir.join("adopted.mp3");

	assert!(!prefetch.adopt(source, &target, &[]).unwrap());
	assert!(!target.exists());
	assert!(partial.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn nothing_is_adopted_when_nothing_was_ever_prefetched() {
	let prefetch = scratch("adopt_none");

	assert!(
		!prefetch
			.adopt(Uuid::nil(), &prefetch.dir.join("adopted.mp3"), &[])
			.unwrap()
	);
}

#[test]
fn a_target_that_cannot_be_moved_onto_is_an_error_naming_it() {
	let prefetch = scratch("adopt_blocked_target");
	let complete = prefetched(&prefetch, URL);
	let target = prefetch.dir.join("adopted.mp3");
	fs::create_dir_all(target.join("in_the_way")).unwrap();

	let error = prefetch.adopt(Uuid::nil(), &target, &[]).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot move into {}", target.display())
	);
	assert!(complete.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_move_across_devices_copies_then_removes_the_original() {
	let prefetch = scratch("adopt_cross_device");
	let from = prefetch.dir.join("from.mp3");
	let to = prefetch.dir.join("to.mp3");
	listen_cache::prepare(&from).unwrap();
	fs::write(&from, b"mp3").unwrap();

	moved(&from, &to, &|_, _| {
		Err(io::Error::from(io::ErrorKind::CrossesDevices))
	})
	.unwrap();

	assert_eq!(fs::read(&to).unwrap(), b"mp3");
	assert!(!from.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_move_across_devices_whose_copy_fails_keeps_the_original() {
	let prefetch = scratch("adopt_cross_device_failed");
	let from = prefetch.dir.join("from.mp3");
	listen_cache::prepare(&from).unwrap();
	fs::write(&from, b"mp3").unwrap();
	let to = prefetch.dir.join("missing").join("to.mp3");

	let error = moved(&from, &to, &|_, _| {
		Err(io::Error::from(io::ErrorKind::CrossesDevices))
	})
	.unwrap_err();

	assert_eq!(error.kind(), io::ErrorKind::NotFound);
	assert!(from.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn a_target_dir_that_cannot_be_made_is_an_error() {
	let prefetch = scratch("adopt_unmade_target_dir");
	let complete = prefetched(&prefetch, URL);
	let blocking = prefetch.dir.join("blocking");
	fs::write(&blocking, b"in the way").unwrap();

	let error = prefetch
		.adopt(Uuid::nil(), &blocking.join("adopted.mp3"), &[])
		.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", blocking.display())
	);
	assert!(complete.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}
