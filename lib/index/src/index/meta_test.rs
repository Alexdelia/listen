use std::fs;

use crate::{
	index::{
		Gap,
		layout::META,
		meta::{forget, own, read, write},
		test_support::{BUILT_FROM, OWN, meta},
	},
	test_support::{locked::Locked, scratch},
};

#[test]
fn a_written_meta_is_read_back_whole() {
	let dir = scratch::of("meta", "round_trip");
	let mut written = meta();
	written.reached = Some("2026-08-22 00:00:02.641933+00:00".to_owned());
	written.through = Some(2636);
	written.absorbed = 2;
	written.gap = vec![Gap {
		from: BUILT_FROM.to_owned(),
		to: "2026-08-23 00:00:03.000000+00:00".to_owned(),
	}];

	write(&dir, &written).unwrap();
	let stored = read(&dir).unwrap();

	assert_eq!(stored.built, written.built);
	assert_eq!(stored.dump, BUILT_FROM);
	assert_eq!(stored.own, Some(OWN));
	assert_eq!(stored.reached, written.reached);
	assert_eq!(stored.through, Some(2636));
	assert_eq!(stored.absorbed, 2);
	assert_eq!(stored.gap.len(), 1);
	assert_eq!(stored.gap[0].to, "2026-08-23 00:00:03.000000+00:00");
	assert_eq!(
		(stored.user, stored.recording, stored.user_listen),
		(3, 4, 5)
	);
}

#[test]
fn a_meta_written_before_the_optional_fields_still_reads() {
	let dir = scratch::of("meta", "legacy");
	fs::write(
		dir.join(META),
		r#"{"built":"2026-07-01","dump":"2026-06-30 00:00:00+00:00","user":1,"recording":2,"user_listen":3}"#,
	)
	.unwrap();

	let stored = read(&dir).unwrap();

	assert_eq!(stored.own, None);
	assert_eq!(stored.reached, None);
	assert_eq!(stored.through, None);
	assert!(stored.gap.is_empty());
	assert_eq!(stored.absorbed, 0);
}

#[test]
fn what_the_index_covers_is_where_it_was_reached_else_the_dump_it_was_built_from() {
	let mut covered = meta();

	assert_eq!(covered.covered(), BUILT_FROM);

	covered.reached = Some("2026-08-22 00:00:02.641933+00:00".to_owned());

	assert_eq!(covered.covered(), "2026-08-22 00:00:02.641933+00:00");
}

#[test]
fn the_own_listener_is_the_one_the_meta_names() {
	let dir = scratch::of("meta", "own");
	write(&dir, &meta()).unwrap();

	assert_eq!(own(&dir), Some(OWN));
}

#[test]
fn a_meta_naming_no_own_listener_has_none() {
	let dir = scratch::of("meta", "no_own");
	let mut nameless = meta();
	nameless.own = None;
	write(&dir, &nameless).unwrap();

	assert_eq!(own(&dir), None);
}

#[test]
fn a_meta_that_cannot_be_read_names_no_own_listener() {
	let dir = scratch::of("meta", "own_unreadable");
	fs::write(dir.join(META), "{").unwrap();

	assert_eq!(own(&dir), None);
	assert_eq!(own(&scratch::of("meta", "own_absent")), None);
}

#[test]
fn a_meta_that_is_not_there_cannot_be_read() {
	let dir = scratch::of("meta", "absent");

	let error = read(&dir).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", dir.join(META).display())
	);
}

#[test]
fn a_meta_that_is_not_json_points_at_deleting_it_to_rebuild() {
	let dir = scratch::of("meta", "corrupt");
	fs::write(dir.join(META), "{").unwrap();

	let error = read(&dir).unwrap_err();

	assert!(
		error
			.to_string()
			.starts_with(&format!("cannot read {}\n", dir.join(META).display())),
		"{error}"
	);
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some("delete it to rebuild the index".to_owned())
	);
}

#[test]
fn a_meta_that_cannot_be_written_names_the_file() {
	let dir = scratch::of("meta", "unwritable");
	let _lock = Locked::new(&dir);

	let error = write(&dir, &meta()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", dir.join(META).display())
	);
}

#[test]
fn a_forgotten_meta_is_gone() {
	let dir = scratch::of("meta", "forgotten");
	write(&dir, &meta()).unwrap();

	forget(&dir).unwrap();

	assert!(!dir.join(META).exists());
}

#[test]
fn a_meta_that_cannot_be_removed_names_the_file() {
	let dir = scratch::of("meta", "unremovable");
	fs::create_dir_all(dir.join(META)).unwrap();

	let error = forget(&dir).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot remove {}", dir.join(META).display())
	);
}
