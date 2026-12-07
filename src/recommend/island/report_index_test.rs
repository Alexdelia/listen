use console::strip_ansi_codes;
use listen_index::{Gap, Meta};

use crate::recommend::island::{report_index::line, report_library::Library, test_support::meta};

fn library(seed: usize, unsupported: usize) -> Library {
	Library {
		quality: 3.0,
		seed,
		unsupported,
		user: 0,
	}
}

fn plain(meta: &Meta, library: &Library) -> Vec<String> {
	line(meta, library)
		.iter()
		.map(|each| strip_ansi_codes(each).into_owned())
		.collect()
}

#[test]
fn a_fresh_index_has_only_its_summary_line() {
	let built = Meta {
		built: "2026-10-04 12:00".to_owned(),
		recording: 1_500_000,
		user: 30,
		user_listen: 2_000_000,
		..meta()
	};

	assert_eq!(
		plain(&built, &library(4, 0)),
		vec!["index 2026-10-04 12:00: 1.5M recording 2M listen 30 user"]
	);
}

#[test]
fn an_absorbed_index_says_how_far_it_is_covered() {
	let absorbed = Meta {
		absorbed: 2,
		reached: Some("2026-10-03 23:59".to_owned()),
		..meta()
	};

	assert_eq!(
		plain(&absorbed, &library(4, 0))[1],
		"covered to 2026-10-03 after 2 incremental"
	);
}

#[test]
fn an_absorbed_index_with_nothing_reached_is_covered_as_far_as_its_dump() {
	let absorbed = Meta {
		absorbed: 1,
		dump: "2026-09-30 01:00".to_owned(),
		..meta()
	};

	assert_eq!(
		plain(&absorbed, &library(4, 0))[1],
		"covered to 2026-09-30 after 1 incremental"
	);
}

#[test]
fn every_gap_in_the_index_is_listed() {
	let gapped = Meta {
		gap: vec![
			Gap {
				from: "2026-09-01 00:00".to_owned(),
				to: "2026-09-03 00:00".to_owned(),
			},
			Gap {
				from: "2026-09-10 00:00".to_owned(),
				to: "2026-09-11 00:00".to_owned(),
			},
		],
		..meta()
	};

	assert_eq!(
		plain(&gapped, &library(4, 0))[1..],
		[
			"gap from 2026-09-01 to 2026-09-03",
			"gap from 2026-09-10 to 2026-09-11"
		]
	);
}

#[test]
fn declared_recordings_without_a_listener_are_counted_against_all_declared() {
	assert_eq!(
		plain(&meta(), &library(4, 1))[1],
		"1/5 declared recording have no listener in the index"
	);
}
