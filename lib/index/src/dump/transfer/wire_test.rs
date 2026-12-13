use std::time::SystemTime;

use listen_agent::test_support::{Answer, Server};
use listen_clock::test_support::Manual;

use crate::test_support::agent::status_kept;

use super::{
	limit::Limit,
	test_support::body,
	wire::{self, ATTEMPT_MAX, Wire},
};

fn clock() -> Manual {
	Manual::at(SystemTime::UNIX_EPOCH)
}

#[test]
fn a_ranged_request_answers_with_its_slice() {
	let full = body();
	let server = Server::ranged(&full).expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());

	let got = wire::pulled(&wire, &clock(), &url, &(3..7)).unwrap();

	assert_eq!(got, full[3..7]);
	assert_eq!(server.received("range"), ["bytes=3-6"]);
}

#[test]
fn a_slow_answer_is_waited_out_and_asked_again() {
	let full = body();
	let server = Server::in_turn(vec![
		Answer::new(503, b""),
		Answer::new(503, b""),
		Answer::new(206, &full[3..7]).header("content-range", "bytes 3-6/25"),
	])
	.expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());
	let clock = clock();

	let got = wire::pulled(&wire, &clock, &url, &(3..7)).unwrap();

	assert_eq!(got, full[3..7]);
	assert_eq!(clock.slept().len(), 2);
}

#[test]
fn a_short_answer_is_asked_again() {
	let full = body();
	let server = Server::in_turn(vec![
		Answer::new(206, &full[3..4]).header("content-range", "bytes 3-6/25"),
		Answer::new(206, &full[3..7]).header("content-range", "bytes 3-6/25"),
	])
	.expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());

	assert_eq!(
		wire::pulled(&wire, &clock(), &url, &(3..7)).unwrap(),
		full[3..7]
	);
}

#[test]
fn a_whole_file_answer_is_refused() {
	let full = body();
	let server = Server::answering(200, &full).expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());

	let error = wire::pulled(&wire, &clock(), &url, &(0..4)).unwrap_err();

	assert!(
		format!("{error:?}").contains("answered the whole file to a ranged request"),
		"{error:?}"
	);
}

#[test]
fn a_missing_archive_is_refused_by_its_status() {
	let server = Server::answering(404, b"").expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());

	let error = wire::pulled(&wire, &clock(), &url, &(0..4)).unwrap_err();

	assert!(format!("{error:?}").contains("answered 404"), "{error:?}");
}

#[test]
fn a_range_that_starts_elsewhere_is_refused() {
	let full = body();
	let server = Server::in_turn(vec![
		Answer::new(206, &full[4..8]).header("content-range", "bytes 4-7/25"),
	])
	.expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());

	let error = wire::pulled(&wire, &clock(), &url, &(0..4)).unwrap_err();

	assert!(
		format!("{error:?}").contains("answered a range starting at 4"),
		"{error:?}"
	);
}

#[test]
fn a_size_that_changed_under_the_transfer_is_refused() {
	let full = body();
	let server = Server::in_turn(vec![
		Answer::new(206, &full[0..4]).header("content-range", "bytes 0-3/26"),
	])
	.expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());

	let error = wire::pulled(&wire, &clock(), &url, &(0..4)).unwrap_err();

	assert!(
		format!("{error:?}").contains("no longer holds 25 bytes"),
		"{error:?}"
	);
}

#[test]
fn an_archive_that_keeps_failing_gives_up_with_where_it_stopped() {
	let server = Server::answering(503, b"").expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());

	let error = wire::pulled(&wire, &clock(), &url, &(0..4)).unwrap_err();

	assert!(
		format!("{error:?}").contains("the transfer resumes where it stopped"),
		"{error:?}"
	);
	assert_eq!(server.path_list().len(), ATTEMPT_MAX);
}

#[test]
fn a_partial_answer_without_a_content_range_is_refused() {
	let server = Server::answering(206, b"abcd").expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());

	let error = wire::pulled(&wire, &clock(), &url, &(0..4)).unwrap_err();

	assert!(
		format!("{error:?}").contains("without a usable Content-Range"),
		"{error:?}"
	);
	assert_eq!(server.path_list().len(), 1);
}

#[test]
fn a_range_the_server_cannot_satisfy_is_refused_by_its_status() {
	let server = Server::answering(416, b"").expect("a loopback port");
	let agent = status_kept();
	let limit = Limit::with(6);
	let wire = Wire {
		agent: &agent,
		limit: &limit,
		size: 25,
	};
	let url = format!("{}/a.tar", server.origin());

	let error = wire::pulled(&wire, &clock(), &url, &(0..4)).unwrap_err();

	assert!(format!("{error:?}").contains("answered 416"), "{error:?}");
	assert_eq!(server.path_list().len(), 1);
}
