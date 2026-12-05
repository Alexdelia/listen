use async_std::{channel, task::block_on};
use miette::miette;

use crate::sync::channel::{Action, report};

#[test]
fn a_status_reaches_the_receiver() {
	let (tx, rx) = channel::unbounded();

	block_on(report(&tx, Action::RemoveFile, Ok(())));

	let status = rx.try_recv().expect("a status was sent");
	assert!(matches!(status.action, Action::RemoveFile));
	status.status.expect("the status is a success");
}

#[test]
fn a_closed_receiver_is_not_a_panic() {
	let (tx, rx) = channel::unbounded();
	drop(rx);

	block_on(report(&tx, Action::RemoveFile, Err(miette!("lost"))));

	assert!(tx.is_closed());
}
