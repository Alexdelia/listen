use listen_process::test_support::Script;

use crate::{
	dump::{
		listen::{
			published::{newer_than, newest, newest_of, number, reaches_past},
			test_support::published_reply,
		},
		rsync::HOST,
		stamp,
	},
	test_support::{argument, reply::failed},
};

const BUILT: &str = "2026-07-12 00:00:04.001868+00:00";
const BASELINE: &str = "listenbrainz-dump-2593-20260712-000004-full";

fn repairs(name: &str, baseline: &str) -> bool {
	reaches_past(name, stamp::reach(baseline).unwrap_or_default())
}

fn published(candidate_list: &[&str]) -> Option<String> {
	newest_of(
		candidate_list
			.iter()
			.map(|candidate| (*candidate).to_owned()),
	)
}

fn listed(name_list: &[&str]) -> Script {
	Script::new(vec![published_reply(name_list)])
}

#[test]
fn the_dump_number_is_read_out_of_the_published_name() {
	assert_eq!(
		number("listenbrainz-dump-2593-20260712-000004-full"),
		Some(2593)
	);
	assert_eq!(
		number("listenbrainz-dump-2593-20260712-000004-incremental"),
		None
	);
	assert_eq!(number("LATEST"), None);
}

#[test]
fn the_newest_published_dump_is_the_highest_numbered_one() {
	assert_eq!(
		published(&[
			"listenbrainz-dump-2592-20260705-000003-full",
			"listenbrainz-dump-2593-20260712-000004-full",
		]),
		Some("listenbrainz-dump-2593-20260712-000004-full".to_owned())
	);
}

#[test]
fn a_wider_dump_number_is_still_the_newer_one() {
	assert_eq!(
		published(&[
			"listenbrainz-dump-1000-20340101-000001-full",
			"listenbrainz-dump-999-20330101-000001-full",
		]),
		Some("listenbrainz-dump-1000-20340101-000001-full".to_owned())
	);
}

#[test]
fn a_full_dump_published_past_the_baseline_is_the_one_that_repairs_a_gap() {
	assert!(
		repairs("listenbrainz-dump-2600-20260901-000003-full", BUILT),
		"what the index absorbed its way to is no reason to leave a hole unrepaired"
	);
}

#[test]
fn the_dump_the_index_was_already_built_from_repairs_nothing() {
	assert!(!repairs(BASELINE, BUILT));
}

#[test]
fn a_full_dump_older_than_the_baseline_repairs_nothing() {
	assert!(!repairs(
		"listenbrainz-dump-2592-20260705-000003-full",
		BUILT
	));
}

#[test]
fn nothing_published_is_nothing_to_fetch() {
	assert_eq!(published(&["LATEST", "index.html"]), None);
}

#[test]
fn the_newest_dump_is_asked_of_the_published_module() {
	let script = listed(&[
		"listenbrainz-dump-2592-20260705-000003-full",
		"listenbrainz-dump-2593-20260712-000004-full",
		"LATEST",
	]);

	assert_eq!(
		newest(&script).unwrap().as_deref(),
		Some("listenbrainz-dump-2593-20260712-000004-full")
	);
	assert_eq!(
		argument::of(&script.calls()[0]),
		["--list-only", &format!("{HOST}/listenbrainz/fullexport/")]
	);
}

#[test]
fn a_module_publishing_no_full_dump_has_no_newest_one() {
	assert_eq!(newest(&listed(&["LATEST"])).unwrap(), None);
}

#[test]
fn a_listing_rsync_refuses_leaves_no_newest_dump() {
	let script = Script::new(vec![failed(5, "refused")]);

	let error = newest(&script).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("rsync could not list {HOST}/listenbrainz/fullexport/\nrefused")
	);
}

#[test]
fn a_dump_published_past_the_baseline_is_the_newer_one() {
	let script = listed(&["listenbrainz-dump-2600-20260901-000003-full"]);

	assert_eq!(
		newer_than(&script, BUILT).unwrap().as_deref(),
		Some("listenbrainz-dump-2600-20260901-000003-full")
	);
}

#[test]
fn nothing_past_the_baseline_is_nothing_newer() {
	assert_eq!(newer_than(&listed(&[BASELINE]), BUILT).unwrap(), None);
}

#[test]
fn a_baseline_that_cannot_be_read_is_reported_before_anything_is_listed() {
	let script = listed(&[BASELINE]);

	let error = newer_than(&script, "not a timestamp").unwrap_err();

	assert_eq!(
		error.to_string(),
		"cannot read the timestamp not a timestamp"
	);
	assert_eq!(script.calls().len(), 0);
}

#[test]
fn a_listing_that_fails_leaves_the_baseline_without_a_newer_dump() {
	let script = Script::new(vec![failed(5, "refused")]);

	let error = newer_than(&script, BUILT).unwrap_err();

	assert!(error.to_string().starts_with("rsync could not list"));
}
