use std::fs;

use indicatif::ProgressBar;
use listen_process::test_support::Script;
use miette::miette;

use crate::{
	declaration::{Entry, Source},
	library::recording::path_in,
	sync::{
		refresh::{Walk, gain::run},
		test_support::{exited, source},
	},
	test_support::Scratch,
};

fn declared(source_list: &[Source]) -> Vec<Entry> {
	source_list
		.iter()
		.map(|&each| Entry {
			source: each,
			quality: 2,
			playlist: Vec::new(),
		})
		.collect()
}

fn refreshed(script: &Script, scratch: &Scratch, list: &[Entry]) -> (ProgressBar, String) {
	let bar = ProgressBar::hidden();
	let mut err = Vec::new();

	run(
		list,
		script,
		&mut Walk {
			bar: &bar,
			err: &mut err,
			recording_dir: scratch.path(),
		},
	)
	.expect("the refresh runs");

	(bar, String::from_utf8(err).expect("utf8"))
}

fn planted(scratch: &Scratch, source_list: &[Source]) {
	for each in source_list {
		fs::write(path_in(scratch.path(), *each), b"mp3").expect("a recording is planted");
	}
}

fn gained(script: &Script) -> Vec<String> {
	let mut file_list = script
		.calls()
		.iter()
		.filter_map(|call| call.argument_slice().last())
		.map(|file| file.to_string_lossy().into_owned())
		.collect::<Vec<_>>();
	file_list.sort();

	file_list
}

#[test]
fn only_recordings_on_disk_are_gained() {
	let scratch = Scratch::new("refresh_gain_on_disk");
	planted(&scratch, &[source(1), source(3)]);
	let script = Script::new(vec![exited(0, b""), exited(0, b"")]);

	let (bar, err) = refreshed(
		&script,
		&scratch,
		&declared(&[source(1), source(2), source(3)]),
	);

	assert_eq!(
		gained(&script),
		[source(1), source(3)].map(|each| {
			scratch
				.path()
				.join(format!(".{each}.mp3"))
				.to_string_lossy()
				.into_owned()
		})
	);
	assert_eq!(err, "");
	assert_eq!((bar.length(), bar.position()), (Some(2), 2));
	assert!(bar.is_finished());
}

#[test]
fn errors_are_collected_and_said_after() {
	let scratch = Scratch::new("refresh_gain_error");
	planted(&scratch, &[source(1)]);
	let script = Script::new(vec![exited(1, b"broken")]);
	let path = path_in(scratch.path(), source(1));
	let hidden = scratch.path().join(format!(".{}.mp3", source(1)));

	let (bar, err) = refreshed(&script, &scratch, &declared(&[source(1)]));

	let expected = miette!("rsgain failed on {}\nbroken", hidden.display()).wrap_err(format!(
		"failed to write the replaygain of {}",
		path.display()
	));
	assert_eq!(err, format!("\n\nerrors:\n\n{expected:?}\n"));
	assert_eq!((bar.length(), bar.position()), (Some(1), 1));
}
