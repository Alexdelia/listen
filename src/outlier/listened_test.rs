use std::{
	fs,
	time::{Duration, SystemTime},
};

use console::strip_ansi_codes;
use listen_agent::test_support::Answer;
use listen_clock::test_support::Manual;
use listen_index::own::Gap;

use crate::{
	declaration::Source,
	endpoint::{Remote, test_support::Local},
	outlier::{
		cache,
		dump::Held,
		fetch::{Listen, ListenCount},
		listened::{dumped, listened},
		test_support::{Bench, listen_stat, recording},
	},
	test_support::Scratch,
	world::test_support::RefusingOn,
};

const MBID: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";

fn plain(text: Vec<u8>) -> String {
	strip_ansi_codes(&String::from_utf8(text).unwrap()).into_owned()
}

fn cached() -> ListenCount {
	ListenCount::from([(
		MBID.parse().unwrap(),
		Listen {
			artist: "UNDEAD CORPORATION".to_owned(),
			count: 3,
			track: "Fairy Dance".to_owned(),
		},
	)])
}

fn held() -> Held {
	Held {
		covered: 0,
		count: cached(),
		dump: "2026-07-12".to_owned(),
		fold: Some(ListenCount::from([(
			Source::from_u128(9),
			Listen {
				artist: "Johnny Cash".to_owned(),
				count: 1,
				track: "Hurt".to_owned(),
			},
		)])),
		gap: vec![Gap {
			from: "2026-07-12 00:00:04".to_owned(),
			to: "2026-07-23 00:00:03".to_owned(),
		}],
		reached: "2999-01-01 00:00:00".to_owned(),
		through: None,
	}
}

#[test]
fn an_api_run_asks_no_dump() {
	let bench = Bench::new("listened_api");

	let held = dumped(
		&bench.access(),
		&mut Vec::new(),
		&mut Vec::new(),
		"rob",
		false,
		true,
	)
	.unwrap();

	assert!(held.is_none());
}

#[test]
fn a_dump_run_with_nothing_unpacked_or_cached_holds_nothing() {
	let bench = Bench::new("listened_dump_nothing");
	let mut out = Vec::new();

	let held = dumped(
		&bench.access(),
		&mut out,
		&mut Vec::new(),
		"rob",
		false,
		false,
	)
	.unwrap();

	assert!(held.is_none());
	assert_eq!(out, b"");
}

#[test]
fn the_listen_stat_is_fetched_cached_and_told() {
	let scratch = Scratch::new("listened_fetched");
	let local = Local::in_turn(vec![listen_stat(
		1,
		&[recording(
			Some(MBID),
			3,
			"Fairy Dance",
			"UNDEAD CORPORATION",
		)],
	)]);
	let (mut out, mut err) = (Vec::new(), Vec::new());

	let listened = listened(
		&local.remote(),
		scratch.path(),
		&mut out,
		&mut err,
		"rob",
		false,
		None,
	)
	.unwrap();

	assert_eq!(listened.count.len(), 1);
	assert_eq!(listened.covered.ago, 0);
	assert!(listened.covered.gap.is_empty());
	assert_eq!(plain(out), "fetched 1 recording for rob\n\n");
	assert_eq!(err, b"");
	assert_eq!(
		cache::listen::read(scratch.path(), "rob")
			.unwrap()
			.unwrap()
			.len(),
		1
	);
}

#[test]
fn a_listen_stat_in_the_cache_is_told_and_not_asked_again() {
	let scratch = Scratch::new("listened_cached");
	cache::listen::write(scratch.path(), "rob", &cached()).unwrap();
	let local = Local::in_turn(Vec::new());
	let mut out = Vec::new();

	let listened = listened(
		&local.remote(),
		scratch.path(),
		&mut out,
		&mut Vec::new(),
		"rob",
		false,
		None,
	)
	.unwrap();

	assert_eq!(listened.count.len(), 1);
	assert_eq!(
		plain(out),
		"cached listen stat for rob (--refresh to update)\n\n"
	);
	assert_eq!(local.server.path_list(), Vec::<String>::new());
}

#[test]
fn a_refresh_asks_the_server_whatever_the_cache_holds() {
	let scratch = Scratch::new("listened_refresh");
	cache::listen::write(scratch.path(), "rob", &cached()).unwrap();
	let local = Local::in_turn(vec![listen_stat(0, &[])]);
	let mut out = Vec::new();

	let listened = listened(
		&local.remote(),
		scratch.path(),
		&mut out,
		&mut Vec::new(),
		"rob",
		true,
		None,
	)
	.unwrap();

	assert!(listened.count.is_empty());
	assert_eq!(plain(out), "fetched 0 recording for rob\n\n");
	assert_eq!(local.server.path_list().len(), 1);
}

#[test]
fn a_dump_held_gives_its_counts_and_the_windows_no_dump_covered() {
	let scratch = Scratch::new("listened_held");
	let local = Local::in_turn(Vec::new());
	let (mut out, mut err) = (Vec::new(), Vec::new());

	let listened = listened(
		&local.remote(),
		scratch.path(),
		&mut out,
		&mut err,
		"rob",
		false,
		Some(&held()),
	)
	.unwrap();

	assert_eq!(listened.count.len(), 2);
	assert_eq!(listened.covered.ago, 0);
	assert_eq!(listened.covered.gap.len(), 1);
	assert!(plain(out).starts_with("1 window no dump covered, "));
	assert_eq!(err, b"");
	assert_eq!(local.server.path_list(), Vec::<String>::new());
}

#[test]
fn a_clock_before_the_epoch_stops_the_windows_of_a_dump_held() {
	let scratch = Scratch::new("listened_clock");
	let local = Local::in_turn(Vec::new());
	let clock = Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_sub(Duration::from_secs(1))
			.expect("a time before the epoch"),
	);

	let error = listened(
		&Remote {
			clock: &clock,
			..local.remote()
		},
		scratch.path(),
		&mut Vec::new(),
		&mut Vec::new(),
		"rob",
		false,
		Some(&held()),
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "system clock is before the unix epoch");
}

#[test]
fn a_cache_that_cannot_be_read_stops_the_run_with_its_path() {
	let scratch = Scratch::new("listened_unreadable");
	let path = scratch.path().join("listen").join("rob.json");
	fs::create_dir_all(&path).unwrap();
	let local = Local::in_turn(Vec::new());

	let error = listened(
		&local.remote(),
		scratch.path(),
		&mut Vec::new(),
		&mut Vec::new(),
		"rob",
		false,
		None,
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), format!("cannot read {}", path.display()));
}

#[test]
fn a_cache_that_cannot_be_written_stops_the_run_with_its_path() {
	let scratch = Scratch::new("listened_unwritable");
	let path = scratch.path().join("listen").join("rob.json");
	fs::create_dir_all(&path).unwrap();
	let local = Local::in_turn(vec![listen_stat(0, &[])]);

	let error = listened(
		&local.remote(),
		scratch.path(),
		&mut Vec::new(),
		&mut Vec::new(),
		"rob",
		true,
		None,
	)
	.err()
	.unwrap();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", path.display())
	);
}

#[test]
fn a_server_that_refuses_stops_the_run() {
	let scratch = Scratch::new("listened_refused");
	let local = Local::in_turn(vec![Answer::new(404, b"no such user")]);

	let error = listened(
		&local.remote(),
		scratch.path(),
		&mut Vec::new(),
		&mut Vec::new(),
		"rob",
		false,
		None,
	)
	.err()
	.unwrap();

	assert!(
		error
			.to_string()
			.starts_with("failed to fetch listen stats for rob")
	);
}

#[test]
fn an_out_that_refuses_stops_the_telling_of_what_was_cached_or_fetched() {
	let scratch = Scratch::new("listened_out_refused");
	cache::listen::write(scratch.path(), "rob", &cached()).unwrap();

	for (refused, refresh) in [("cached", false), ("fetched", true)] {
		let local = Local::in_turn(vec![listen_stat(0, &[])]);

		let error = listened(
			&local.remote(),
			scratch.path(),
			&mut RefusingOn(refused),
			&mut Vec::new(),
			"rob",
			refresh,
			None,
		)
		.err()
		.unwrap();

		assert_eq!(error.to_string(), "refused", "{refused}");
	}
}
