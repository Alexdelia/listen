use std::{fs, path::PathBuf};

use crate::{
	build::test_support::{DUMP, whole},
	decide::Refuse,
	dump::Listen,
	index::{
		self,
		test_support::{BUILT_FROM, complete},
	},
	rebuild::{asked, named, newer, rebuilt, to_build_from, worth_rebuilding},
	test_support::{
		accept::Accept,
		clock::INDEX_BUILT_ON,
		full_dump::{self, fetch_reply_list, published_reply},
		known::known,
		listen_dump::{declaration, unpacked_in},
		refusing::Refusing,
		said::said,
		scratch,
		scripted::Scripted,
		unable::Unable,
	},
};

const BUILT: &str = "2026-07-12 00:00:04.001868+00:00";
const LISTENER: u32 = 35598;
const NAME: &str = "Alexdelia";
const NEWER_DUMP: &str = "20261001-000004";

fn listen(name: &str) -> Listen {
	Listen {
		dir: PathBuf::new(),
		name: name.to_owned(),
	}
}

#[test]
fn the_dump_an_index_was_built_from_is_never_one_to_rebuild_from() {
	assert!(!newer(&listen(BUILT), BUILT));
}

#[test]
fn a_dump_reaching_past_the_index_baseline_is_one_to_rebuild_from() {
	assert!(newer(&listen("2026-08-16 00:00:03.000000+00:00"), BUILT));
}

#[test]
fn a_dump_older_than_the_index_baseline_is_left_where_it_lies() {
	assert!(!newer(&listen("2026-06-01 00:00:03.000000+00:00"), BUILT));
}

#[test]
fn a_dump_whose_name_says_nothing_is_still_offered() {
	assert!(newer(&listen("listen"), BUILT));
}

fn whole_index(name: &str) -> PathBuf {
	let dir = scratch::of("ensure", name);
	let into = dir.join(index::layout::USER_LISTEN);
	fs::create_dir_all(&into).unwrap();

	for part in [
		index::layout::RECORDING,
		index::layout::RECORDING_ARTIST,
		index::layout::RECORDING_LISTENER,
		index::layout::USER_STAT,
		index::layout::META,
	] {
		fs::write(dir.join(part), b"built").unwrap();
	}
	for bucket in 0..index::layout::BUCKET {
		fs::write(into.join(index::layout::shard(bucket)), b"built").unwrap();
	}

	dir
}

#[test]
fn an_index_holding_every_part_is_not_rebuilt_from_the_dump_it_was_built_from() {
	let dir = whole_index("whole");

	assert!(worth_rebuilding(&dir, &listen(BUILT), BUILT).is_none());
}

#[test]
fn an_index_predating_the_listener_count_counts_it_where_it_stands_rather_than_rebuild() {
	let dir = whole_index("uncounted");
	fs::remove_file(dir.join(index::layout::RECORDING_LISTENER)).unwrap();

	assert!(worth_rebuilding(&dir, &listen(BUILT), BUILT).is_none());
}

#[test]
fn an_index_predating_the_listener_stat_is_offered_the_dump_it_was_built_from() {
	let dir = whole_index("unstated");
	fs::remove_file(dir.join(index::layout::USER_STAT)).unwrap();

	let reason = worth_rebuilding(&dir, &listen(BUILT), BUILT).unwrap_or_default();

	assert!(reason.contains("listener stat"), "{reason}");
}

#[test]
fn a_newer_dump_is_offered_to_an_index_holding_every_part() {
	let dir = whole_index("newer");

	let reason = worth_rebuilding(&dir, &listen("2026-08-16 00:00:03.000000+00:00"), BUILT)
		.unwrap_or_default();

	assert!(reason.contains(BUILT), "{reason}");
}

#[test]
fn the_dump_and_the_reason_to_rebuild_from_it_are_said_before_asking() {
	let mut out = Vec::new();

	assert!(asked(&listen(BUILT), "newer than the index", &Accept, &mut out).unwrap());

	assert_eq!(
		said(&out),
		format!(
			"\nlisten dump {BUILT} unpacked, newer than the index, rebuilding replaces the index, \
			resets what it absorbed and may be long\n"
		)
	);
}

#[test]
fn what_the_person_answers_is_what_is_asked() {
	assert!(asked(&listen(BUILT), "why", &Accept, &mut Vec::new()).unwrap());
	assert!(!asked(&listen(BUILT), "why", &Refuse, &mut Vec::new()).unwrap());
}

#[test]
fn a_writer_refusing_the_reason_stops_the_question_from_being_asked() {
	let failure = asked(
		&listen(BUILT),
		"why",
		&Accept,
		&mut Refusing::to_say("listen dump"),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say listen dump");
}

#[test]
fn a_rebuilt_index_is_dated_by_the_clock_and_its_dump_is_released() {
	let dir = scratch::of("rebuild", "released");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let dump = whole(&dir);
	let scripted = Scripted::new("rebuild_released", Vec::new());
	let mut out = Vec::new();

	rebuilt(
		&index,
		&dump,
		&declaration(),
		None,
		&scripted.source(),
		&mut out,
	)
	.unwrap();

	let meta = index::meta::read(&index).unwrap();
	assert_eq!(meta.built, INDEX_BUILT_ON);
	assert_eq!(meta.dump, DUMP);
	assert!(!dump.dir.exists());
	let said = said(&out);
	assert!(said.contains("index built\n"), "{said}");
	assert!(said.contains("index built, releasing its "), "{said}");
}

#[test]
fn a_rebuilt_index_keeps_its_dump_when_asked_to() {
	let dir = scratch::of("rebuild", "kept");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let dump = whole(&dir);
	let scripted = Scripted::new("rebuild_kept", Vec::new());
	let mut out = Vec::new();

	rebuilt(
		&index,
		&dump,
		&declaration(),
		None,
		&scripted.kept(),
		&mut out,
	)
	.unwrap();

	assert!(dump.dir.is_dir());
	assert!(
		said(&out).contains(&format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			dump.dir.display()
		)),
		"{}",
		said(&out)
	);
}

#[test]
fn a_dump_that_cannot_be_built_is_left_where_it_lies() {
	let dir = scratch::of("rebuild", "unbuilt");
	let index = dir.join("index");
	fs::create_dir_all(&index).unwrap();
	let dump = whole(&dir);
	fs::remove_file(dump.dir.join("0.parquet")).unwrap();
	let scripted = Scripted::new("rebuild_unbuilt", Vec::new());
	let mut out = Vec::new();

	let failure = rebuilt(
		&index,
		&dump,
		&declaration(),
		None,
		&scripted.source(),
		&mut out,
	)
	.unwrap_err();

	assert!(
		failure.to_string().contains("no parquet shard"),
		"{failure}"
	);
	assert!(dump.dir.is_dir());
	assert!(!said(&out).contains("releasing"));
}

fn named_listener(scripted: &Scripted) {
	fs::write(scripted.cache().join("username"), format!("{NAME}\n")).unwrap();
}

#[test]
fn a_cache_that_knows_no_username_names_no_listener() {
	let scripted = Scripted::new("rebuild_nameless", Vec::new());
	let mut out = Vec::new();

	let found = named(&scripted.source(), &mut out).unwrap();

	assert_eq!(found, None);
	assert_eq!(scripted.script().calls(), Vec::new());
	assert_eq!(said(&out), "");
}

#[test]
fn a_username_the_cache_already_looked_up_names_the_listener_it_found() {
	let scripted = Scripted::new("rebuild_known", Vec::new());
	named_listener(&scripted);
	known(scripted.cache(), NAME, LISTENER);

	let found = named(&scripted.source(), &mut Vec::new()).unwrap();

	assert_eq!(found, Some(LISTENER));
	assert_eq!(scripted.script().calls(), Vec::new());
}

#[test]
fn a_username_that_cannot_be_looked_up_is_said_and_names_no_listener() {
	let scripted = Scripted::new("rebuild_unlooked", Vec::new());
	named_listener(&scripted);
	let mut out = Vec::new();

	let found = named(&scripted.source(), &mut out).unwrap();

	assert_eq!(found, None);
	let said = said(&out);
	assert!(
		said.contains(&format!(
			"cannot look {NAME} up, the listener the declaration singles out is used instead"
		)),
		"{said}"
	);
}

#[test]
fn a_username_the_cache_cannot_read_stops_the_naming() {
	let scripted = Scripted::new("rebuild_unreadable_name", Vec::new());
	fs::create_dir_all(scripted.cache().join("username")).unwrap();

	let failure = named(&scripted.source(), &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!(
			"cannot read {}",
			scripted.cache().join("username").display()
		)
	);
}

#[test]
fn a_listener_the_cache_cannot_read_stops_the_naming() {
	let scripted = Scripted::new("rebuild_unreadable_listener", Vec::new());
	named_listener(&scripted);
	let listener = scripted
		.cache()
		.join("listener")
		.join(format!("{NAME}.json"));
	fs::create_dir_all(&listener).unwrap();

	let failure = named(&scripted.source(), &mut Vec::new()).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot read {}", listener.display())
	);
}

fn laid_out(scripted: &Scripted) -> PathBuf {
	let dir = index::dir(scripted.cache());
	complete(&dir);

	dir
}

#[test]
fn an_index_never_scanned_is_built_from_the_dump_already_unpacked() {
	let scripted = Scripted::new("rebuild_unscanned", Vec::new());
	unpacked_in(scripted.cache(), DUMP);
	let dir = index::dir(scripted.cache());

	let listen = to_build_from(&dir, &scripted.source(), &mut Vec::new(), &Refuse)
		.unwrap()
		.unwrap();

	assert_eq!(listen.name, DUMP);
	assert_eq!(listen.dir, scripted.cache().join("dump").join("listen"));
	assert_eq!(scripted.script().calls(), Vec::new());
}

#[test]
fn an_index_never_scanned_fetches_the_dump_when_none_is_unpacked() {
	let scripted = Scripted::new(
		"rebuild_fetched",
		[
			vec![published_reply(&[full_dump::NEWER])],
			fetch_reply_list(),
		]
		.concat(),
	);
	full_dump::planted(scripted.cache(), full_dump::NEWER_STAMP);
	let mut out = Vec::new();

	let listen = to_build_from(
		&index::dir(scripted.cache()),
		&scripted.source(),
		&mut out,
		&Accept,
	)
	.unwrap()
	.unwrap();

	assert_eq!(listen.name, full_dump::NEWER_STAMP);
	assert!(said(&out).contains("no index yet, the whole dump is read once to build one"));
}

#[test]
fn an_index_never_scanned_cannot_be_built_when_no_dump_can_be_fetched() {
	let scripted = Scripted::new("rebuild_unfetched", Vec::new());

	let failure = to_build_from(
		&index::dir(scripted.cache()),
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
fn a_scanned_index_with_no_dump_unpacked_is_left_as_it_is() {
	let scripted = Scripted::new("rebuild_nodump", Vec::new());
	let dir = laid_out(&scripted);

	let listen = to_build_from(&dir, &scripted.source(), &mut Vec::new(), &Refuse).unwrap();

	assert!(listen.is_none());
}

#[test]
fn a_scanned_index_is_left_as_it_is_when_the_dump_unpacked_is_the_one_it_was_built_from() {
	let scripted = Scripted::new("rebuild_same", Vec::new());
	let dir = laid_out(&scripted);
	unpacked_in(scripted.cache(), BUILT_FROM);

	let listen = to_build_from(&dir, &scripted.source(), &mut Vec::new(), &Refuse).unwrap();

	assert!(listen.is_none());
}

#[test]
fn a_newer_dump_unpacked_is_rebuilt_from_when_the_person_agrees() {
	let scripted = Scripted::new("rebuild_agreed", Vec::new());
	let dir = laid_out(&scripted);
	unpacked_in(scripted.cache(), NEWER_DUMP);
	let mut out = Vec::new();

	let listen = to_build_from(&dir, &scripted.source(), &mut out, &Accept)
		.unwrap()
		.unwrap();

	assert_eq!(listen.name, NEWER_DUMP);
	let said = said(&out);
	assert!(
		said.contains(&format!("newer than the index built from {BUILT_FROM}")),
		"{said}"
	);
}

#[test]
fn a_newer_dump_unpacked_is_left_alone_when_the_person_declines() {
	let scripted = Scripted::new("rebuild_declined", Vec::new());
	let dir = laid_out(&scripted);
	unpacked_in(scripted.cache(), NEWER_DUMP);

	let listen = to_build_from(&dir, &scripted.source(), &mut Vec::new(), &Refuse).unwrap();

	assert!(listen.is_none());
}

#[test]
fn a_question_nobody_can_answer_stops_the_rebuild() {
	let scripted = Scripted::new("rebuild_unanswered", Vec::new());
	let dir = laid_out(&scripted);
	unpacked_in(scripted.cache(), NEWER_DUMP);

	let failure = to_build_from(&dir, &scripted.source(), &mut Vec::new(), &Unable).unwrap_err();

	assert_eq!(failure.to_string(), "no terminal to ask on");
}

#[test]
fn a_scanned_index_whose_meta_cannot_be_read_stops_the_rebuild() {
	let scripted = Scripted::new("rebuild_unmeta", Vec::new());
	let dir = laid_out(&scripted);
	unpacked_in(scripted.cache(), NEWER_DUMP);
	fs::write(dir.join(index::layout::META), b"not json").unwrap();

	let failure = to_build_from(&dir, &scripted.source(), &mut Vec::new(), &Accept).unwrap_err();

	assert!(failure.to_string().contains("cannot read"), "{failure}");
}

#[test]
fn a_dump_root_the_cache_cannot_hold_stops_the_rebuild() {
	let scripted = Scripted::new("rebuild_unrooted", Vec::new());
	let dir = laid_out(&scripted);
	fs::write(scripted.cache().join("dump"), b"in the way").unwrap();

	let failure = to_build_from(&dir, &scripted.source(), &mut Vec::new(), &Accept).unwrap_err();

	assert_eq!(
		failure.to_string(),
		format!("cannot create {}", scripted.cache().join("dump").display())
	);
}
