use miette::miette;

use crate::{
	dump::{Pending, listed},
	test_support::{refusing::Refusing, said::said},
};

const KEEPING: &str = "what stands as it stands";

fn read(pending: miette::Result<Vec<Pending>>) -> Option<Vec<Pending>> {
	listed(&mut Vec::new(), pending, KEEPING).unwrap()
}

#[test]
fn nothing_published_can_be_read_leaves_what_stands_where_it_is() {
	assert!(read(Err(miette!("rsync is not here"))).is_none());
}

#[test]
fn what_is_published_is_read_as_it_comes() {
	assert!(read(Ok(Vec::new())).is_some_and(|pending| pending.is_empty()));
}

#[test]
fn what_could_not_be_read_is_said_with_what_is_kept() {
	let mut err = Vec::new();

	let kept = listed::<()>(&mut err, Err(miette!("rsync is not here")), KEEPING).unwrap();

	assert!(kept.is_none());
	let text = said(&err);
	assert!(
		text.starts_with("cannot read what is published, keeping what stands as it stands\n"),
		"{text}"
	);
	assert!(text.contains("rsync is not here"), "{text}");
}

#[test]
fn what_is_read_is_not_said() {
	let mut err = Vec::new();

	let read = listed(&mut err, Ok(()), KEEPING).unwrap();

	assert!(read.is_some());
	assert_eq!(said(&err), "");
}

#[test]
fn what_could_not_be_read_and_cannot_be_said_fails_the_run() {
	let mut err = Refusing::to_say("cannot read");

	let error = listed::<()>(&mut err, Err(miette!("rsync is not here")), KEEPING).unwrap_err();

	assert_eq!(error.to_string(), "refused to say cannot read");
}
