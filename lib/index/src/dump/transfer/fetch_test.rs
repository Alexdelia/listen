use std::{fs, path::PathBuf, time::SystemTime};

use indicatif::ProgressBar;
use listen_agent::test_support::{Answer, Server};
use listen_clock::test_support::Manual;

use crate::test_support::{agent::status_kept, scratch};

use super::{
	fetch::{Fetch, fetch},
	limit::{Limit, cap_of},
	part::of,
	plan::{Shape, split},
	state::{self, State},
	test_support::{SMALL, body},
};

struct Kit {
	archive: PathBuf,
	bar: ProgressBar,
	body: Vec<u8>,
	clock: Manual,
	limit: Limit,
	server: Server,
	url: String,
}

impl Kit {
	fn fetched(&self) -> miette::Result<()> {
		fetch(
			&Fetch {
				agent: &status_kept(),
				clock: &self.clock,
				into: &self.archive,
				limit: &self.limit,
				shape: SMALL,
				size: 25,
				url: &self.url,
			},
			&self.bar,
		)
	}

	fn new(name: &str) -> Self {
		let dir = scratch::of("transfer_fetch", name);
		let body = body();
		let server = Server::ranged(&body).expect("a loopback port");
		let url = format!("{}/a.tar", server.origin());

		Self {
			archive: dir.join("a.tar"),
			bar: ProgressBar::new(25),
			body,
			clock: Manual::at(SystemTime::UNIX_EPOCH),
			limit: Limit::with(6),
			server,
			url,
		}
	}

	fn parts(&self) -> Vec<PathBuf> {
		of(&self.archive, &split(25, SMALL))
			.into_iter()
			.map(|part| part.path)
			.collect()
	}
}

#[test]
fn a_published_file_is_downloaded_in_parts_and_joined() {
	let kit = Kit::new("joined");

	kit.fetched().unwrap();

	assert_eq!(fs::read(&kit.archive).unwrap(), kit.body);
	assert!(kit.parts().iter().all(|path| !path.exists()));
	assert!(!state::path(&kit.archive).exists());
	assert_eq!(kit.bar.position(), 25);
}

#[test]
fn a_part_resumes_at_the_length_the_state_holds() {
	let kit = Kit::new("resume");
	let part_list = of(&kit.archive, &split(25, SMALL));
	let mut state = State::new(&kit.url, 25, SMALL);
	state.part_list[0].synced = 4;
	fs::write(&part_list[0].path, &kit.body[..4]).unwrap();
	state::save(&state::path(&kit.archive), &state).unwrap();

	kit.fetched().unwrap();

	assert_eq!(fs::read(&kit.archive).unwrap(), kit.body);
	assert!(
		kit.server
			.received("range")
			.contains(&"bytes=4-6".to_owned())
	);
}

#[test]
fn a_part_longer_than_the_state_holds_is_cut_back() {
	let kit = Kit::new("cut_back");
	let part_list = of(&kit.archive, &split(25, SMALL));
	let mut state = State::new(&kit.url, 25, SMALL);
	state.part_list[0].synced = 2;
	fs::write(&part_list[0].path, &kit.body[..5]).unwrap();
	state::save(&state::path(&kit.archive), &state).unwrap();

	kit.fetched().unwrap();

	assert_eq!(fs::read(&kit.archive).unwrap(), kit.body);
	assert!(
		kit.server
			.received("range")
			.contains(&"bytes=2-4".to_owned())
	);
}

#[test]
fn a_complete_archive_is_not_downloaded_again() {
	let mut kit = Kit::new("complete");
	fs::write(&kit.archive, &kit.body).unwrap();
	kit.server = Server::answering(500, b"").expect("a loopback port");

	kit.fetched().unwrap();

	assert_eq!(fs::read(&kit.archive).unwrap(), kit.body);
	assert_eq!(kit.server.path_list(), Vec::<String>::new());
}

#[test]
fn a_state_for_another_size_starts_the_transfer_over() {
	let kit = Kit::new("another_size");
	let part_list = of(&kit.archive, &split(25, SMALL));
	fs::write(&part_list[0].path, b"stale").unwrap();
	state::save(&state::path(&kit.archive), &State::new(&kit.url, 26, SMALL)).unwrap();

	kit.fetched().unwrap();

	assert_eq!(fs::read(&kit.archive).unwrap(), kit.body);
}

#[test]
fn a_missing_archive_fails_with_its_status() {
	let mut kit = Kit::new("missing");
	kit.server = Server::answering(404, b"").expect("a loopback port");
	kit.url = format!("{}/a.tar", kit.server.origin());

	let error = kit.fetched().unwrap_err();

	assert!(format!("{error:?}").contains("answered 404"), "{error:?}");
}

#[test]
fn two_slow_answers_lower_the_cap_for_the_rest_of_the_run() {
	let full = body();
	let server = Server::in_turn(vec![
		Answer::new(503, b""),
		Answer::new(503, b""),
		Answer::new(206, &full[0..9]).header("content-range", "bytes 0-8/9"),
	])
	.expect("a loopback port");
	let dir = scratch::of("transfer_fetch", "slow");
	let archive = dir.join("a.tar");
	let url = format!("{}/a.tar", server.origin());
	let limit = Limit::with(6);
	let one = Shape {
		chunk: 9,
		part_max: 1,
		..SMALL
	};

	fetch(
		&Fetch {
			agent: &status_kept(),
			clock: &Manual::at(SystemTime::UNIX_EPOCH),
			into: &archive,
			limit: &limit,
			shape: one,
			size: 9,
			url: &url,
		},
		&ProgressBar::new(9),
	)
	.unwrap();

	assert_eq!(fs::read(&archive).unwrap(), full[..9]);
	assert_eq!(cap_of(&limit), 3);
}
