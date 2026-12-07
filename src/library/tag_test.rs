use std::{
	env, fs, io,
	path::{Path, PathBuf},
};

use console::strip_ansi_codes;
use id3::{Error, ErrorKind, Tag, TagLike as _, Version};

use crate::declaration::Source;
use crate::library::tag::{
	ARTIST, ARTIST_SORT, PLAIN_SEPARATOR, TITLE_SORT, artist, label_in, nameless, of,
	plain_label_in, separated, sort_in, title_artist_in, unnamed,
};

const NOTHING_RECORDED: &str = "/nonexistent/declarative_listen/recording";

fn library(name: &str) -> PathBuf {
	let dir = env::temp_dir().join(format!("declarative_listen_tag_{name}"));
	drop(fs::remove_dir_all(&dir));
	fs::create_dir_all(&dir).unwrap();

	dir
}

fn recorded(dir: &Path, source: Source, tag: &Tag) {
	let path = dir.join(format!("{source}.mp3"));
	fs::write(&path, []).unwrap();
	tag.write_to_path(&path, Version::Id3v24).unwrap();
}

fn tag(artist: &str, artist_sort: &str, title: &str, title_sort: &str) -> Tag {
	let mut tag = Tag::new();

	tag.set_artist(artist);
	tag.set_title(title);
	if !artist_sort.is_empty() {
		tag.set_text(ARTIST_SORT, artist_sort);
	}
	if !title_sort.is_empty() {
		tag.set_text(TITLE_SORT, title_sort);
	}

	tag
}

#[test]
fn the_sort_name_is_what_a_tagged_recording_sorts_by() {
	assert_eq!(
		of(&tag(
			"結束バンド",
			"Kessoku Band",
			"ひみつ基地",
			"himitsukichi"
		)),
		(
			false,
			"kessoku band".to_owned(),
			false,
			"himitsukichi".to_owned()
		)
	);
}

#[test]
fn every_credited_artist_sorts_under_one_name() {
	let mut tag = Tag::new();
	tag.set_text_values(ARTIST, ["菅野よう子", "Arnór Dan"]);
	tag.set_text_values(ARTIST_SORT, ["Kanno, Yōko", "Dan, Arnór"]);
	tag.set_title("von");

	assert_eq!(
		of(&tag),
		(
			false,
			"kanno, yōko & dan, arnór".to_owned(),
			false,
			"von".to_owned()
		)
	);
	assert_eq!(artist(&tag), "菅野よう子 & Arnór Dan");
}

#[test]
fn a_recording_carrying_no_sort_name_sorts_by_the_name_it_has() {
	assert_eq!(
		of(&tag("Alan Walker", "", "Ignite", "")),
		(false, "alan walker".to_owned(), false, "ignite".to_owned())
	);
}

#[test]
fn a_recording_carrying_a_blank_sort_name_sorts_by_the_name_it_has() {
	let mut tag = tag("Alan Walker", "", "Ignite", "");
	tag.set_text(ARTIST_SORT, "  ");
	tag.set_text(TITLE_SORT, "");

	assert_eq!(
		of(&tag),
		(false, "alan walker".to_owned(), false, "ignite".to_owned())
	);
}

#[test]
fn a_missing_or_untagged_recording_is_nameless_rather_than_unread() {
	assert!(nameless(&Error::new(ErrorKind::NoTag, "")));
	assert!(nameless(&Error::new(
		ErrorKind::Io(io::Error::from(io::ErrorKind::NotFound)),
		""
	)));
}

#[test]
fn a_recording_whose_tag_cannot_be_read_is_not_nameless() {
	assert!(!nameless(&Error::new(ErrorKind::Parsing, "")));
	assert!(!nameless(&Error::new(
		ErrorKind::Io(io::Error::from(io::ErrorKind::PermissionDenied)),
		""
	)));
}

#[test]
fn a_recording_that_is_not_downloaded_yet_sorts_last_without_complaint() {
	assert_eq!(
		sort_in(Path::new(NOTHING_RECORDED), Source::nil()).ok(),
		Some(unnamed())
	);
}

#[test]
fn the_artist_orders_before_the_title() {
	let mut list = vec![
		of(&tag("b", "", "a", "")),
		of(&tag("a", "", "z", "")),
		of(&tag("a", "", "b", "")),
	];
	list.sort();

	assert_eq!(
		list,
		vec![
			of(&tag("a", "", "b", "")),
			of(&tag("a", "", "z", "")),
			of(&tag("b", "", "a", "")),
		]
	);
}

#[test]
fn a_recording_nothing_names_sorts_last() {
	let untagged = of(&Tag::default());
	let mut list = vec![untagged.clone(), of(&tag("a", "", "b", ""))];
	list.sort();

	assert_eq!(list, vec![of(&tag("a", "", "b", "")), untagged]);
}

#[test]
fn a_plain_label_carries_no_escape_code() {
	assert_eq!(
		separated("Mela!", "緑黄色社会", PLAIN_SEPARATOR),
		"Mela! - 緑黄色社会"
	);
	assert_eq!(separated("", "K/DA", PLAIN_SEPARATOR), "K/DA");
}

#[test]
fn a_label_and_its_plain_form_read_the_title_then_the_artist() {
	let dir = library("label");
	recorded(&dir, Source::nil(), &tag("緑黄色社会", "", "Mela!", ""));

	assert_eq!(
		strip_ansi_codes(&label_in(&dir, Source::nil())),
		"Mela! - 緑黄色社会"
	);
	assert_eq!(plain_label_in(&dir, Source::nil()), "Mela! - 緑黄色社会");
	drop(fs::remove_dir_all(&dir));
}

#[test]
fn a_recording_tagged_with_neither_title_nor_artist_has_no_label() {
	let dir = library("nameless_label");
	let mut album_only = Tag::new();
	album_only.set_album("album");
	recorded(&dir, Source::nil(), &album_only);

	assert_eq!(title_artist_in(&dir, Source::nil()), None);
	assert_eq!(label_in(&dir, Source::nil()), "");
	assert_eq!(plain_label_in(&dir, Source::nil()), "");
	drop(fs::remove_dir_all(&dir));
}

#[test]
fn a_recording_whose_tag_cannot_be_read_is_an_error_saying_to_download_it_again() {
	let dir = library("unreadable");
	fs::create_dir_all(dir.join(format!("{}.mp3", Source::nil()))).unwrap();

	let error = sort_in(&dir, Source::nil()).unwrap_err();

	assert!(
		error.to_string().starts_with(&format!(
			"failed to read the tag of {}",
			dir.join(format!("{}.mp3", Source::nil())).display()
		)),
		"{error:?}"
	);
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some(format!(
			"delete {} and let the next run download it again",
			dir.join(format!("{}.mp3", Source::nil())).display()
		))
	);
	drop(fs::remove_dir_all(&dir));
}

#[test]
fn a_label_is_whichever_half_is_there() {
	assert_eq!(separated("  ", " ", PLAIN_SEPARATOR), "");
	assert_eq!(separated(" Mela! ", "", PLAIN_SEPARATOR), "Mela!");
}
