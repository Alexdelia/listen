use async_std::channel::{self, Receiver};
use indicatif::ProgressDrawTarget;
use miette::miette;

use crate::{
	sync::{
		channel::{Action, Status},
		progress::{Count, render},
	},
	world::test_support::{Refusing, RefusingOn},
};

fn closed_after(status_list: Vec<Status>) -> Receiver<Status> {
	let (tx, rx) = channel::unbounded();
	for status in status_list {
		tx.send_blocking(status).unwrap();
	}

	rx
}

fn failed(text: &str) -> Status {
	Status {
		action: Action::FetchMusicBrainz,
		status: Err(miette!("{text}")),
	}
}

fn done() -> Status {
	Status {
		action: Action::AddGain,
		status: Ok(()),
	}
}

#[test]
fn nothing_is_said_when_every_step_succeeds() {
	let mut err = Vec::new();

	render(
		Count::default(),
		&closed_after(vec![done(), done()]),
		ProgressDrawTarget::hidden(),
		&mut err,
	)
	.unwrap();

	assert_eq!(String::from_utf8(err).unwrap(), "");
}

#[test]
fn an_error_is_said_as_it_comes_then_listed_after_every_bar() {
	let mut err = Vec::new();

	render(
		Count::default(),
		&closed_after(vec![failed("first"), done(), failed("second")]),
		ProgressDrawTarget::hidden(),
		&mut err,
	)
	.unwrap();

	let first = format!("{:?}", miette!("first"));
	let second = format!("{:?}", miette!("second"));
	assert_eq!(
		String::from_utf8(err).unwrap(),
		format!("{first}\n\n{second}\n\n\n\nerrors:\n\n{first}\n{second}\n\n\n\n")
	);
}

#[test]
fn an_error_that_cannot_be_said_stops_the_render() {
	assert!(
		render(
			Count::default(),
			&closed_after(vec![failed("first")]),
			ProgressDrawTarget::hidden(),
			&mut Refusing,
		)
		.is_err()
	);
}

#[test]
fn an_error_list_that_cannot_be_said_stops_the_render() {
	assert!(
		render(
			Count::default(),
			&closed_after(vec![failed("first")]),
			ProgressDrawTarget::hidden(),
			&mut RefusingOn("errors"),
		)
		.is_err()
	);
}
