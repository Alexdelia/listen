use std::{fs, path::PathBuf, time::SystemTime};

use indicatif::ProgressBar;
use listen_agent::test_support::{Answer, Server};
use listen_clock::test_support::Manual;

use crate::test_support::{agent::status_kept, scratch};

use super::{
	Adopt,
	fetch::{Fetch, fetch},
	limit::{Limit, cap_of},
	part::of,
	plan::{Shape, split},
	state::{self, State},
	test_support::{SMALL, body},
};

struct Kit {
	adopt: Adopt,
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
				adopt: self.adopt,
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
			adopt: Adopt::Allowed,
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
fn a_part_shorter_than_the_state_holds_resumes_from_what_it_has() {
	let kit = Kit::new("short_of_state");
	let part_list = of(&kit.archive, &split(25, SMALL));
	let mut state = State::new(&kit.url, 25, SMALL);
	state.part_list[0].synced = 6;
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
fn a_partial_archive_left_at_the_destination_is_taken_as_the_first_part() {
	let kit = Kit::new("adopt_leftover");
	fs::write(&kit.archive, &kit.body[..5]).unwrap();

	kit.fetched().unwrap();

	assert_eq!(fs::read(&kit.archive).unwrap(), kit.body);
	assert!(
		kit.server
			.received("range")
			.contains(&"bytes=5-7".to_owned())
	);
	assert!(
		!kit.server
			.received("range")
			.contains(&"bytes=0-2".to_owned())
	);
}

#[test]
fn an_archive_that_is_not_the_one_asked_for_is_never_adopted() {
	let mut kit = Kit::new("no_adopt");
	kit.adopt = Adopt::Refused;
	fs::write(&kit.archive, b"xxxxx").unwrap();

	kit.fetched().unwrap();

	assert_eq!(fs::read(&kit.archive).unwrap(), kit.body);
	assert!(
		kit.server
			.received("range")
			.contains(&"bytes=0-2".to_owned())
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
fn a_complete_archive_still_advances_a_bar_that_already_holds_earlier_archives() {
	let mut kit = Kit::new("complete_bar");
	fs::write(&kit.archive, &kit.body).unwrap();
	kit.server = Server::answering(500, b"").expect("a loopback port");
	kit.bar = ProgressBar::new(50);
	kit.bar.set_position(10);

	kit.fetched().unwrap();

	assert_eq!(kit.bar.position(), 35);
}

#[test]
fn a_resumed_archive_advances_a_bar_that_already_holds_earlier_archives() {
	let mut kit = Kit::new("resumed_bar");
	let part_list = of(&kit.archive, &split(25, SMALL));
	let mut state = State::new(&kit.url, 25, SMALL);
	state.part_list[0].synced = 4;
	fs::write(&part_list[0].path, &kit.body[..4]).unwrap();
	state::save(&state::path(&kit.archive), &state).unwrap();
	kit.bar = ProgressBar::new(50);
	kit.bar.set_position(10);

	kit.fetched().unwrap();

	assert_eq!(kit.bar.position(), 35);
}

#[test]
fn a_published_size_that_changed_drops_the_parts_it_took() {
	let mut kit = Kit::new("changed");
	kit.server = Server::serving(Box::new(|_request| {
		Answer::new(206, b"").header("content-range", "bytes 0-0/26")
	}))
	.expect("a loopback port");
	kit.url = format!("{}/a.tar", kit.server.origin());

	let error = kit.fetched().unwrap_err();

	assert!(
		format!("{error:?}").contains("no longer holds 25 bytes"),
		"{error:?}"
	);
	assert!(kit.parts().iter().all(|part| !part.exists()));
	assert!(!state::path(&kit.archive).exists());
}

#[test]
fn a_part_checkpoints_the_length_it_holds_and_resumes_from_it() {
	let mut kit = Kit::new("checkpoint_resume");
	let span_list = split(25, SMALL);
	let mut answered = vec![0_usize; span_list.len()];
	let span_list_served = span_list.clone();
	let body = kit.body.clone();

	kit.server = Server::serving(Box::new(move |request| {
		let started = request
			.headers()
			.iter()
			.find(|header| header.field.to_string().eq_ignore_ascii_case("range"))
			.and_then(|header| header.value.as_str().strip_prefix("bytes="))
			.and_then(|value| value.split_once('-'))
			.and_then(|(from, _to)| from.parse::<u64>().ok());

		match started.and_then(|start| {
			span_list_served
				.iter()
				.position(|span| span.contains(&start))
				.map(|index| (start, index))
		}) {
			Some((start, index)) if answered[index] < 2 => {
				answered[index] = answered[index].saturating_add(1);
				let from = usize::try_from(start).unwrap();

				Answer::new(206, &body[from..from.saturating_add(3)]).header(
					"content-range",
					&format!("bytes {start}-{}/25", start.saturating_add(2)),
				)
			}
			_ => Answer::new(500, b""),
		}
	}))
	.expect("a loopback port");
	kit.url = format!("{}/a.tar", kit.server.origin());

	let error = kit.fetched().unwrap_err();

	assert!(
		error.to_string().contains("did not answer in full"),
		"{error}"
	);
	let saved = state::load(&state::path(&kit.archive)).unwrap().unwrap();
	let part_list = of(&kit.archive, &span_list);

	for (saved_part, part) in saved.part_list.iter().zip(&part_list) {
		assert_eq!(part.len(), 6);
		assert_eq!(saved_part.synced, part.len());
	}

	let whole = kit.body.clone();
	kit.server = Server::ranged(&whole).expect("a loopback port");
	kit.url = format!("{}/a.tar", kit.server.origin());

	kit.fetched().unwrap();

	assert_eq!(fs::read(&kit.archive).unwrap(), kit.body);
	assert!(part_list.iter().all(|part| !part.path.exists()));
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
fn two_slow_answers_lower_the_cap() {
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
			adopt: Adopt::Allowed,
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
