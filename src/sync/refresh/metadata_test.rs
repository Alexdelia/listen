use std::fs;

use async_std::task::block_on;
use id3::{Tag, TagLike as _};
use indicatif::ProgressBar;
use listen_agent::test_support::Answer;
use miette::miette;

use crate::{
	declaration::{Entry, Source},
	endpoint::test_support::Local,
	library::recording::path_in,
	music_brainz::client,
	sync::{
		refresh::{Walk, metadata::run},
		tag::write,
		test_support::source,
	},
	test_support::Scratch,
};

const RECORDING: &[u8] = br#"{"id":"00000000-0000-0000-0000-000000000001","title":"a title"}"#;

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

fn refreshed(local: &Local, scratch: &Scratch, list: &[Entry]) -> (ProgressBar, String) {
	let bar = ProgressBar::hidden();
	let mut err = Vec::new();

	block_on(run(
		list,
		&client(&local.endpoint, &local.agent, &local.limiter),
		&mut Walk {
			bar: &bar,
			err: &mut err,
			recording_dir: scratch.path(),
		},
	))
	.expect("the refresh runs");

	(bar, String::from_utf8(err).expect("utf8"))
}

#[test]
fn only_recordings_on_disk_are_fetched_and_tagged() {
	let local = Local::in_turn(vec![
		Answer::new(200, RECORDING),
		Answer::new(200, RECORDING),
	]);
	let scratch = Scratch::new("refresh_metadata_on_disk");
	for planted in [source(1), source(3)] {
		fs::write(path_in(scratch.path(), planted), []).expect("a recording is planted");
	}

	let (bar, err) = refreshed(
		&local,
		&scratch,
		&declared(&[source(1), source(2), source(3)]),
	);

	let path_list = local.server.path_list();
	assert_eq!(path_list.len(), 2);
	assert!(path_list[0].starts_with(&format!("/ws/2/recording/{}", source(1))));
	assert!(path_list[1].starts_with(&format!("/ws/2/recording/{}", source(3))));
	let tag = Tag::read_from_path(path_in(scratch.path(), source(3))).expect("tagged");
	assert_eq!(tag.title(), Some("a title"));
	assert_eq!(err, "");
	assert_eq!((bar.length(), bar.position()), (Some(2), 2));
	assert!(bar.is_finished());
}

#[test]
fn errors_are_collected_and_said_after() {
	let local = Local::in_turn(vec![
		Answer::new(404, br#"{"error":"Not Found"}"#),
		Answer::new(200, RECORDING),
	]);
	let scratch = Scratch::new("refresh_metadata_error");
	fs::write(path_in(scratch.path(), source(1)), []).expect("a recording is planted");
	let unwritable = path_in(scratch.path(), source(2));
	fs::create_dir_all(&unwritable).expect("a dir stands in for the recording");

	let (bar, err) = refreshed(&local, &scratch, &declared(&[source(1), source(2)]));

	let unfetched = miette!("failed to fetch {}\nParsingError", source(1));
	let unwritten = write(
		&unwritable,
		&serde_json::from_slice(RECORDING).expect("a recording"),
	)
	.expect_err("a dir takes no tag");
	assert_eq!(
		err,
		format!("\n\nerrors:\n\n{unfetched:?}\n{unwritten:?}\n")
	);
	assert_eq!((bar.length(), bar.position()), (Some(2), 2));
}
