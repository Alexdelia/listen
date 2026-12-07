use std::{env, fs, path::PathBuf};

use id3::{Tag, TagLike as _, Version};

use crate::{
	declaration::Source,
	recommend::island::partition::genre::{describes_a_genre, genre_of, read},
};

#[test]
fn a_scene_is_a_genre() {
	assert!(describes_a_genre("touhou"));
	assert!(describes_a_genre("drum and bass"));
}

#[test]
fn a_placeholder_names_nothing() {
	assert!(!describes_a_genre("music"));
	assert!(!describes_a_genre("unknown"));
	assert!(!describes_a_genre(""));
}

#[test]
fn an_attribute_is_not_a_genre() {
	assert!(!describes_a_genre("meter:4/4"));
	assert!(!describes_a_genre("bpm:130"));
	assert!(!describes_a_genre("vocal:true"));
}

#[test]
fn a_tag_lists_its_genres_trimmed_lowercased_and_stripped_of_what_names_nothing() {
	let mut tag = Tag::new();
	tag.set_text_values(
		"TCON",
		[
			"  Touhou ",
			"Music",
			"bpm:130",
			"Drum And Bass",
			"",
			"UNKNOWN",
			"Other",
		],
	);

	assert_eq!(genre_of(&tag), vec!["touhou", "drum and bass"]);
}

#[test]
fn a_tag_without_genre_lists_none() {
	assert_eq!(genre_of(&Tag::new()), Vec::<String>::new());
}

fn scratch(name: &str) -> PathBuf {
	let directory = env::temp_dir().join(format!("declarative_listen_genre_{name}"));
	fs::create_dir_all(&directory).unwrap();
	directory
}

#[test]
fn a_recording_with_no_file_has_no_genre() {
	let directory = scratch("missing");

	assert_eq!(
		read(&directory, Source::from_bytes([0xCD; 16])),
		Vec::<String>::new()
	);
}

#[test]
fn a_tagged_recording_file_lists_its_genres() {
	let directory = scratch("tagged");
	let mbid = Source::from_bytes([0xAB; 16]);
	let path = directory.join(mbid.to_string()).with_extension("mp3");
	let mut tag = Tag::new();
	tag.set_text_values("TCON", ["  Touhou ", "Music", "bpm:130", "Drum And Bass"]);
	fs::write(&path, []).unwrap();
	tag.write_to_path(&path, Version::Id3v24).unwrap();

	assert_eq!(read(&directory, mbid), vec!["touhou", "drum and bass"]);
}
