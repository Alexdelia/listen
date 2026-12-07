use std::{fs, path::PathBuf};

use listen_clock::test_support::Manual;

use crate::{
	build::{
		scan::Scan,
		stage::Stage,
		test_support::{quiet, whole},
	},
	index::layout::BUCKET,
	test_support::{clock::fixed, refusing::Refusing, said::said, scratch},
};

fn opened<'clock>(clock: &'clock Manual, name: &str) -> (PathBuf, Scan<'clock>) {
	let dir = scratch::of("scan", name);
	let work = dir.join("work");
	fs::create_dir_all(&work).unwrap();
	let listen = whole(&dir);

	let scan = Scan::of(&work, &listen.dir, clock, false, quiet()).unwrap();

	(dir, scan)
}

fn rows(scan: &Scan<'_>, of: &str) -> u64 {
	scan.count(&scan.work().join(of)).unwrap()
}

#[test]
fn a_scan_holds_the_shards_of_the_dump_and_says_how_it_sized_itself() {
	let dir = scratch::of("scan", "sized");
	let work = dir.join("work");
	let listen = whole(&dir);
	let clock = fixed();
	let mut out = Vec::new();

	let scan = Scan::of(&work, &listen.dir, &clock, false, &mut out).unwrap();

	assert_eq!(scan.work(), work);
	drop(scan);
	let said = said(&out);
	assert!(said.contains(" thread, "), "{said}");
	assert!(
		said.ends_with(" query at once, dump read in 1 slice\n"),
		"{said}"
	);
}

#[test]
fn a_dump_holding_no_shard_cannot_be_scanned() {
	let dir = scratch::of("scan", "shardless");
	let empty = dir.join("empty");
	fs::create_dir_all(&empty).unwrap();

	let failure = Scan::of(&dir.join("work"), &empty, &fixed(), false, quiet())
		.err()
		.unwrap();

	assert!(
		failure.to_string().contains("no parquet shard under"),
		"{failure}"
	);
}

#[test]
fn a_work_directory_whose_name_holds_a_quote_is_scanned() {
	let dir = scratch::of("scan", "it's quoted");
	let work = dir.join("it's work");
	fs::create_dir_all(&work).unwrap();
	let listen = whole(&dir);
	let clock = fixed();

	let scan = Scan::of(&work, &listen.dir, &clock, false, quiet()).unwrap();
	let partial = scan
		.batched(Stage::Library, "part", &|shard| {
			format!("select user_id from read_parquet({shard})")
		})
		.unwrap();

	assert_eq!(partial, work.join("part"));
	assert!(rows(&scan, "part/0.parquet") > 0);
}

#[test]
fn a_writer_refusing_the_sizing_stops_the_scan() {
	let dir = scratch::of("scan", "unsized");
	let listen = whole(&dir);

	let failure = Scan::of(
		&dir.join("work"),
		&listen.dir,
		&fixed(),
		false,
		&mut Refusing::to_say(" thread, "),
	)
	.err()
	.unwrap();

	assert_eq!(failure.to_string(), "refused to say  thread, ");
}

#[test]
fn a_scan_counts_the_rows_of_a_parquet() {
	let clock = fixed();
	let (dir, scan) = opened(&clock, "count");

	let counted = scan.count(&dir.join("listen").join("0.parquet")).unwrap();

	assert!(counted > 0);
}

#[test]
fn a_step_writes_its_parquet_once_and_leaves_it_on_a_second_go() {
	let clock = fixed();
	let (dir, scan) = opened(&clock, "step");
	let work = dir.join("work");
	let into = work.join("step.parquet");

	scan.step(Stage::Pool, &into, "select 1 as one").unwrap();
	scan.step(
		Stage::Pool,
		&into,
		"select 1 as one union all select 2 as one",
	)
	.unwrap();

	assert_eq!(scan.count(&into).unwrap(), 1);
}

#[test]
fn a_step_whose_select_fails_leaves_no_parquet() {
	let clock = fixed();
	let (dir, scan) = opened(&clock, "failing_step");
	let work = dir.join("work");
	let into = work.join("step.parquet");

	let failure = scan
		.step(Stage::Pool, &into, "select * from nowhere")
		.unwrap_err();

	assert!(format!("{failure:?}").contains("nowhere"), "{failure:?}");
	assert!(!into.exists());
}

#[test]
fn a_stage_starts_the_bar_the_board_planned_for_it() {
	let clock = fixed();
	let (_, scan) = opened(&clock, "stage");

	let bar = scan.stage(Stage::Own).unwrap();

	bar.inc(1);
	assert_eq!(bar.position(), 1);
}

#[test]
fn the_dump_is_read_in_slices_each_written_to_its_own_parquet() {
	let clock = fixed();
	let (dir, scan) = opened(&clock, "batched");
	let work = dir.join("work");

	let partial = scan
		.batched(Stage::Library, "part", &|shard| {
			format!("select user_id from read_parquet({shard})")
		})
		.unwrap();

	assert_eq!(partial, work.join("part"));
	assert!(rows(&scan, "part/0.parquet") > 0);
}

#[test]
fn a_slice_directory_that_cannot_be_created_stops_the_dump_from_being_read() {
	let clock = fixed();
	let (dir, scan) = opened(&clock, "unsliced");
	let work = dir.join("work");
	fs::write(work.join("part"), b"in the way").unwrap();

	let failure = scan
		.batched(Stage::Library, "part", &|_| "select 1".to_owned())
		.unwrap_err();

	assert!(
		format!("{failure:?}").contains("cannot create"),
		"{failure:?}"
	);
}

#[test]
fn a_slice_whose_select_fails_stops_the_dump_from_being_read() {
	let clock = fixed();
	let (_, scan) = opened(&clock, "failing_slice");

	let failure = scan
		.batched(Stage::Library, "part", &|_| {
			"select * from nowhere".to_owned()
		})
		.unwrap_err();

	assert!(format!("{failure:?}").contains("nowhere"), "{failure:?}");
}

#[test]
fn a_bucketed_parquet_holds_one_shard_per_bucket() {
	let clock = fixed();
	let (dir, scan) = opened(&clock, "bucketed");
	let work = dir.join("work");
	let into = work.join("bucket");

	scan.bucketed(&into, Stage::Compact, &|bucket| {
		format!("select {bucket} as bucket")
	})
	.unwrap();

	for bucket in 0..BUCKET {
		assert_eq!(rows(&scan, &format!("bucket/{bucket}.parquet")), 1);
	}
}

#[test]
fn a_bucketed_parquet_keeps_the_shards_a_previous_go_already_wrote() {
	let clock = fixed();
	let (dir, scan) = opened(&clock, "resumed");
	let work = dir.join("work");
	let into = work.join("bucket");
	scan.bucketed(&into, Stage::Compact, &|_| "select 1 as one".to_owned())
		.unwrap();

	scan.bucketed(&into, Stage::Compact, &|_| {
		"select 1 as one union all select 2 as one".to_owned()
	})
	.unwrap();

	assert_eq!(rows(&scan, "bucket/0.parquet"), 1);
}

#[test]
fn a_bucket_directory_that_cannot_be_created_stops_the_bucketing() {
	let clock = fixed();
	let (dir, scan) = opened(&clock, "unbucketed");
	let work = dir.join("work");
	let into = work.join("bucket");
	fs::write(&into, b"in the way").unwrap();

	let failure = scan
		.bucketed(&into, Stage::Compact, &|_| "select 1".to_owned())
		.unwrap_err();

	assert!(
		format!("{failure:?}").contains("cannot create"),
		"{failure:?}"
	);
}

#[test]
fn a_bucket_whose_select_fails_stops_the_bucketing() {
	let clock = fixed();
	let (dir, scan) = opened(&clock, "failing_bucket");
	let work = dir.join("work");

	let failure = scan
		.bucketed(&work.join("bucket"), Stage::Compact, &|_| {
			"select * from nowhere".to_owned()
		})
		.unwrap_err();

	assert!(format!("{failure:?}").contains("nowhere"), "{failure:?}");
}
