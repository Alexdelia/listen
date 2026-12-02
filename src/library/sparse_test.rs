use std::{io, path::Path};

use id3::{Tag, TagLike, Version, frame::Picture, frame::PictureType};

use crate::library::sparse::{SYNCHSAFE_LIMIT, read, synchsafe, synchsafe_bytes};

fn scratch(name: &str) -> std::path::PathBuf {
	std::env::temp_dir().join(format!("declarative_listen_sparse_{name}.mp3"))
}

fn written(version: Version) -> std::path::PathBuf {
	let mut tag = Tag::new();
	tag.set_text("TALB", "album");
	tag.add_frame(Picture {
		mime_type: "image/jpeg".to_string(),
		picture_type: PictureType::CoverFront,
		description: String::new(),
		data: vec![0xff; 4096],
	});
	tag.set_title("ひみつ基地");
	tag.set_artist("結束バンド");
	tag.set_text("TSOP", "Kessoku Band");

	let path = scratch(&format!("{version:?}"));
	std::fs::write(&path, []).unwrap();
	tag.write_to_path(&path, version).unwrap();
	path
}

#[test]
fn only_the_named_frames_are_kept() {
	for version in [Version::Id3v23, Version::Id3v24] {
		let path = written(version);
		let tag = read(&path, &["TIT2", "TPE1", "TSOP"]).unwrap();

		assert_eq!(tag.title(), Some("ひみつ基地"));
		assert_eq!(tag.artist(), Some("結束バンド"));
		assert_eq!(
			tag.get("TSOP").and_then(|frame| frame.content().text()),
			Some("Kessoku Band")
		);
		assert_eq!(tag.album(), None);
		assert_eq!(tag.pictures().count(), 0);
	}
}

#[test]
fn a_file_carrying_no_tag_is_no_tag() {
	let path = scratch("untagged");
	std::fs::write(&path, [0xff; 64]).unwrap();

	assert!(matches!(
		read(&path, &["TIT2"]).unwrap_err().kind,
		id3::ErrorKind::NoTag
	));
}

#[test]
fn a_missing_file_is_not_found() {
	assert!(matches!(
		read(Path::new("/nonexistent/recording.mp3"), &["TIT2"]).unwrap_err().kind,
		id3::ErrorKind::Io(e) if e.kind() == io::ErrorKind::NotFound
	));
}

#[test]
fn a_synchsafe_size_survives_the_round_trip() {
	for size in [0, 1, 127, 128, 490_716, SYNCHSAFE_LIMIT - 1] {
		assert_eq!(synchsafe(&synchsafe_bytes(size)), size);
	}
}
