use console::strip_ansi_codes;
use listen_index::{Gap, Meta};

use crate::{
	args::POPULARITY_DAMP,
	recommend::{
		island::{
			report::{Mode, Report, Run, of},
			round::Round,
			score::{Backing, Tuning},
			seed,
			test_support::{LineLimit, found, library, meta, source},
		},
		test_support::tagged,
	},
	test_support::Scratch,
};

const TUNING: Tuning = Tuning {
	allow_known_artist: false,
	backing: Backing::Head,
	damp: POPULARITY_DAMP,
};

fn report_on(served: &[usize], mode: Mode, meta: &Meta, library: &seed::Library) -> Report {
	let found = found(served);
	let round = vec![Round::of(&found, None)];

	of(
		&Run {
			granularity: 1.5,
			library,
			meta,
			mode,
			tuning: TUNING,
		},
		&found,
		round,
	)
}

fn report(served: &[usize], mode: Mode) -> Report {
	report_on(served, mode, &meta(), &library(&[&[0, 1, 2][..]; 4], 5))
}

fn printed(report: &Report) -> String {
	let mut out = Vec::new();

	report.print(&mut out).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

fn richer_meta() -> Meta {
	Meta {
		absorbed: 2,
		built: "2026-10-04 12:00".to_owned(),
		gap: vec![Gap {
			from: "2026-09-01 00:00".to_owned(),
			to: "2026-09-03 00:00".to_owned(),
		}],
		reached: Some("2026-10-03 23:59".to_owned()),
		recording: 1_500_000,
		user: 30,
		user_listen: 2_000_000,
		..meta()
	}
}

fn with_one_unsupported_declared(mut library: seed::Library) -> seed::Library {
	library.declared.push(source(200));

	library
}

#[test]
fn the_report_prints_the_index_the_barren_islands_and_every_island() {
	let report = report_on(
		&[3, 0],
		Mode::Detected,
		&richer_meta(),
		&with_one_unsupported_declared(library(&[&[0, 1, 2][..]; 4], 5)),
	);

	assert_eq!(
		printed(&report),
		"index 2026-10-04 12:00: 1.5M recording 2M listen 30 user
covered to 2026-10-03 after 2 incremental
gap from 2026-09-01 to 2026-09-03
1/5 declared recording have no listener in the index

isl1 no candidate    1 user    2 seed
isl0 3.00 promise  3.00    4 user    2 seed
isl1 3.00 promise  3.00    1 user    2 seed
"
	);
}

#[test]
fn a_report_of_a_fresh_index_prints_only_its_summary_line() {
	let text = printed(&report(&[3], Mode::Detected));

	assert_eq!(
		text,
		"index : 0 recording 0 listen 0 user

isl0 3.00 promise  3.00    4 user    2 seed
"
	);
}

#[test]
fn a_report_with_no_island_says_none_has_a_candidate() {
	assert_eq!(
		printed(&report(&[], Mode::Detected)),
		"index : 0 recording 0 listen 0 user\n\nno island has a candidate\n"
	);
}

#[test]
fn a_writer_that_runs_out_of_room_fails_the_report_wherever_it_stops() {
	let report = report_on(
		&[3, 0],
		Mode::Detected,
		&richer_meta(),
		&with_one_unsupported_declared(library(&[&[0, 1, 2][..]; 4], 5)),
	);

	assert_eq!(LineLimit::needed(|out| report.print(out)), 8);
}

#[test]
fn the_report_serialises_its_parts_without_the_index_meta() {
	let json = serde_json::to_value(report(&[3], Mode::Pinned)).unwrap();

	assert_eq!(json["mode"], "pinned");
	assert_eq!(json["library"]["seed"], 4_u32);
	assert!(json["library"].get("q").is_some());
	assert!(json["library"].get("quality").is_none());
	assert_eq!(json["library"]["unsupported"], 0_u32);
	assert_eq!(json["tuning"]["backing"], "head");
	assert_eq!(json["tuning"]["granularity"], 1.5_f64);
	assert_eq!(json["round"].as_array().unwrap().len(), 1);
	assert_eq!(json["island"][0]["name"], "isl0");
	assert!(json.get("index").is_none());
}

#[test]
fn the_report_mode_serialises_in_snake_case() {
	for (mode, name) in [
		(Mode::Detected, "detected"),
		(Mode::Pinned, "pinned"),
		(Mode::Requested, "requested"),
	] {
		assert_eq!(
			serde_json::to_value(report(&[], mode)).unwrap()["mode"],
			name
		);
	}
}

#[test]
fn labelling_a_report_reads_the_tag_of_each_seed_of_each_island() {
	let scratch = Scratch::new("island_report_labelled");
	tagged(scratch.path(), source(0), "Mela!", "Ryokuoushoku");

	let value =
		serde_json::to_value(report(&[3, 0], Mode::Detected).labelled(scratch.path())).unwrap();

	assert_eq!(
		value["island"][0]["seed"][0]["label"],
		"Mela! - Ryokuoushoku"
	);
	assert!(value["island"][1]["seed"][0]["label"].is_null());
}
