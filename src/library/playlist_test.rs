use std::{
	env, fs,
	path::{Path, PathBuf},
};

use uuid::Uuid;

use crate::library::playlist::{
	DIR, existing_in, header, parse_content, parse_q, path_in, q_path_in, q_stem,
};

#[test]
fn a_quality_playlist_is_named_after_its_quality() {
	for i in 0..10 {
		assert_eq!(q_stem(i), format!("+q{i}"));
	}
}

#[test]
fn a_quality_playlist_lies_in_the_given_dir() {
	for i in 0..10 {
		assert_eq!(
			q_path_in(Path::new(DIR), i),
			PathBuf::from(format!("./output/playlist/+q{i}.m3u"))
		);
	}
}

#[test]
fn a_named_playlist_lies_in_the_given_dir() {
	assert_eq!(
		path_in(Path::new("/scratch/playlist"), "drive"),
		Path::new("/scratch/playlist/drive.m3u")
	);
}

#[test]
fn the_header_is_what_a_playlist_says_before_its_first_entry() {
	assert_eq!(
		header("#EXTM3U\n#the ones that carry a run\n/a.mp3\n/b.mp3"),
		"#EXTM3U\n#the ones that carry a run"
	);
}

#[test]
fn a_playlist_saying_nothing_before_its_first_entry_has_no_header() {
	assert_eq!(header("/a.mp3\n#a word after the fact\n/b.mp3"), "");
	assert_eq!(header(""), "");
}

#[test]
fn a_quality_playlist_name_reads_back_as_its_quality() {
	for quality in 0..=u8::MAX {
		assert_eq!(parse_q(&format!("+q{quality}")).unwrap(), quality);
	}
}

#[test]
fn a_quality_playlist_name_past_a_u8_is_an_error() {
	assert_eq!(
		parse_q("+q256").unwrap_err().to_string(),
		"failed to parse q from +q256: expected a u8, got 256"
	);
}

#[test]
fn a_playlist_line_naming_no_recording_is_skipped() {
	let recording = Uuid::from_bytes([7; 16]);

	assert_eq!(
		parse_content(&format!(
			"#EXTM3U\n/output/recording/{recording}.mp3\ncover.jpg\n\n"
		)),
		[recording].into()
	);
}

#[test]
fn the_playlists_in_a_dir_are_read_by_quality_and_by_name() {
	let dir = env::temp_dir().join("declarative_listen_playlist_existing");
	drop(fs::remove_dir_all(&dir));
	fs::create_dir_all(&dir).unwrap();
	let recording = Uuid::from_bytes([3; 16]);
	fs::write(dir.join("+q3.m3u"), format!("#EXTM3U\n{recording}.mp3\n")).unwrap();
	fs::write(dir.join("drive.m3u"), format!("{recording}.mp3\n")).unwrap();

	let existing = existing_in(&dir).unwrap();

	assert_eq!(existing.quality, [(3, [recording].into())].into());
	assert_eq!(
		existing.playlist,
		[("drive".to_owned(), [recording].into())].into()
	);
	drop(fs::remove_dir_all(&dir));
}

#[test]
fn a_playlist_dir_that_cannot_be_listed_is_an_error() {
	let missing = env::temp_dir().join("declarative_listen_playlist_dir_never_created");

	let error = existing_in(&missing)
		.err()
		.expect("a missing dir cannot be listed");

	assert_eq!(
		error.to_string(),
		format!("cannot list {}", missing.display())
	);
}
