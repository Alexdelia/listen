use std::{
	fs,
	path::{Path, PathBuf},
};

use listen_process::test_support::Reply;

use crate::{
	absorb::{
		run::run,
		test_support::{
			AFTER_A_HOLE, BUILT, DECLARED, FRESH, NEXT, OTHER_RECORDING, OUTSIDER, OWN, POOL_USER,
			POOLED, Refusing, absorb, artist, built, built_in, day, incremental, listen, mbid, one,
			pending, plays, pooled, published, recording_id, said, torn,
		},
		work::{self, Reach},
	},
	decide::Refuse,
	dump::Pending,
	index::{
		self, Meta,
		layout::{META, RECORDING},
	},
	test_support::{
		accept::Accept, chain::staged, locked::Locked, pulled::pulled, scripted::Scripted,
		unable::Unable,
	},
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

fn scene(tag: &str, reply_list: Vec<Reply>) -> (Scripted, Meta, PathBuf) {
	let scripted = Scripted::new(tag, reply_list);
	let meta = built_in(scripted.cache());
	let dir = index::dir(scripted.cache());

	(scripted, meta, dir)
}

fn absorbing(tag: &str) -> (Scripted, Meta, PathBuf, Pending) {
	let (scripted, meta, dir) = scene(tag, pulled());
	let waiting = pending();
	published(scripted.cache(), &waiting, &day());

	(scripted, meta, dir, waiting)
}

#[test]
fn a_pending_dump_is_pulled_folded_and_merged_into_the_index() {
	let (scripted, meta, dir, waiting) = absorbing("run_absorbed");
	let held = plays(&dir, POOLED, 0);
	let mut out = Vec::new();

	run(
		&dir,
		&meta,
		&[waiting],
		&scripted.source(),
		&mut out,
		&Accept,
	)
	.unwrap();

	let absorbed = index::meta::read(&dir).unwrap();
	assert_eq!(held, 4);
	assert_eq!(plays(&dir, POOLED, 0), 6);
	assert_eq!(absorbed.covered(), NEXT);
	assert_eq!(absorbed.through, Some(2594));
	assert_eq!(absorbed.absorbed, 1);
	assert_eq!(scripted.script().calls().len(), 3);
	assert!(
		said(&out).contains("index absorbed up to"),
		"{}",
		said(&out)
	);
}

#[test]
fn a_download_the_person_declines_leaves_the_index_and_the_network_alone() {
	let (scripted, meta, dir, waiting) = absorbing("run_declined");
	let mut out = Vec::new();

	run(
		&dir,
		&meta,
		&[waiting],
		&scripted.source(),
		&mut out,
		&Refuse,
	)
	.unwrap();

	assert_eq!(scripted.script().calls(), Vec::new());
	assert_eq!(index::meta::read(&dir).unwrap().covered(), meta.covered());
	assert!(
		said(&out).contains("1 incremental dump to absorb, 1.00 MiB, each read once then deleted"),
		"{}",
		said(&out)
	);
}

#[test]
fn a_dump_holding_no_listen_is_skipped_and_the_chain_it_reached_is_recorded() {
	let (scripted, meta, dir) = scene("run_skipped", pulled());
	let waiting = pending();
	let root = scripted.cache().join("dump");
	fs::create_dir_all(&root).unwrap();
	staged(&root, &waiting, [BUILT, NEXT], &|stage| {
		fs::write(stage.join("COPYING"), b"").unwrap();
	});
	let mut out = Vec::new();

	run(
		&dir,
		&meta,
		&[waiting],
		&scripted.source(),
		&mut out,
		&Accept,
	)
	.unwrap();

	let skipped = index::meta::read(&dir).unwrap();
	assert_eq!(skipped.through, Some(2594));
	assert_eq!(skipped.absorbed, 1);
	assert!(said(&out).contains("nothing absorbed"), "{}", said(&out));
}

#[test]
fn a_run_asked_to_keep_says_which_archive_it_keeps() {
	let (scripted, meta, dir, waiting) = absorbing("run_kept");
	let mut out = Vec::new();

	run(
		&dir,
		&meta,
		&[pending()],
		&scripted.kept(),
		&mut out,
		&Accept,
	)
	.unwrap();
	assert!(
		said(&out).contains(&format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}",
			scripted
				.cache()
				.join("dump")
				.join(&waiting.archive)
				.display()
		)),
		"{}",
		said(&out)
	);
}

fn reached_through(dir: &Path, meta: &Meta) {
	let work = work::open(dir, meta.covered()).unwrap();
	work::reached(
		&work,
		&Reach {
			absorbed: 1,
			covered: NEXT.to_owned(),
			gap: Vec::new(),
			through: Some(2594),
		},
		false,
		&mut Vec::new(),
	)
	.unwrap();
}

#[test]
fn a_dump_a_previous_run_already_absorbed_is_not_pulled_again() {
	let (scripted, meta, dir) = scene("run_resumed", Vec::new());
	reached_through(&dir, &meta);
	let mut out = Vec::new();

	run(
		&dir,
		&meta,
		&[pending()],
		&scripted.source(),
		&mut out,
		&Unable,
	)
	.unwrap();

	assert_eq!(scripted.script().calls(), Vec::new());
	assert!(
		said(&out).contains("1 of them already absorbed by a previous run, 0 left"),
		"{}",
		said(&out)
	);
	assert_eq!(index::meta::read(&dir).unwrap().covered(), NEXT);
}

#[test]
fn a_writer_refusing_what_a_previous_run_absorbed_stops_the_run() {
	let (scripted, meta, dir) = scene("run_unsaid", Vec::new());
	reached_through(&dir, &meta);

	let failure = run(
		&dir,
		&meta,
		&[pending()],
		&scripted.source(),
		&mut Refusing::to_say("already absorbed"),
		&Unable,
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say already absorbed");
}

#[test]
fn a_cache_that_cannot_hold_the_dump_root_stops_the_run() {
	let (scripted, meta, dir) = scene("run_unrooted", Vec::new());
	fs::write(scripted.cache().join("dump"), b"in the way").unwrap();

	let failure = run(
		&dir,
		&meta,
		&[pending()],
		&scripted.source(),
		&mut Vec::new(),
		&Unable,
	)
	.unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot create {}", scripted.cache().join("dump").display())
	);
}

#[test]
fn a_work_directory_that_cannot_be_cleared_stops_the_run() {
	let (scripted, meta, dir) = scene("run_unworked", Vec::new());
	fs::create_dir_all(dir.join("absorb")).unwrap();
	fs::write(dir.join("absorb").join("from"), "stale").unwrap();
	let locked = Locked::new(&dir);

	let failure = run(
		&dir,
		&meta,
		&[pending()],
		&scripted.source(),
		&mut Vec::new(),
		&Unable,
	)
	.unwrap_err();
	drop(locked);

	assert_eq!(
		failure.to_string(),
		format!("cannot remove {}", dir.join("absorb").display())
	);
}

#[test]
fn a_covered_timestamp_nobody_can_read_stops_the_run() {
	let (scripted, meta, dir) = scene("run_untimed", Vec::new());
	let broken = Meta {
		dump: "whenever".to_owned(),
		reached: None,
		..meta
	};

	let failure = run(
		&dir,
		&broken,
		&[pending()],
		&scripted.source(),
		&mut Vec::new(),
		&Unable,
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "cannot read the timestamp whenever");
}

#[test]
fn a_question_nobody_can_answer_stops_the_run() {
	let (scripted, meta, dir) = scene("run_unanswered", Vec::new());

	let failure = run(
		&dir,
		&meta,
		&[pending()],
		&scripted.source(),
		&mut Vec::new(),
		&Unable,
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "no terminal to ask on");
}

#[test]
fn a_dump_too_big_for_the_disk_stops_the_run_before_anything_is_pulled() {
	let (scripted, meta, dir) = scene("run_unroomed", Vec::new());
	let huge = Pending {
		size: u64::MAX,
		..pending()
	};

	let failure = run(
		&dir,
		&meta,
		&[huge],
		&scripted.source(),
		&mut Vec::new(),
		&Accept,
	)
	.unwrap_err();

	assert!(failure.to_string().contains("the dump needs"), "{failure}");
	assert_eq!(scripted.script().calls(), Vec::new());
}

#[test]
fn a_spill_directory_that_cannot_be_made_stops_the_run() {
	let (scripted, meta, dir) = scene("run_unspilled", Vec::new());
	let work = dir.join("absorb");
	fs::create_dir_all(&work).unwrap();
	fs::write(work.join("from"), format!("2 {}", meta.covered())).unwrap();
	fs::write(work.join("spill"), b"in the way").unwrap();

	let failure = run(
		&dir,
		&meta,
		&[pending()],
		&scripted.source(),
		&mut Vec::new(),
		&Accept,
	)
	.unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot create {}", work.join("spill").display())
	);
}

#[test]
fn a_dump_that_cannot_be_pulled_stops_the_run() {
	let (scripted, meta, dir) = scene("run_unpulled", Vec::new());
	let waiting = pending();
	published(scripted.cache(), &waiting, &day());

	let failure = run(
		&dir,
		&meta,
		&[waiting],
		&scripted.source(),
		&mut Vec::new(),
		&Accept,
	)
	.unwrap_err();

	assert!(
		failure.to_string().starts_with("failed to execute rsync"),
		"{failure}"
	);
}

#[test]
fn a_dump_that_cannot_be_folded_stops_the_run_and_leaves_the_index_as_it_was() {
	let (scripted, meta, dir) = scene("run_unfolded", pulled());
	let waiting = pending();
	let root = scripted.cache().join("dump");
	fs::create_dir_all(&root).unwrap();
	staged(&root, &waiting, [BUILT, NEXT], &|stage| {
		fs::write(stage.join("0.parquet"), b"not a parquet footer").unwrap();
	});

	let failure = run(
		&dir,
		&meta,
		&[waiting],
		&scripted.source(),
		&mut Vec::new(),
		&Accept,
	)
	.unwrap_err();

	assert!(
		format!("{failure:?}").contains("incremental/0.parquet"),
		"{failure:?}"
	);
	assert_eq!(index::meta::read(&dir).unwrap().covered(), meta.covered());
}

#[test]
fn a_chain_that_reached_nothing_to_fold_but_cannot_be_recorded_stops_the_run() {
	let (scripted, meta, dir) = scene("run_unrecorded", pulled());
	let waiting = pending();
	let root = scripted.cache().join("dump");
	fs::create_dir_all(&root).unwrap();
	staged(&root, &waiting, [BUILT, NEXT], &|stage| {
		fs::write(stage.join("COPYING"), b"").unwrap();
	});
	fs::remove_file(dir.join(META)).unwrap();
	fs::create_dir_all(dir.join(META)).unwrap();

	let failure = run(
		&dir,
		&meta,
		&[waiting],
		&scripted.source(),
		&mut Vec::new(),
		&Accept,
	)
	.unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot write {}", dir.join(META).display())
	);
}

#[test]
fn an_index_that_cannot_be_merged_stops_the_run() {
	let (scripted, meta, dir, waiting) = absorbing("run_unmerged");
	fs::write(dir.join(RECORDING), b"not a parquet footer").unwrap();

	let failure = run(
		&dir,
		&meta,
		&[waiting],
		&scripted.source(),
		&mut Vec::new(),
		&Accept,
	)
	.unwrap_err();

	assert!(format!("{failure:?}").contains(RECORDING), "{failure:?}");
	assert_eq!(index::meta::read(&dir).unwrap().covered(), meta.covered());
}
