use std::{
	fs, iter,
	path::{Path, PathBuf},
	sync::{Mutex, PoisonError},
};

use listen_process::test_support::Script;

use crate::{
	sync::{
		gain::{each, hidden_sibling, moved_over, ready, write},
		test_support::exited,
	},
	test_support::Scratch,
};

fn planted(scratch: &Scratch, name: &str) -> PathBuf {
	let path = scratch.path().join(name);
	fs::write(&path, b"mp3").expect("the recording is planted");

	path
}

fn argument(script: &Script) -> Vec<Vec<String>> {
	script
		.calls()
		.iter()
		.map(|call| {
			iter::once(call.program())
				.chain(call.argument_slice().iter().map(AsRef::as_ref))
				.map(|part| part.to_string_lossy().into_owned())
				.collect()
		})
		.collect()
}

#[test]
fn the_copy_rsgain_works_on_is_hidden_beside_the_recording() {
	assert_eq!(
		hidden_sibling(Path::new(
			"./output/recording/9ccc0dc3-f639-4525-8b5b-9fdbca7b3f05.mp3"
		))
		.unwrap(),
		Path::new("./output/recording/.9ccc0dc3-f639-4525-8b5b-9fdbca7b3f05.mp3")
	);
}

#[test]
fn a_path_naming_no_file_gets_no_gain() {
	let script = Script::new(vec![]);

	assert_eq!(
		write(&script, Path::new("/")).unwrap_err().to_string(),
		"/ names no file"
	);
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn ready_needs_the_program() {
	let present = Script::new(vec![exited(0, b"")]);
	let absent = Script::new(vec![]);

	ready(&present).expect("the program answers");
	let error = ready(&absent).expect_err("no program answers");

	assert_eq!(argument(&present), [["rsgain", "--version"]]);
	assert_eq!(
		error.to_string(),
		"cannot run rsgain\nno reply left for rsgain"
	);
}

#[test]
fn write_tags_a_hidden_copy_then_moves_it_over() {
	let scratch = Scratch::new("gain_write");
	let path = planted(&scratch, "song.mp3");
	let script = Script::new(vec![exited(0, b"")]);

	write(&script, &path).expect("the gain is written");

	let hidden = scratch.path().join(".song.mp3");
	assert_eq!(
		argument(&script),
		[[
			"rsgain",
			"custom",
			"--tagmode=i",
			"--loudness=-18",
			"--quiet",
			&hidden.to_string_lossy()
		]]
	);
	assert!(!hidden.exists());
	assert_eq!(fs::read(&path).expect("the recording stays"), b"mp3");
}

#[test]
fn a_failing_program_leaves_the_file_and_no_hidden_copy() {
	let scratch = Scratch::new("gain_failing");
	let path = planted(&scratch, "song.mp3");
	let script = Script::new(vec![exited(1, b"\x1b[31mbroken\x1b[0m\n")]);

	let error = write(&script, &path).expect_err("the program fails");

	let hidden = scratch.path().join(".song.mp3");
	assert_eq!(
		format!("{error:#}"),
		format!(
			"failed to write the replaygain of {}: rsgain failed on {}\nbroken",
			path.display(),
			hidden.display()
		)
	);
	assert!(!hidden.exists());
	assert_eq!(fs::read(&path).expect("the recording stays"), b"mp3");
}

#[test]
fn a_program_that_cannot_run_leaves_no_hidden_copy() {
	let scratch = Scratch::new("gain_unrun");
	let path = planted(&scratch, "song.mp3");

	let error = write(&Script::new(vec![]), &path).expect_err("nothing runs");

	assert_eq!(
		format!("{error:#}"),
		format!(
			"failed to write the replaygain of {}: failed to execute rsgain: no reply left for rsgain",
			path.display()
		)
	);
	assert!(!scratch.path().join(".song.mp3").exists());
}

#[test]
fn a_recording_that_cannot_be_copied_is_an_error() {
	let scratch = Scratch::new("gain_uncopied");
	let path = scratch.path().join("missing.mp3");

	let error = write(&Script::new(vec![]), &path).expect_err("nothing to copy");

	assert_eq!(
		error.to_string(),
		format!(
			"failed to copy {} to {}",
			path.display(),
			scratch.path().join(".missing.mp3").display()
		)
	);
}

#[test]
fn a_hidden_copy_that_is_gone_cannot_be_moved_over() {
	let scratch = Scratch::new("gain_gone");
	let hidden = scratch.path().join(".song.mp3");
	let path = scratch.path().join("song.mp3");

	assert_eq!(
		moved_over(&hidden, &path).unwrap_err().to_string(),
		format!(
			"failed to move {} onto {}",
			hidden.display(),
			path.display()
		)
	);
}

#[test]
fn each_reports_every_path() {
	let scratch = Scratch::new("gain_each");
	let path_list = vec![
		planted(&scratch, "one.mp3"),
		planted(&scratch, "two.mp3"),
		planted(&scratch, "three.mp3"),
	];
	let script = Script::new(vec![exited(0, b""), exited(0, b""), exited(1, b"")]);
	let outcome = Mutex::new(Vec::new());

	each(&script, path_list, |status| {
		outcome
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.push(status.is_ok());
	});

	let mut sorted = outcome.into_inner().expect("no worker panicked");
	sorted.sort_unstable();
	assert_eq!(sorted, [false, true, true]);
	assert_eq!(script.calls().len(), 3);
}
