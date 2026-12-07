use listen_agent::test_support::Server;
use listen_process::test_support::Script;

use crate::test_support::{
	agent::agent,
	clock::fixed,
	reply::{failed, printed},
};

use super::{
	search::named,
	test_support::{DIR, LINE, OTHER, REACH, archive_of, lines, listed},
};

const OPEN: &str = "dump/2026/08/23.listens";

fn answering(file_list: &[(&str, &str)]) -> Server {
	Server::answering(200, &archive_of(file_list)).expect("a loopback port")
}

#[test]
fn a_name_is_found_in_the_latest_dump_and_that_dump_is_what_was_read() {
	let server = answering(&[(OPEN, &lines(&[OTHER, LINE]))]);
	let script = Script::new(vec![listed(1 << 20)]);

	let search = named(
		&script,
		&fixed(),
		&agent(),
		server.origin(),
		"Alexdelia",
		None,
	)
	.unwrap();

	assert_eq!(search.id, Some(35598));
	assert_eq!(search.reach, Some(REACH));
	assert_eq!(server.path_list().len(), 1);
}

#[test]
fn a_name_the_latest_dump_never_heard_of_still_remembers_what_was_read() {
	let server = answering(&[(OPEN, &lines(&[OTHER]))]);
	let script = Script::new(vec![listed(1 << 20)]);

	let search = named(
		&script,
		&fixed(),
		&agent(),
		server.origin(),
		"Alexdelia",
		None,
	)
	.unwrap();

	assert_eq!(search.id, None);
	assert_eq!(search.reach, Some(REACH));
}

#[test]
fn a_dump_already_read_is_not_fetched_again() {
	let server = answering(&[(OPEN, &lines(&[LINE]))]);
	let script = Script::new(vec![listed(1 << 20)]);

	let search = named(
		&script,
		&fixed(),
		&agent(),
		server.origin(),
		"Alexdelia",
		Some(REACH),
	)
	.unwrap();

	assert_eq!(search.id, None);
	assert_eq!(search.reach, Some(REACH));
	assert_eq!(server.path_list(), Vec::<String>::new());
}

#[test]
fn nothing_published_leaves_the_search_where_it_was() {
	let server = answering(&[]);
	let script = Script::new(vec![printed("")]);

	let search = named(
		&script,
		&fixed(),
		&agent(),
		server.origin(),
		"Alexdelia",
		Some(7),
	)
	.unwrap();

	assert_eq!(search.id, None);
	assert_eq!(search.reach, Some(7));
}

#[test]
fn a_dump_that_cannot_be_fetched_stops_the_search() {
	let server = Server::answering(404, b"missing").expect("a loopback port");
	let script = Script::new(vec![listed(1 << 20)]);

	let error = named(
		&script,
		&fixed(),
		&agent(),
		server.origin(),
		"Alexdelia",
		None,
	)
	.err()
	.unwrap();

	assert!(
		error.to_string().starts_with(&format!(
			"failed to fetch {}/listenbrainz/incremental/{DIR}/",
			server.origin()
		)),
		"{error}"
	);
}

#[test]
fn a_listing_rsync_refuses_stops_the_search() {
	let script = Script::new(vec![failed(23, "no such module\n")]);

	let error = named(
		&script,
		&fixed(),
		&agent(),
		"http://listens.test",
		"Alexdelia",
		None,
	)
	.err()
	.unwrap();

	assert!(
		error.to_string().starts_with("rsync could not list "),
		"{error}"
	);
}
