use std::fs;

use crate::{
	absorb::test_support::{
		AFTER_A_HOLE, BUILT, DECLARED, FRESH, NEXT, OTHER_RECORDING, OUTSIDER, OWN, POOL_USER,
		POOLED, absorb, artist, built, day, incremental, listen, mbid, one, plays, pooled,
		recording_id, torn,
	},
	index,
};

#[test]
fn a_repeated_recording_carries_the_plays_of_both_the_dump_and_the_incremental() {
	let (dir, index, meta) = built("summed");
	let held = plays(&index, POOLED, 0);

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day())).unwrap());

	assert_eq!(held, 4);
	assert_eq!(plays(&index, POOLED, 0), 6);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_listener_the_index_already_counts_never_counts_twice_for_playing_a_recording_again() {
	let (dir, index, meta) = built("counted");
	let held = pooled(&index, 0, "listener");
	let day = vec![
		listen(POOLED, 0, 2),
		listen(POOLED + 2, FRESH, 1),
		listen(OUTSIDER, 0, 3),
	];

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day)).unwrap());

	assert_eq!(held, i64::from(POOL_USER));
	assert_eq!(
		pooled(&index, 0, "listener"),
		i64::from(POOL_USER),
		"a replay is not a listener, and a listener outside the pool is not one either"
	);
	assert_eq!(
		pooled(&index, 0, "plays"),
		i64::from(POOL_USER) * 4 + 2,
		"the plays of the pool are what grows instead"
	);
	assert_eq!(
		pooled(&index, FRESH, "listener"),
		1,
		"a listener that played it once is a listener"
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_recording_the_index_never_held_takes_an_identifier_after_every_held_one() {
	let (dir, index, meta) = built("fresh");
	let top: i64 = one(&index, "select max(recording_id)::bigint from recording");
	let held = recording_id(&index, 0);

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day())).unwrap());

	assert_eq!(recording_id(&index, FRESH), top + 1);
	assert_eq!(
		recording_id(&index, 0),
		held,
		"a held identifier never moves"
	);
	assert_eq!(
		one::<i64>(&index, "select count(*)::bigint from recording"),
		i64::try_from(DECLARED + OTHER_RECORDING + 1).unwrap_or_default()
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_fresh_recording_carries_the_artists_it_was_credited_to() {
	let (dir, index, meta) = built("credit");

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day())).unwrap());

	let credited: i64 = one(
		&index,
		&format!(
			"select count(*)::bigint from read_parquet('{index}/recording_artist.parquet') ra \
			join recording r using (recording_id) where r.mbid = '{mbid}' \
			and ra.artist_mbid = '{artist}'",
			index = index.display(),
			mbid = mbid(FRESH),
			artist = artist(FRESH)
		),
	);

	assert_eq!(credited, 1);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn own_listens_never_reach_the_absorbed_index() {
	let (dir, index, meta) = built("own");

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day())).unwrap());

	assert_eq!(
		one::<i64>(
			&index,
			&format!("select count(*)::bigint from user_listen where user_id = {OWN}")
		),
		0
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_pool_the_index_was_built_with_takes_in_nobody_new() {
	let (dir, index, meta) = built("pool");
	let held: i64 = one(&index, "select count(*)::bigint from user_stat");

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day())).unwrap());

	assert_eq!(
		one::<i64>(&index, "select count(*)::bigint from user_stat"),
		held
	);
	assert_eq!(
		one::<i64>(
			&index,
			&format!("select count(*)::bigint from user_listen where user_id = {OUTSIDER}")
		),
		0
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_listener_whose_repeats_grew_carries_a_stat_read_off_them() {
	let (dir, index, meta) = built("stat");

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day())).unwrap());

	let library: i64 = one(
		&index,
		&format!("select recording::bigint from user_stat where user_id = {POOLED}"),
	);
	let listen: i64 = one(
		&index,
		&format!("select count(*)::bigint from user_listen where user_id = {POOLED}"),
	);

	assert_eq!(library, listen, "a stat counts the listens it was read off");
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_index_reaches_what_the_dump_it_absorbed_ends_on() {
	let (dir, index, meta) = built("reached");

	drop(absorb(&index, &meta, &incremental(&dir, BUILT, &day())).unwrap());
	let absorbed = index::meta::read(&index).unwrap();

	assert_eq!(absorbed.covered(), NEXT);
	assert_eq!(absorbed.absorbed, 1);
	assert_eq!(
		absorbed.dump, BUILT,
		"the baseline it was built from never moves"
	);
	assert!(absorbed.gap.is_empty());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_window_no_dump_covers_is_recorded_as_a_gap() {
	let (dir, index, meta) = built("gap");

	drop(absorb(&index, &meta, &incremental(&dir, AFTER_A_HOLE, &day())).unwrap());
	let absorbed = index::meta::read(&index).unwrap();

	assert_eq!(absorbed.gap.len(), 1);
	assert_eq!(
		absorbed.gap.first().map(|gap| gap.from.as_str()),
		Some(BUILT)
	);
	assert_eq!(
		absorbed.gap.first().map(|gap| gap.to.as_str()),
		Some(AFTER_A_HOLE)
	);
	assert_eq!(absorbed.covered(), NEXT);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_absorb_that_dies_partway_leaves_the_index_it_would_have_replaced() {
	let (dir, index, meta) = built("survive");
	let held = plays(&index, POOLED, 0);
	let recording: i64 = one(&index, "select count(*)::bigint from recording");

	assert!(absorb(&index, &meta, &torn(&dir)).is_err());

	assert_eq!(plays(&index, POOLED, 0), held);
	assert_eq!(
		one::<i64>(&index, "select count(*)::bigint from recording"),
		recording
	);
	let now = index::meta::read(&index).unwrap();
	assert_eq!(now.covered(), meta.covered());
	assert_eq!(now.absorbed, 0);
	fs::remove_dir_all(&dir).unwrap();
}
