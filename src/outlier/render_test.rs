use std::{env, fs, path::PathBuf, process};

use console::strip_ansi_codes;
use id3::{Tag, TagLike as _, Version};

use crate::{
	declaration::Source,
	outlier::{
		analyze::{Record, Undeclared},
		render::{CAP, listed, more, rendered},
	},
};

struct Scratch(PathBuf);

impl Scratch {
	fn new(name: &str) -> Self {
		let dir = env::temp_dir().join(format!(
			"declarative_listen_outlier_render_{name}_{pid}",
			pid = process::id()
		));
		drop(fs::remove_dir_all(&dir));
		fs::create_dir_all(&dir).expect("scratch dir is created");

		Self(dir)
	}
}

impl Drop for Scratch {
	fn drop(&mut self) {
		drop(fs::remove_dir_all(&self.0));
	}
}

fn record(mbid: Source) -> Record {
	Record {
		mbid,
		declared: 4,
		observed: 2,
		listen: 3,
		days: 10,
		rate: 0.3,
	}
}

fn undeclared(count: usize) -> Vec<Undeclared> {
	(0..count)
		.map(|i| Undeclared {
			mbid: Source::from_u128(i as u128),
			listen: 9,
			track: "Fairy Dance".to_string(),
			artist: "UNDEAD CORPORATION".to_string(),
		})
		.collect()
}

#[test]
fn the_whole_list_is_written_out_under_a_header_however_little_of_it_is_printed() {
	let listed = listed(&undeclared(CAP + 7)).unwrap_or_default();
	let mut line = listed.lines();

	assert_eq!(line.next(), Some("mbid,listen,track,artist"));
	assert_eq!(line.count(), CAP + 7);
}

#[test]
fn the_cap_holds_back_what_is_printed_not_what_is_written() {
	assert_eq!(more(&undeclared(CAP)), 0);
	assert_eq!(more(&undeclared(CAP + 3)), 3);
	assert_eq!(
		listed(&undeclared(CAP)).unwrap_or_default().lines().count(),
		CAP + 1
	);
}

#[test]
fn every_listen_is_one_row_of_its_own_columns() {
	let listed = listed(&undeclared(1)).unwrap_or_default();

	assert!(!listed.contains('\x1b'), "{listed}");
	assert!(
		listed.contains("00000000-0000-0000-0000-000000000000,9,Fairy Dance,UNDEAD CORPORATION"),
		"{listed}"
	);
}

#[test]
fn a_line_is_labelled_by_the_recording_found_in_the_given_directory() {
	let scratch = Scratch::new("labelled");
	let mbid = Source::from_u128(1);
	let path = scratch.0.join(format!("{mbid}.mp3"));
	fs::write(&path, []).expect("the recording is created");
	let mut tag = Tag::new();
	tag.set_title("Fairy Dance");
	tag.set_artist("UNDEAD CORPORATION");
	tag.write_to_path(&path, Version::Id3v24)
		.expect("the tag is written");

	let line = strip_ansi_codes(&rendered(&record(mbid), &scratch.0)).into_owned();

	assert!(line.ends_with("Fairy Dance - UNDEAD CORPORATION"), "{line}");
}

#[test]
fn a_line_whose_recording_is_not_in_the_given_directory_carries_no_label() {
	let scratch = Scratch::new("unlabelled");
	let mbid = Source::from_u128(2);

	let line = strip_ansi_codes(&rendered(&record(mbid), &scratch.0)).into_owned();

	assert!(line.ends_with(&format!("{mbid} ")), "{line}");
}
