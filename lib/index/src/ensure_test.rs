use std::{
	fs,
	path::{Path, PathBuf},
};

use listen_process::test_support::Reply;

use crate::{
	absorb::test_support::{NEXT, built_in, day, pending, published},
	decide::Refuse,
	ensure::ensure,
	index::{
		self, Gap,
		layout::{ARTIST_LINK, META, RECORDING, RECORDING_LISTENER, USER_STAT},
		meta,
		test_support::{BUILT_FROM, complete, meta as built_meta, parquet},
	},
	test_support::{
		accept::Accept,
		chain::{listing, second},
		full_dump::{self, fetch_reply_list, published_reply},
		known::known,
		listen_dump::{DECLARED, OWN, declaration, unpacked_in},
		pulled::pulled,
		refusing::Refusing,
		reply::printed,
		said::said,
		scripted::Scripted,
		unable::Unable,
	},
};

const DUMP: &str = "20260712-000004";
const NAME: &str = "Alexdelia";

fn quiet() -> Vec<Reply> {
	vec![printed("")]
}

fn standing(scripted: &Scripted) -> PathBuf {
	let dir = index::dir(scripted.cache());
	complete(&dir);

	dir
}

fn without(dir: &Path, part: &str) {
	fs::remove_file(dir.join(part)).unwrap();
}

fn hole() -> Vec<Gap> {
	vec![Gap {
		from: BUILT_FROM.to_owned(),
		to: "2026-08-25 00:00:03.000000+00:00".to_owned(),
	}]
}

fn holed(dir: &Path) {
	meta::write(
		dir,
		&index::Meta {
			gap: hole(),
			..built_meta()
		},
	)
	.unwrap();
}

fn link_planted(scripted: &Scripted) {
	let dir = index::dir(scripted.cache());
	fs::create_dir_all(&dir).unwrap();
	parquet(&dir.join(ARTIST_LINK));
}

#[test]
fn a_cache_holding_no_index_builds_one_from_the_dump_unpacked_then_opens_it() {
	let scripted = Scripted::new("ensure_fresh", quiet());
	unpacked_in(scripted.cache(), DUMP);
	link_planted(&scripted);
	let mut out = Vec::new();

	let index = ensure(&declaration(), &scripted.source(), &mut out, &Refuse).unwrap();

	assert_eq!(index.meta.dump, DUMP);
	assert_eq!(index.meta.own, Some(OWN));
	assert!(!scripted.cache().join("dump").join("listen").exists());
	assert_eq!(scripted.script().calls().len(), 1);
	let said = said(&out);
	let building = said
		.find(&format!("building index from {DECLARED} declared"))
		.unwrap();
	let built = said.find("index built\n").unwrap();
	let released = said.find("index built, releasing").unwrap();
	assert!(building < built && built < released, "{said}");
}

#[test]
fn a_cache_holding_no_index_keeps_the_dump_it_built_from_when_asked_to() {
	let scripted = Scripted::new("ensure_kept", quiet());
	unpacked_in(scripted.cache(), DUMP);
	link_planted(&scripted);
	let mut out = Vec::new();

	drop(ensure(&declaration(), &scripted.kept(), &mut out, &Refuse).unwrap());

	assert!(scripted.cache().join("dump").join("listen").is_dir());
	assert!(
		said(&out).contains("DECLARATIVE_LISTEN_KEEP is set, keeping"),
		"{}",
		said(&out)
	);
}

#[test]
fn a_cache_naming_its_listener_builds_the_index_around_that_listener() {
	let scripted = Scripted::new("ensure_named", quiet());
	unpacked_in(scripted.cache(), DUMP);
	link_planted(&scripted);
	fs::write(scripted.cache().join("username"), NAME).unwrap();
	known(scripted.cache(), NAME, OWN);

	let index = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Refuse).unwrap();

	assert_eq!(index.meta.own, Some(OWN));
}

#[test]
fn an_index_that_stands_is_opened_as_it_is_after_asking_what_is_published() {
	let scripted = Scripted::new("ensure_standing", quiet());
	let dir = standing(&scripted);
	let mut out = Vec::new();

	let index = ensure(&declaration(), &scripted.source(), &mut out, &Unable).unwrap();

	assert_eq!(index.meta.dump, BUILT_FROM);
	assert_eq!(scripted.script().calls().len(), 1);
	assert_eq!(said(&out), "");
	assert!(dir.join(ARTIST_LINK).exists());
}

#[test]
fn an_index_predating_its_listener_stat_derives_it_from_its_listen() {
	let scripted = Scripted::new("ensure_unstated", quiet());
	let dir = standing(&scripted);
	without(&dir, USER_STAT);
	let mut out = Vec::new();

	drop(ensure(&declaration(), &scripted.source(), &mut out, &Unable).unwrap());

	assert!(dir.join(USER_STAT).exists());
	assert!(
		said(&out).starts_with("index predates listener stat, derived from its listen"),
		"{}",
		said(&out)
	);
}

#[test]
fn an_index_predating_the_listener_count_counts_it_from_the_listen() {
	let scripted = Scripted::new("ensure_uncounted", quiet());
	let dir = standing(&scripted);
	without(&dir, RECORDING_LISTENER);
	let mut out = Vec::new();

	drop(ensure(&declaration(), &scripted.source(), &mut out, &Unable).unwrap());

	assert!(dir.join(RECORDING_LISTENER).exists());
	assert!(
		said(&out).starts_with("index predates the listener count, counted from the listen"),
		"{}",
		said(&out)
	);
}

#[test]
fn a_stale_index_derives_its_stat_before_absorbing_and_leaves_the_listener_count_to_the_absorb() {
	let waiting = pending();
	let scripted = Scripted::new(
		"ensure_ordered",
		[
			vec![published_reply(&[])],
			vec![listing(&[&waiting])],
			pulled(),
		]
		.concat(),
	);
	let built = built_in(scripted.cache());
	let dir = index::dir(scripted.cache());
	link_planted(&scripted);
	without(&dir, USER_STAT);
	without(&dir, RECORDING_LISTENER);
	meta::write(
		&dir,
		&index::Meta {
			gap: hole(),
			..built
		},
	)
	.unwrap();
	published(scripted.cache(), &waiting, &day());
	let mut out = Vec::new();

	drop(ensure(&declaration(), &scripted.source(), &mut out, &Accept).unwrap());

	let said = said(&out);
	let stat = said.find("index predates listener stat").unwrap();
	let absorbed = said.find("index absorbed up to").unwrap();
	assert!(stat < absorbed, "{said}");
	assert!(
		!said.contains("index predates the listener count"),
		"{said}"
	);
	assert!(dir.join(RECORDING_LISTENER).exists());
	assert_eq!(scripted.script().calls().len(), 5);
}

#[test]
fn a_hole_a_newer_dump_fills_is_repaired_by_rebuilding_from_it_when_the_person_agrees() {
	let scripted = Scripted::new(
		"ensure_repaired",
		[
			vec![published_reply(&[full_dump::NEWER])],
			fetch_reply_list(),
			quiet(),
		]
		.concat(),
	);
	let dir = standing(&scripted);
	holed(&dir);
	full_dump::planted(scripted.cache(), full_dump::NEWER_STAMP);

	let index = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Accept).unwrap();

	assert_eq!(index.meta.dump, full_dump::NEWER_STAMP);
	assert!(index.meta.gap.is_empty());
	assert!(!scripted.cache().join("dump").join("listen").exists());
	assert_eq!(scripted.script().calls().len(), 6);
}

#[test]
fn a_hole_the_person_will_not_have_repaired_is_left_in_the_index_that_stands() {
	let scripted = Scripted::new(
		"ensure_unrepaired",
		[
			vec![published_reply(&[full_dump::NEWER])],
			fetch_reply_list().into_iter().take(1).collect(),
			quiet(),
		]
		.concat(),
	);
	let dir = standing(&scripted);
	holed(&dir);

	let index = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Refuse).unwrap();

	assert_eq!(index.meta.dump, BUILT_FROM);
	assert_eq!(index.meta.gap.len(), 1);
	assert_eq!(scripted.script().calls().len(), 3);
}

#[test]
fn a_dump_unpacked_newer_than_the_index_is_rebuilt_from_when_the_person_agrees() {
	let scripted = Scripted::new("ensure_rebuilt", quiet());
	drop(standing(&scripted));
	unpacked_in(scripted.cache(), full_dump::NEWER_STAMP);
	let mut out = Vec::new();

	let index = ensure(&declaration(), &scripted.source(), &mut out, &Accept).unwrap();

	assert_eq!(index.meta.dump, full_dump::NEWER_STAMP);
	assert!(
		said(&out).contains("rebuilding replaces the index"),
		"{}",
		said(&out)
	);
}

#[test]
fn a_dump_published_since_is_absorbed_into_the_index_that_stands() {
	let waiting = pending();
	let scripted = Scripted::new(
		"ensure_absorbed",
		[vec![listing(&[&waiting])], pulled()].concat(),
	);
	drop(built_in(scripted.cache()));
	link_planted(&scripted);
	published(scripted.cache(), &waiting, &day());

	let index = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Accept).unwrap();

	assert_eq!(index.meta.covered(), NEXT);
	assert_eq!(index.meta.absorbed, 1);
}

#[test]
fn a_cache_holding_no_index_and_no_dump_cannot_build_one() {
	let scripted = Scripted::new("ensure_undumped", Vec::new());

	let failure = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Accept).unwrap_err();

	assert!(
		failure.to_string().starts_with("failed to execute rsync"),
		"{failure}"
	);
}

#[test]
fn a_listener_the_cache_cannot_read_stops_the_build_from_the_dump_unpacked() {
	let scripted = Scripted::new("ensure_unnamed", Vec::new());
	unpacked_in(scripted.cache(), DUMP);
	fs::create_dir_all(scripted.cache().join("username")).unwrap();

	let failure = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Accept).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!(
			"cannot read {}",
			scripted.cache().join("username").display()
		)
	);
}

#[test]
fn a_writer_refusing_the_stat_derivation_stops_the_ensure() {
	let scripted = Scripted::new("ensure_unsaid_stat", Vec::new());
	let dir = standing(&scripted);
	without(&dir, USER_STAT);

	let failure = ensure(
		&declaration(),
		&scripted.source(),
		&mut Refusing::to_say("predates listener stat"),
		&Unable,
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say predates listener stat");
}

#[test]
fn an_index_whose_meta_cannot_be_read_cannot_be_repaired_or_absorbed() {
	let scripted = Scripted::new("ensure_unmeta", Vec::new());
	let dir = standing(&scripted);
	fs::write(dir.join(META), b"not json").unwrap();

	let failure = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Unable).unwrap_err();

	assert!(failure.to_string().contains("cannot read"), "{failure}");
}

#[test]
fn a_listener_the_cache_cannot_read_stops_the_repair_from_rebuilding() {
	let scripted = Scripted::new(
		"ensure_unnamed_repair",
		[
			vec![published_reply(&[full_dump::NEWER])],
			fetch_reply_list(),
		]
		.concat(),
	);
	let dir = standing(&scripted);
	holed(&dir);
	full_dump::planted(scripted.cache(), full_dump::NEWER_STAMP);
	fs::create_dir_all(scripted.cache().join("username")).unwrap();

	let failure = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Accept).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!(
			"cannot read {}",
			scripted.cache().join("username").display()
		)
	);
}

#[test]
fn a_dump_the_person_cannot_be_asked_about_stops_the_absorption() {
	let scripted = Scripted::new("ensure_unasked", vec![listing(&[&second()])]);
	drop(standing(&scripted));

	let failure = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Unable).unwrap_err();

	assert_eq!(failure.to_string(), "no terminal to ask on");
}

#[test]
fn a_writer_refusing_the_listener_count_derivation_stops_the_ensure() {
	let scripted = Scripted::new("ensure_unsaid_count", quiet());
	let dir = standing(&scripted);
	without(&dir, RECORDING_LISTENER);

	let failure = ensure(
		&declaration(),
		&scripted.source(),
		&mut Refusing::to_say("predates the listener count"),
		&Unable,
	)
	.unwrap_err();

	assert_eq!(
		failure.to_string(),
		"refused to say predates the listener count"
	);
}

#[test]
fn an_artist_link_that_cannot_be_built_stops_the_ensure() {
	let scripted = Scripted::new("ensure_unlinked", quiet());
	let dir = standing(&scripted);
	without(&dir, ARTIST_LINK);

	let failure = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Accept).unwrap_err();

	assert!(
		failure.to_string().starts_with("failed to execute rsync"),
		"{failure}"
	);
}

#[test]
fn an_index_that_cannot_be_opened_is_an_error() {
	let scripted = Scripted::new("ensure_unopened", quiet());
	let dir = standing(&scripted);
	fs::write(dir.join(RECORDING), b"not a parquet footer").unwrap();

	let failure = ensure(&declaration(), &scripted.source(), &mut Vec::new(), &Unable).unwrap_err();

	assert!(format!("{failure:?}").contains(RECORDING), "{failure:?}");
}
