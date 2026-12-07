use std::{fs, path::Path};

use listen_agent::test_support::Server;
use listen_process::test_support::Script;

use crate::{
	listener::{
		cache::{Named, read, write},
		lookup::of,
		test_support::{ID, NAME, REACH, archived, line, listed},
	},
	test_support::{
		agent::agent,
		clock::fixed,
		refusing::Refusing,
		reply::{failed, printed},
		said::said,
		scratch,
	},
};

const OVER: &str = "http://listens.test";

fn named(cache: &Path) -> Named {
	read(cache, NAME).unwrap().unwrap()
}

#[test]
fn a_name_already_cached_with_its_number_is_never_looked_up_again() {
	let cache = scratch::of("lookup", "cached");
	write(
		&cache,
		NAME,
		&Named {
			id: Some(ID),
			reach: Some(REACH),
		},
	)
	.unwrap();
	let script = Script::new(Vec::new());
	let mut err = Vec::new();

	let found = of(&script, &fixed(), &agent(), &mut err, OVER, &cache, NAME).unwrap();

	assert_eq!(found, Some(ID));
	assert_eq!(script.calls(), Vec::new());
	assert_eq!(said(&err), "");
}

#[test]
fn a_name_found_in_the_latest_dump_is_cached_and_told() {
	let cache = scratch::of("lookup", "found");
	let server = Server::answering(200, &archived(&line(ID, NAME))).unwrap();
	let script = Script::new(vec![listed(1 << 20)]);
	let mut err = Vec::new();

	let found = of(
		&script,
		&fixed(),
		&agent(),
		&mut err,
		server.origin(),
		&cache,
		NAME,
	)
	.unwrap();

	assert_eq!(found, Some(ID));
	assert_eq!(named(&cache).id, Some(ID));
	assert_eq!(named(&cache).reach, Some(REACH));
	assert_eq!(server.path_list().len(), 1);
	let said = said(&err);
	assert!(said.starts_with("looking Alexdelia up in the listens dump"));
	assert!(said.ends_with("Alexdelia listens as 35598\n"), "{said}");
}

#[test]
fn a_name_the_latest_dump_never_heard_of_is_cached_with_what_was_read() {
	let cache = scratch::of("lookup", "unheard");
	let server = Server::answering(200, &archived(&line(1, "someone"))).unwrap();
	let script = Script::new(vec![listed(1 << 20)]);
	let mut err = Vec::new();

	let found = of(
		&script,
		&fixed(),
		&agent(),
		&mut err,
		server.origin(),
		&cache,
		NAME,
	)
	.unwrap();

	assert_eq!(found, None);
	assert_eq!(named(&cache).id, None);
	assert_eq!(named(&cache).reach, Some(REACH));
	assert!(said(&err).ends_with(
		"nothing was listened to under Alexdelia over the dump that was read, \
		the listener the declaration singles out is used instead\n"
	));
}

#[test]
fn a_dump_already_read_for_a_name_is_not_read_again() {
	let cache = scratch::of("lookup", "read");
	write(
		&cache,
		NAME,
		&Named {
			id: None,
			reach: Some(REACH),
		},
	)
	.unwrap();
	let server = Server::answering(200, &archived(&line(ID, NAME))).unwrap();
	let script = Script::new(vec![listed(1 << 20)]);
	let mut err = Vec::new();

	let found = of(
		&script,
		&fixed(),
		&agent(),
		&mut err,
		server.origin(),
		&cache,
		NAME,
	)
	.unwrap();

	assert_eq!(found, None);
	assert_eq!(named(&cache).reach, Some(REACH));
	assert_eq!(server.path_list(), Vec::<String>::new());
	assert!(said(&err).ends_with(
		"no listens dump has been published since the one Alexdelia was already looked for in, \
		the listener the declaration singles out is used instead\n"
	));
}

#[test]
fn a_name_that_cannot_be_looked_up_goes_on_without_a_number_and_is_not_cached() {
	let cache = scratch::of("lookup", "unreachable");
	let script = Script::new(vec![failed(23, "no such module\n")]);
	let mut err = Vec::new();

	let found = of(&script, &fixed(), &agent(), &mut err, OVER, &cache, NAME).unwrap();

	assert_eq!(found, None);
	assert!(read(&cache, NAME).unwrap().is_none());
	let said = said(&err);
	assert!(
		said.contains(
			"cannot look Alexdelia up, the listener the declaration singles out is used instead\n"
		),
		"{said}"
	);
	assert!(said.contains("rsync could not list"), "{said}");
}

#[test]
fn a_cache_entry_that_cannot_be_read_stops_the_lookup() {
	let cache = scratch::of("lookup", "unreadable");
	let path = cache.join("listener").join("Alexdelia.json");
	fs::create_dir_all(&path).unwrap();

	let error = of(
		&Script::new(Vec::new()),
		&fixed(),
		&agent(),
		&mut Vec::new(),
		OVER,
		&cache,
		NAME,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), format!("cannot read {}", path.display()));
}

#[test]
fn a_lookup_the_writer_refuses_to_announce_stops_before_asking() {
	let cache = scratch::of("lookup", "refused_looking");
	let script = Script::new(Vec::new());

	let error = of(
		&script,
		&fixed(),
		&agent(),
		&mut Refusing::to_say("looking"),
		OVER,
		&cache,
		NAME,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused to say looking");
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_failed_lookup_the_writer_refuses_to_report_is_an_error() {
	let cache = scratch::of("lookup", "refused_nameless");
	let script = Script::new(vec![failed(23, "no such module\n")]);

	let error = of(
		&script,
		&fixed(),
		&agent(),
		&mut Refusing::to_say("cannot look"),
		OVER,
		&cache,
		NAME,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused to say cannot look");
	assert_eq!(script.calls().len(), 1);
}

#[test]
fn a_name_that_cannot_be_cached_stops_the_lookup() {
	let cache = scratch::of("lookup", "uncacheable");
	fs::write(cache.join("listener"), "a file").unwrap();
	let script = Script::new(vec![printed("")]);

	let error = of(
		&script,
		&fixed(),
		&agent(),
		&mut Vec::new(),
		OVER,
		&cache,
		NAME,
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", cache.join("listener").display())
	);
}

#[test]
fn a_name_found_that_the_writer_refuses_to_tell_is_an_error() {
	let cache = scratch::of("lookup", "refused_told");
	let server = Server::answering(200, &archived(&line(ID, NAME))).unwrap();
	let script = Script::new(vec![listed(1 << 20)]);

	let error = of(
		&script,
		&fixed(),
		&agent(),
		&mut Refusing::to_say("listens as"),
		server.origin(),
		&cache,
		NAME,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused to say listens as");
	assert_eq!(named(&cache).id, Some(ID));
}
