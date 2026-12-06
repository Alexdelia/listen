use listen_agent::test_support::Server;
use listen_process::test_support::Script;

use crate::{
	dump::{
		listener::test_support::{LINE, REACH, archive_of, lines, listed},
		named,
	},
	test_support::{agent::agent, clock::fixed},
};

#[test]
fn a_name_is_looked_up_through_the_runner_clock_and_base_it_is_given() {
	let server = Server::answering(200, &archive_of(&[("dump/a.listens", &lines(&[LINE]))]))
		.expect("a loopback port");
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
}
