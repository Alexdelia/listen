use std::path::PathBuf;

use crate::declaration::Q;
use crate::library::playlist::{header, parse_q, q_path, q_stem};

#[test]
fn test_q_stem() {
	for i in 0..10 {
		assert_eq!(q_stem(i), format!("+q{i}"));
	}
}

#[test]
fn test_q_path() {
	for i in 0..10 {
		assert_eq!(
			q_path(i),
			PathBuf::from(format!("./output/playlist/+q{i}.m3u"))
		);
	}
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
fn test_parse_q() {
	for i in 0..=255 as Q {
		let res = parse_q(&format!("+q{i}"));
		match res {
			Ok(q) => assert_eq!(q, i),
			Err(e) => panic!("{e:?}"),
		}
	}
}
