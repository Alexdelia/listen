use std::{
	fs,
	time::{Duration, SystemTime},
};

use console::strip_ansi_codes;
use listen_clock::test_support::Manual;

use crate::{
	outlier::{
		cache,
		dump::{
			Held,
			listen::listen,
			test_support::{Bench, DUMP, MBID, NEWER, held, known, plays, unpacked},
		},
	},
	world::test_support::Refusing,
};

const NAME: &str = "rob";

fn plain(text: Vec<u8>) -> String {
	strip_ansi_codes(&String::from_utf8(text).unwrap()).into_owned()
}

#[test]
fn no_unpacked_dump_and_no_cache_holds_nothing() {
	let bench = Bench::new("dump_listen_nothing");
	let mut out = Vec::new();

	let held = listen(&bench.access(), &mut out, &mut Vec::new(), NAME, false).unwrap();

	assert!(held.is_none());
	assert_eq!(plain(out), "");
	assert_eq!(bench.run.calls().len(), 0);
}

#[test]
fn cached_count_is_held_and_announced() {
	let bench = Bench::new("dump_listen_cached");
	known(bench.cache(), NAME);
	cache::dump::write(bench.cache(), NAME, &held()).unwrap();
	let (mut out, mut err) = (Vec::new(), Vec::new());

	let kept = listen(&bench.access(), &mut out, &mut err, NAME, false)
		.unwrap()
		.unwrap();

	assert_eq!(kept.reach(), DUMP);
	assert_eq!(
		plain(out),
		"0 recording off the dump for rob, covering up to 2026-07-12 00:00 \
		(3 day ago, last listen 2026-07-12 00:00, --refresh to read the dump again)\n\n"
	);
	assert!(plain(err).contains("cannot read what is published"));
	assert_eq!(bench.run.calls().len(), 1);
}

#[test]
fn a_dump_unpacked_and_never_read_is_scanned_then_announced() {
	let bench = Bench::new("dump_listen_scanned");
	known(bench.cache(), NAME);
	unpacked(bench.cache());
	let mut out = Vec::new();

	let scanned = listen(&bench.access(), &mut out, &mut Vec::new(), NAME, false)
		.unwrap()
		.unwrap();

	assert_eq!(plays(&scanned, MBID), Some(1));
	let said = plain(out);
	assert!(said.starts_with("reading own listen off the unpacked dump, once per dump\n"));
	assert!(said.contains("1 recording off the dump for rob"));
}

#[test]
fn another_dump_unpacked_is_said_before_it_is_scanned() {
	let bench = Bench::new("dump_listen_another");
	known(bench.cache(), NAME);
	unpacked(bench.cache());
	let older = Held {
		dump: NEWER.to_owned(),
		..held()
	};
	cache::dump::write(bench.cache(), NAME, &older).unwrap();
	let mut out = Vec::new();

	let scanned = listen(&bench.access(), &mut out, &mut Vec::new(), NAME, false)
		.unwrap()
		.unwrap();

	assert_eq!(scanned.dump, DUMP);
	assert!(plain(out).starts_with(&format!(
		"the dump unpacked is not the one the counts were read off, reading {DUMP} up"
	)));
}

#[test]
fn a_cache_that_cannot_be_read_stops_the_read() {
	let bench = Bench::new("dump_listen_unreadable");
	fs::create_dir_all(bench.cache().join("own").join("rob.json")).unwrap();

	let error = listen(
		&bench.access(),
		&mut Vec::new(),
		&mut Vec::new(),
		NAME,
		false,
	)
	.err()
	.unwrap();

	assert!(error.to_string().starts_with("cannot read "));
}

#[test]
fn an_unstamped_dump_that_cannot_be_said_stops_the_read() {
	let bench = Bench::new("dump_listen_unstamped");
	unpacked(bench.cache());
	fs::remove_file(bench.cache().join("dump").join("listen").join("TIMESTAMP")).unwrap();

	let error = listen(&bench.access(), &mut Vec::new(), &mut Refusing, NAME, false)
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn another_dump_that_cannot_be_said_stops_the_read() {
	let bench = Bench::new("dump_listen_another_refused");
	unpacked(bench.cache());
	let older = Held {
		dump: NEWER.to_owned(),
		..held()
	};
	cache::dump::write(bench.cache(), NAME, &older).unwrap();

	let error = listen(&bench.access(), &mut Refusing, &mut Vec::new(), NAME, false)
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_fold_that_cannot_be_said_stops_the_read() {
	let bench = Bench::new("dump_listen_fold_refused");
	known(bench.cache(), NAME);
	cache::dump::write(bench.cache(), NAME, &held()).unwrap();

	let error = listen(&bench.access(), &mut Vec::new(), &mut Refusing, NAME, false)
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_clock_before_the_epoch_cannot_announce_the_counts() {
	let mut bench = Bench::new("dump_listen_before_epoch");
	bench.clock = Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_sub(Duration::from_secs(1))
			.unwrap(),
	);
	known(bench.cache(), NAME);
	cache::dump::write(bench.cache(), NAME, &held()).unwrap();

	let error = listen(
		&bench.access(),
		&mut Vec::new(),
		&mut Vec::new(),
		NAME,
		false,
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "system clock is before the unix epoch");
}
