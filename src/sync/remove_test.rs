use std::fs;

use async_std::{channel, task::block_on};

use crate::{
	library::recording::path_in,
	sync::{channel::Action, remove::remove, test_support::source},
	test_support::Scratch,
};

#[test]
fn removes_each_recording_and_reports_it() {
	let scratch = Scratch::new("remove_each");
	let source_list = [source(1), source(2)];
	for planted in source_list {
		fs::write(path_in(scratch.path(), planted), b"mp3").expect("a recording is planted");
	}
	let (tx, rx) = channel::unbounded();

	block_on(remove(scratch.path(), &source_list, tx));

	for removed in source_list {
		assert!(!path_in(scratch.path(), removed).exists());
	}
	for _ in source_list {
		let status = rx.try_recv().expect("each removal is reported");
		assert!(matches!(status.action, Action::RemoveFile));
		status.status.expect("the removal succeeded");
	}
	assert_eq!(rx.len(), 0);
}

#[test]
fn a_missing_file_is_reported_as_an_error() {
	let scratch = Scratch::new("remove_missing");
	let (tx, rx) = channel::unbounded();

	block_on(remove(scratch.path(), &[source(3)], tx));

	let status = rx.try_recv().expect("the removal is reported");
	let error = status.status.expect_err("a missing file cannot be removed");
	assert_eq!(
		error.to_string(),
		format!(
			"cannot remove {}",
			path_in(scratch.path(), source(3)).display()
		)
	);
}
