use std::{
	env, fs, io,
	path::{Path, PathBuf},
};

use id3::{
	ErrorKind, Tag, TagLike as _, Version,
	frame::{Picture, PictureType},
};

use crate::library::sparse::{read, synchsafe, synchsafe_bytes};

const SYNCHSAFE_LIMIT: usize = 1 << 28;

fn scratch(name: &str) -> PathBuf {
	env::temp_dir().join(format!("declarative_listen_sparse_{name}.mp3"))
}

fn written(version: Version) -> PathBuf {
	let mut tag = Tag::new();
	tag.set_text("TALB", "album");
	drop(tag.add_frame(Picture {
		mime_type: "image/jpeg".to_owned(),
		picture_type: PictureType::CoverFront,
		description: String::new(),
		data: vec![0xff; 4096],
	}));
	tag.set_title("ひみつ基地");
	tag.set_artist("結束バンド");
	tag.set_text("TSOP", "Kessoku Band");

	let path = scratch(&format!("{version:?}"));
	fs::write(&path, []).unwrap();
	tag.write_to_path(&path, version).unwrap();
	path
}

fn title_frame(title: &str, declared_size: usize) -> Vec<u8> {
	let mut frame = b"TIT2".to_vec();
	frame.extend_from_slice(&synchsafe_bytes(declared_size));
	frame.extend_from_slice(&[0, 0, 3]);
	frame.extend_from_slice(title.as_bytes());
	frame
}

fn handmade(name: &str, tag_size: usize, body: &[u8]) -> PathBuf {
	let mut bytes = b"ID3\x04\x00\x00".to_vec();
	bytes.extend_from_slice(&synchsafe_bytes(tag_size));
	bytes.extend_from_slice(body);

	let path = scratch(name);
	fs::write(&path, bytes).unwrap();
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
fn the_padding_after_the_last_frame_ends_the_tag() {
	let mut body = title_frame("Mela!", 6);
	body.extend_from_slice(&[0; 20]);
	let path = handmade("padded", body.len(), &body);

	assert_eq!(read(&path, &["TIT2"]).unwrap().title(), Some("Mela!"));
}

#[test]
fn a_tag_cut_short_inside_its_frames_is_read_whole_instead() {
	let body = title_frame("Mela!", 6);
	let path = handmade("cut_short", body.len() + 40, &body);

	assert_eq!(
		read(&path, &["TIT2"])
			.map(|tag| tag.title().map(str::to_owned))
			.ok(),
		Tag::read_from_path(&path)
			.map(|tag| tag.title().map(str::to_owned))
			.ok()
	);
}

#[test]
fn a_frame_claiming_more_than_its_tag_holds_is_read_whole_instead() {
	let mut body = title_frame("Mela!", 600);
	body.extend_from_slice(&[0; 10]);
	let path = handmade("overlong", body.len(), &body);

	assert_eq!(
		read(&path, &["TIT2"])
			.map(|tag| tag.title().map(str::to_owned))
			.ok(),
		Tag::read_from_path(&path)
			.map(|tag| tag.title().map(str::to_owned))
			.ok()
	);
}

#[test]
fn a_file_carrying_no_tag_is_no_tag() {
	let path = scratch("untagged");
	fs::write(&path, [0xff; 64]).unwrap();

	assert!(matches!(
		read(&path, &["TIT2"]).unwrap_err().kind,
		ErrorKind::NoTag
	));
}

#[test]
fn a_missing_file_is_not_found() {
	assert!(matches!(
		read(Path::new("/nonexistent/recording.mp3"), &["TIT2"]).unwrap_err().kind,
		ErrorKind::Io(error) if error.kind() == io::ErrorKind::NotFound
	));
}

#[test]
fn a_synchsafe_size_survives_the_round_trip() {
	for size in [0, 1, 127, 128, 490_716, SYNCHSAFE_LIMIT - 1] {
		assert_eq!(synchsafe(&synchsafe_bytes(size)), size);
	}
}

#[test]
fn a_wanted_frame_cut_short_is_an_error() {
	let body = title_frame("Mela!", 30);
	let path = handmade("wanted_cut_short", body.len() + 30, &body);

	assert!(matches!(
		read(&path, &["TIT2"]).unwrap_err().kind,
		ErrorKind::Io(error) if error.kind() == io::ErrorKind::UnexpectedEof
	));
}
