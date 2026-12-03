use std::fs;

use miette::miette;

use crate::{
	dump::Pending,
	own::{
		Fold,
		fold::run,
		test_support::{AAAA, BBBB, OWN, WINDOW, first, listen, planted, pulled, second},
	},
	test_support::{refusing::Refusing, reply::spawned, said::said, scripted::Scripted},
};

const SECOND_END: &str = "2026-08-23 00:00:02.000000+00:00";

const WINDOW_LIST: [[&str; 2]; 2] = [WINDOW, [WINDOW[1], SECOND_END]];
const LISTEN_LIST: [(&str, &str); 2] =
	[(AAAA, "2026-08-21 10:00:00"), (BBBB, "2026-08-22 10:00:00")];

fn staged(tag: &str, pending_list: &[&Pending]) -> Scripted {
	let replies = pending_list.iter().flat_map(|_| pulled()).collect();
	let scripted = Scripted::new(tag, replies);
	let root = scripted.cache().join("dump");
	fs::create_dir_all(&root).unwrap();

	for (index, pending) in pending_list.iter().enumerate() {
		let (mbid, at) = LISTEN_LIST[index];

		planted(&root, pending, WINDOW_LIST[index], &[listen(OWN, mbid, at)]);
	}

	scripted
}

fn summary(fold: &Fold) -> (u32, String, usize, usize) {
	(
		fold.through,
		fold.reached.clone(),
		fold.play.len(),
		fold.gap.len(),
	)
}

#[test]
fn every_pending_dump_is_pulled_unpacked_and_folded_onto_the_count_it_reached_in_order() {
	let (first, second) = (first(), second());
	let scripted = staged("whole", &[&first, &second]);
	let mut err = Vec::new();
	let mut folded = Vec::new();

	run(
		&scripted.source(),
		&mut err,
		&[&first, &second],
		OWN,
		WINDOW[0],
		&mut |fold| {
			folded.push(summary(&fold));

			Ok(())
		},
	)
	.unwrap();

	assert_eq!(
		folded,
		[
			(2636, WINDOW[1].to_owned(), 1, 0),
			(2637, SECOND_END.to_owned(), 1, 0)
		]
	);
	assert_eq!(scripted.script().calls().len(), 6);
	assert!(!scripted.cache().join("dump").join("incremental").exists());
	assert_eq!(said(&err), "");
}

#[test]
fn what_the_fold_and_the_pipeline_say_reaches_the_one_writer() {
	let first = first();
	let scripted = staged("kept", &[&first]);
	planted(
		&scripted.cache().join("dump"),
		&first,
		[WINDOW[0], "END_TIMESTAMP"],
		&[],
	);
	let mut err = Vec::new();

	run(
		&scripted.kept(),
		&mut err,
		&[&first],
		OWN,
		WINDOW[0],
		&mut |_| Ok(()),
	)
	.unwrap();

	let said = said(&err);
	assert_eq!(said.lines().count(), 4, "{said}");
	assert_eq!(
		said.lines()
			.filter(|line| line.starts_with("DECLARATIVE_LISTEN_KEEP is set, keeping "))
			.count(),
		3
	);
	assert!(said.contains(&format!("{} carries no timestamp", first.name)));
}

#[test]
fn a_fold_that_fails_still_releases_its_dump_and_stops_the_count() {
	let (first, second) = (first(), second());
	let scripted = staged("failing", &[&first, &second]);
	let mut folded = 0_usize;

	let error = run(
		&scripted.source(),
		&mut Vec::new(),
		&[&first, &second],
		OWN,
		WINDOW[0],
		&mut |_| {
			folded += 1;

			Err(miette!("stopped"))
		},
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "stopped");
	assert_eq!(folded, 1);
	assert!(!scripted.cache().join("dump").join("incremental").exists());
}

#[test]
fn a_dump_that_cannot_be_pulled_stops_the_count_before_it_is_folded() {
	let first = first();
	let scripted = Scripted::new("fold_unpulled", vec![spawned(23, "", "no such module")]);
	let mut folded = 0_usize;

	let error = run(
		&scripted.source(),
		&mut Vec::new(),
		&[&first],
		OWN,
		WINDOW[0],
		&mut |_| {
			folded += 1;

			Ok(())
		},
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "rsync failed\nno such module");
	assert_eq!(folded, 0);
}

#[test]
fn a_window_notice_the_writer_refuses_stops_the_count() {
	let first = first();
	let scripted = staged("refused", &[&first]);
	planted(
		&scripted.cache().join("dump"),
		&first,
		[WINDOW[0], "END_TIMESTAMP"],
		&[],
	);

	let error = run(
		&scripted.source(),
		&mut Refusing::to_say("carries no timestamp"),
		&[&first],
		OWN,
		WINDOW[0],
		&mut |_| Ok(()),
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused to say carries no timestamp");
}

#[test]
fn a_dump_too_big_for_the_disk_stops_the_count_before_anything_is_pulled() {
	let mut first = first();
	first.size = u64::MAX;
	let scripted = Scripted::new("fold_roomless", Vec::new());

	let error = run(
		&scripted.source(),
		&mut Vec::new(),
		&[&first],
		OWN,
		WINDOW[0],
		&mut |_| Ok(()),
	)
	.unwrap_err();

	assert!(error.to_string().starts_with("the dump needs "), "{error}");
	assert_eq!(scripted.script().calls(), Vec::new());
}

#[test]
fn a_cache_whose_dump_directory_cannot_be_made_stops_the_count() {
	let first = first();
	let scripted = Scripted::new("fold_blocked_root", Vec::new());
	fs::write(scripted.cache().join("dump"), "a file").unwrap();

	let error = run(
		&scripted.source(),
		&mut Vec::new(),
		&[&first],
		OWN,
		WINDOW[0],
		&mut |_| Ok(()),
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", scripted.cache().join("dump").display())
	);
}

#[test]
fn an_index_directory_that_cannot_be_made_stops_the_count_before_anything_is_pulled() {
	let first = first();
	let scripted = Scripted::new("fold_blocked_index", Vec::new());
	fs::write(scripted.cache().join("index"), "a file").unwrap();

	let error = run(
		&scripted.source(),
		&mut Vec::new(),
		&[&first],
		OWN,
		WINDOW[0],
		&mut |_| Ok(()),
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!(
			"cannot create {}",
			scripted.cache().join("index").join("spill").display()
		)
	);
	assert_eq!(scripted.script().calls(), Vec::new());
}
