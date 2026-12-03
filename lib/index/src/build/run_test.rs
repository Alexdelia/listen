use std::{
	fs,
	path::{Path, PathBuf},
	time::SystemTime,
};

use crate::{
	build::{
		library::BUCKETED,
		run,
		test_support::{
			DECLARED, DUMP, OTHER_RECORDING, OWN, POOL_USER, declaration, nobody_declared, seed,
			whole,
		},
		work::{self, EXCLUDED},
	},
	dump::Listen,
	index::{
		self,
		layout::{META, RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_LISTEN, USER_STAT},
	},
	test_support::{
		clock::{INDEX_BUILT_ON, fixed},
		locked::Locked,
		refusing::Refusing,
		said::said,
		scratch,
	},
	work::ARTIST,
};

fn count(dir: &Path, of: &str) -> i64 {
	let db = duckdb::Connection::open_in_memory().unwrap();

	db.query_row(
		&format!(
			"select count(*)::bigint from read_parquet('{of}')",
			of = dir.join(of).display()
		),
		[],
		|row| row.get(0),
	)
	.unwrap()
}

fn built(name: &str) -> (PathBuf, index::Meta) {
	let dir = scratch::of("build", name);
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();

	run(
		&index,
		&whole(&dir),
		&declaration(),
		None,
		&fixed(),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	(dir, index::meta::read(&index).unwrap())
}

fn failed(name: &str, prepare: impl FnOnce(&Path, &Listen)) -> String {
	let dir = scratch::of("build", name);
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let listen = whole(&dir);
	prepare(&index, &listen);

	let failure = run(
		&index,
		&listen,
		&declaration(),
		None,
		&fixed(),
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	format!("{failure:?}")
}

#[test]
fn a_dump_becomes_an_index_that_holds_every_recording_anyone_played() {
	let (dir, meta) = built("whole");
	let index = dir.join("index");

	assert_eq!(
		count(&index, RECORDING),
		i64::try_from(DECLARED + OTHER_RECORDING).unwrap()
	);
	assert!(count(&index, RECORDING_ARTIST) > 0);
	assert_eq!(meta.own, Some(OWN));
}

#[test]
fn the_pool_holds_every_listener_but_the_one_whose_library_is_declared() {
	let (dir, meta) = built("pool");
	let index = dir.join("index");

	assert_eq!(meta.user, u64::from(POOL_USER));
	assert_eq!(count(&index, USER_STAT), i64::from(POOL_USER));
}

#[test]
fn own_listens_never_reach_the_index() {
	let (dir, _) = built("own");
	let db = duckdb::Connection::open_in_memory().unwrap();

	let own: i64 = db
		.query_row(
			&format!(
				"select count(*)::bigint from read_parquet('{listen}/*.parquet') where user_id = {OWN}",
				listen = dir.join("index").join(USER_LISTEN).display()
			),
			[],
			|row| row.get(0),
		)
		.unwrap();

	assert_eq!(own, 0);
}

#[test]
fn a_build_that_dies_partway_leaves_the_index_it_would_have_replaced() {
	let (dir, meta) = built("survive");
	let index = dir.join("index");
	let listen = count(&index, &format!("{USER_LISTEN}/*.parquet"));

	let torn = dir.join("torn");
	fs::create_dir_all(&torn).unwrap();
	fs::write(torn.join("0.parquet"), b"not a parquet footer").unwrap();
	let dead = Listen {
		dir: torn,
		name: "20260809-000003".to_owned(),
	};

	drop(
		run(
			&index,
			&dead,
			&declaration(),
			None,
			&fixed(),
			false,
			&mut Vec::new(),
		)
		.unwrap_err(),
	);

	assert_eq!(count(&index, &format!("{USER_LISTEN}/*.parquet")), listen);
	assert_eq!(count(&index, USER_STAT), i64::from(POOL_USER));
	assert!(count(&index, RECORDING) > 0);
	assert_eq!(index::meta::read(&index).unwrap().dump, meta.dump);
}

#[test]
fn a_second_build_of_the_same_dump_under_another_declaration_holds_the_same_listens() {
	let (dir, meta) = built("stable");
	let index = dir.join("index");
	let listen = count(&index, &format!("{USER_LISTEN}/*.parquet"));

	run(
		&index,
		&whole(&dir),
		&[seed(0, 4)],
		None,
		&fixed(),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	assert_eq!(count(&index, &format!("{USER_LISTEN}/*.parquet")), listen);
	assert_eq!(
		count(&index, RECORDING),
		i64::try_from(DECLARED + OTHER_RECORDING).unwrap()
	);
	assert_eq!(meta.own, Some(OWN));
}

#[test]
fn the_index_is_dated_by_the_clock_it_was_built_on() {
	let (_, meta) = built("dated");

	assert_eq!(meta.built, INDEX_BUILT_ON);
	assert_eq!(meta.dump, DUMP);
}

#[test]
fn a_build_says_what_it_reads_who_is_own_and_when_it_is_done() {
	let dir = scratch::of("build", "said");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let mut out = Vec::new();

	run(
		&index,
		&whole(&dir),
		&declaration(),
		None,
		&fixed(),
		false,
		&mut out,
	)
	.unwrap();

	let said = said(&out);
	assert!(
		said.starts_with(
			"\nbuilding index from 10 declared recording, may be long, once per dump\n\n"
		),
		"{said}"
	);
	assert!(said.contains(" thread, "), "{said}");
	assert!(
		said.contains("own listenbrainz user 1: 100% of declared library, runner up 6\n"),
		"{said}"
	);
	assert!(said.ends_with("index built\n"), "{said}");
	assert!(!said.contains("keeping"), "{said}");
}

#[test]
fn a_listener_the_caller_names_is_the_own_one_whatever_the_dump_says() {
	let dir = scratch::of("build", "named");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let mut out = Vec::new();

	run(
		&index,
		&whole(&dir),
		&declaration(),
		Some(OWN + 1),
		&fixed(),
		false,
		&mut out,
	)
	.unwrap();

	let meta = index::meta::read(&index).unwrap();
	assert_eq!(meta.own, Some(OWN + 1));
	assert_eq!(meta.user, u64::from(POOL_USER));
	assert!(
		said(&out).contains("own listenbrainz user 2: what the listens dump names\n"),
		"{}",
		said(&out)
	);
}

#[test]
fn keeping_leaves_the_work_directory_and_says_so() {
	let dir = scratch::of("build", "kept");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let mut out = Vec::new();

	run(
		&index,
		&whole(&dir),
		&declaration(),
		None,
		&fixed(),
		true,
		&mut out,
	)
	.unwrap();

	let work = index.join(work::DIR);
	assert!(work.is_dir());
	assert!(
		said(&out).contains(&format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			work.display()
		)),
		"{}",
		said(&out)
	);
}

#[test]
fn not_keeping_leaves_no_work_directory_behind() {
	let (dir, _) = built("released");

	assert!(!dir.join("index").join(work::DIR).exists());
}

fn modified(path: &Path) -> SystemTime {
	fs::metadata(path).unwrap().modified().unwrap()
}

#[test]
fn a_build_resumes_the_slices_a_kept_work_directory_already_scanned() {
	let dir = scratch::of("build", "resumed");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let listen = whole(&dir);
	run(
		&index,
		&listen,
		&declaration(),
		None,
		&fixed(),
		true,
		&mut Vec::new(),
	)
	.unwrap();
	let slice = index.join(work::DIR).join("library").join("0.parquet");
	let scanned = modified(&slice);

	run(
		&index,
		&listen,
		&declaration(),
		None,
		&fixed(),
		true,
		&mut Vec::new(),
	)
	.unwrap();

	assert_eq!(modified(&slice), scanned);
	assert_eq!(
		count(&index, RECORDING),
		i64::try_from(DECLARED + OTHER_RECORDING).unwrap()
	);
}

#[test]
fn an_index_directory_that_cannot_hold_a_work_directory_stops_the_build_before_a_word() {
	let dir = scratch::of("build", "unwritable");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let listen = whole(&dir);
	let locked = Locked::new(&index);
	let mut out = Vec::new();

	let failure = run(
		&index,
		&listen,
		&declaration(),
		None,
		&fixed(),
		false,
		&mut out,
	)
	.unwrap_err();

	drop(locked);
	assert!(
		format!("{failure:?}").contains("cannot create"),
		"{failure:?}"
	);
	assert_eq!(out, Vec::<u8>::new());
}

#[test]
fn a_writer_refusing_the_announcement_stops_the_build() {
	let dir = scratch::of("build", "unannounced");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();

	let failure = run(
		&index,
		&whole(&dir),
		&declaration(),
		None,
		&fixed(),
		false,
		&mut Refusing::to_say("building index"),
	)
	.unwrap_err();

	assert!(
		format!("{failure:?}").contains("refused to say building index"),
		"{failure:?}"
	);
	assert!(!index.join(RECORDING).exists());
}

#[test]
fn a_dump_holding_no_shard_stops_the_build() {
	let failure = failed("shardless", |_, listen| {
		fs::remove_file(listen.dir.join("0.parquet")).unwrap();
	});

	assert!(failure.contains("no parquet shard under"), "{failure}");
}

#[test]
fn a_library_that_cannot_be_written_stops_the_build() {
	let failure = failed("library", |index, _| {
		let work = work::open(index, DUMP).unwrap();
		fs::write(work.join("library"), b"in the way").unwrap();
	});

	assert!(failure.contains("cannot create"), "{failure}");
}

#[test]
fn a_library_that_cannot_be_compacted_stops_the_build() {
	let failure = failed("compact", |index, _| {
		let work = work::open(index, DUMP).unwrap();
		fs::write(work.join(BUCKETED), b"in the way").unwrap();
	});

	assert!(failure.contains("cannot create"), "{failure}");
}

#[test]
fn a_declaration_no_listener_played_stops_the_build_with_what_to_check() {
	let dir = scratch::of("build", "nobody");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();

	let failure = run(
		&index,
		&nobody_declared(&dir),
		&declaration(),
		None,
		&fixed(),
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	assert!(
		failure
			.to_string()
			.contains("no listener in the dump has played any declared recording"),
		"{failure}"
	);
}

#[test]
fn a_stamp_that_cannot_be_written_for_the_own_listener_stops_the_build() {
	let failure = failed("stamp", |index, _| {
		let work = work::open(index, DUMP).unwrap();
		fs::create_dir_all(work.join(EXCLUDED)).unwrap();
	});

	assert!(failure.contains("cannot write"), "{failure}");
}

#[test]
fn an_artist_part_that_cannot_be_written_stops_the_build() {
	let failure = failed("artist", |index, _| {
		let work = work::open(index, DUMP).unwrap();
		fs::write(work.join(ARTIST), b"in the way").unwrap();
	});

	assert!(failure.contains("cannot create"), "{failure}");
}

#[test]
fn a_listener_count_that_cannot_be_written_stops_the_build() {
	let failure = failed("listener", |index, _| {
		let work = work::open(index, DUMP).unwrap();
		let writing = work.join(RECORDING_LISTENER).with_extension("writing");
		fs::create_dir_all(writing.join("in-the-way")).unwrap();
	});

	assert!(failure.contains("Is a directory"), "{failure}");
}

#[test]
fn a_previous_meta_that_cannot_be_forgotten_stops_the_build_before_it_replaces_anything() {
	let failure = failed("forgotten", |index, _| {
		fs::create_dir_all(index.join(META)).unwrap();
	});

	assert!(failure.contains("cannot remove"), "{failure}");
}

#[test]
fn a_writer_refusing_the_closing_line_fails_the_build_once_the_index_is_published() {
	let dir = scratch::of("build", "unclosed");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();

	let failure = run(
		&index,
		&whole(&dir),
		&declaration(),
		None,
		&fixed(),
		false,
		&mut Refusing::to_say("index built"),
	)
	.unwrap_err();

	assert!(
		format!("{failure:?}").contains("refused to say index built"),
		"{failure:?}"
	);
	assert!(index.join(META).exists());
}

#[test]
fn a_work_directory_that_can_neither_be_released_nor_announced_fails_the_build() {
	let dir = scratch::of("build", "unreleased");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let work = index.join(work::DIR);

	let failure = run(
		&index,
		&whole(&dir),
		&declaration(),
		None,
		&fixed(),
		true,
		&mut Refusing::to_say(work.display().to_string()),
	)
	.unwrap_err();

	assert!(
		format!("{failure:?}").contains("refused to say"),
		"{failure:?}"
	);
}
