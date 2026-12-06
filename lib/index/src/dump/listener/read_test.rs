use listen_agent::test_support::Server;

use crate::{
	dump::rsync,
	test_support::{agent::agent, clock::fixed},
};

use super::{
	published::{Published, published_of},
	read::read,
	test_support::{ARCHIVE, DIR, LINE, OTHER, archive_of, cut_short, lines, many, truncated},
};

const OPEN: &str = "dump/2026/08/23.listens";

fn served(server: &Server, size: u64) -> Published {
	published_of(
		&rsync::Entry {
			name: format!("{DIR}/{ARCHIVE}"),
			size,
		},
		server.origin(),
	)
	.unwrap()
}

fn answering(status: u16, body: &[u8]) -> Server {
	Server::answering(status, body).expect("a loopback port")
}

#[test]
fn a_name_is_read_out_of_the_listens_dump_over_http() {
	let body = archive_of(&[(OPEN, &lines(&[OTHER, LINE]))]);
	let server = answering(200, &body);

	let id = read(
		&fixed(),
		&agent(),
		&served(&server, u64::try_from(body.len()).unwrap()),
		"Alexdelia",
	)
	.unwrap();

	assert_eq!(id, Some(35598));
	assert_eq!(
		server.path_list(),
		[format!("/listenbrainz/incremental/{DIR}/{ARCHIVE}")]
	);
}

#[test]
fn a_name_the_dump_never_heard_of_is_named_by_nothing() {
	let body = archive_of(&[(OPEN, &lines(&[OTHER]))]);
	let server = answering(200, &body);

	let id = read(&fixed(), &agent(), &served(&server, 1), "Alexdelia").unwrap();

	assert_eq!(id, None);
}

#[test]
fn a_dump_the_server_does_not_have_is_unreachable() {
	let server = answering(404, b"missing");

	let error = read(&fixed(), &agent(), &served(&server, 1), "Alexdelia")
		.err()
		.unwrap();

	assert!(
		error.to_string().starts_with(&format!(
			"failed to fetch {}/listenbrainz/incremental/{DIR}/{ARCHIVE}",
			server.origin()
		)),
		"{error}"
	);
}

#[test]
fn a_dump_the_server_fails_to_serve_is_unreachable() {
	let server = answering(500, b"broken");

	let error = read(&fixed(), &agent(), &served(&server, 1), "Alexdelia")
		.err()
		.unwrap();

	assert!(
		error.to_string().starts_with(&format!(
			"failed to fetch {}/listenbrainz/incremental/{DIR}/{ARCHIVE}",
			server.origin()
		)),
		"{error}"
	);
}

#[test]
fn a_body_that_is_no_zstd_archive_is_an_error() {
	let server = answering(200, b"<html>a captive portal</html>");

	drop(read(&fixed(), &agent(), &served(&server, 1), "Alexdelia").unwrap_err());
}

#[test]
fn a_body_cut_short_is_an_error() {
	let server = answering(
		200,
		&truncated(&[(OPEN, &lines(&[OTHER, OTHER, OTHER, OTHER]))], 512 + 100),
	);

	drop(read(&fixed(), &agent(), &served(&server, 1), "Alexdelia").unwrap_err());
}

#[test]
fn a_body_whose_stream_is_cut_inside_a_file_is_an_error() {
	let server = answering(200, &cut_short(&[(OPEN, &many())]));

	drop(read(&fixed(), &agent(), &served(&server, 1), "nobody").unwrap_err());
}
