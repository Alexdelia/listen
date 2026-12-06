use std::{fs, path::PathBuf};

use id3::{Tag, TagLike as _, Version, frame::ExtendedText};
use musicbrainz_rs::entity::recording::Recording;

use crate::{
	library::gain::carried,
	sync::{
		tag::{artist_sort, subtitle, title_sort, write},
		test_support::Scratch,
	},
};

const FULL: &str = r#"{
	"id": "fbb4ccc1-2386-466e-a339-09594ac1bba6",
	"title": "ひみつ基地",
	"disambiguation": "live",
	"aliases": [
		{"name": "ひみつ基地", "sort-name": "ひみつきち", "primary": true},
		{"name": "Secret base", "sort-name": "Secret base", "primary": true}
	],
	"artist-credit": [{"name": "結束バンド", "artist": {
		"id": "8f8b0f0f-0f0f-4f0f-8f0f-0f0f0f0f0f0f",
		"name": "結束バンド", "sort-name": "Kessoku Band", "disambiguation": ""
	}}],
	"genres": [{"name": "rock", "count": 1}],
	"tags": [{"name": "j-pop", "count": 1}, {"name": "rock", "count": 1}]
}"#;

fn recording(title: &str, alias_name: &[&str], disambiguation: &str) -> Recording {
	let alias = alias_name
		.iter()
		.map(|name| format!(r#"{{"name": "{name}", "sort-name": "{name}", "primary": true}}"#))
		.collect::<Vec<_>>()
		.join(",");

	serde_json::from_str(&format!(
		r#"{{
				"id": "fbb4ccc1-2386-466e-a339-09594ac1bba6",
				"title": "{title}",
				"disambiguation": "{disambiguation}",
				"aliases": [{alias}]
			}}"#
	))
	.unwrap()
}

fn sorted(title: &str, reading: &[(&str, &str)], artist: &[(&str, &str)]) -> Recording {
	let alias = reading
		.iter()
		.map(|&(name, sort_name)| {
			format!(r#"{{"name": "{name}", "sort-name": "{sort_name}", "primary": true}}"#)
		})
		.collect::<Vec<_>>()
		.join(",");

	let artist_credit = artist
		.iter()
		.map(|&(name, sort_name)| {
			format!(
				r#"{{"name": "{name}", "artist": {{"id": "8f8b0f0f-0f0f-4f0f-8f0f-0f0f0f0f0f0f",
					"name": "{name}", "sort-name": "{sort_name}", "disambiguation": ""}}}}"#
			)
		})
		.collect::<Vec<_>>()
		.join(",");

	serde_json::from_str(&format!(
		r#"{{
				"id": "fbb4ccc1-2386-466e-a339-09594ac1bba6",
				"title": "{title}",
				"disambiguation": "",
				"aliases": [{alias}],
				"artist-credit": [{artist_credit}]
			}}"#
	))
	.unwrap()
}

#[test]
fn rewriting_the_tag_keeps_a_track_gain_already_there() {
	let scratch = Scratch::new("tag_keeps_gain");
	let path = scratch_mp3(&scratch);
	let mut tag = Tag::new();
	drop(tag.add_frame(ExtendedText {
		description: "REPLAYGAIN_TRACK_GAIN".to_owned(),
		value: "-4.90 dB".to_owned(),
	}));
	tag.write_to_path(&path, Version::Id3v24).unwrap();

	write(&path, &recording("Bad Apple!!", &[], "")).unwrap();

	assert!(carried(&path));
}

#[test]
fn the_other_name_alone_is_the_subtitle() {
	assert_eq!(
		subtitle(&recording(
			"忘れてやらない",
			&["忘れてやらない", "Never forget"],
			""
		)),
		Some("Never forget".to_owned())
	);
}

#[test]
fn the_disambiguation_alone_is_the_subtitle() {
	assert_eq!(
		subtitle(&recording("Secret base", &["Secret base"], "live")),
		Some("live".to_owned())
	);
}

#[test]
fn the_disambiguation_refines_the_other_name() {
	assert_eq!(
		subtitle(&recording("ひみつ基地", &["Secret base"], "live")),
		Some("Secret base (live)".to_owned())
	);
}

#[test]
fn a_recording_with_neither_has_no_subtitle() {
	assert_eq!(subtitle(&recording("Secret base", &[], "")), None);
}
#[test]
fn a_kana_title_is_romanized_on_its_own() {
	assert_eq!(
		title_sort(&sorted("インフェルノ", &[], &[])),
		Some("infyeruno".to_owned())
	);
}

#[test]
fn a_kanji_title_is_romanized_off_the_kana_reading_its_alias_carries() {
	assert_eq!(
		title_sort(&sorted(
			"ひみつ基地",
			&[("ひみつ基地", "ひみつきち"), ("Secret base", "Secret base")],
			&[]
		)),
		Some("himitsukichi".to_owned())
	);
}

#[test]
fn a_kanji_title_whose_alias_only_translates_it_is_left_unsorted() {
	assert_eq!(
		title_sort(&sorted("勇者", &[("The Brave", "The Brave")], &[])),
		None
	);
}

#[test]
fn a_title_already_in_latin_is_left_unsorted() {
	assert_eq!(title_sort(&sorted("Secret base", &[], &[])), None);
}

#[test]
fn a_title_in_a_script_romaji_does_not_serve_is_left_unsorted() {
	assert_eq!(title_sort(&sorted("Кончится лето", &[], &[])), None);
	assert_eq!(title_sort(&sorted("우린 좀 달라", &[], &[])), None);
}

#[test]
fn the_artist_sort_name_is_the_artist_sort() {
	assert_eq!(
		artist_sort(&sorted(
			"ひみつ基地",
			&[],
			&[("結束バンド", "Kessoku Band")]
		)),
		Some(vec!["Kessoku Band".to_owned()])
	);
}

#[test]
fn an_artist_sort_name_that_never_left_its_script_is_romanized_instead() {
	assert_eq!(
		artist_sort(&sorted("オトノケ", &[], &[("ちか", "ちか")])),
		Some(vec!["chika".to_owned()])
	);
}

#[test]
fn an_artist_neither_names_in_latin_keeps_the_name_it_has() {
	assert_eq!(
		artist_sort(&sorted("常世想兼神", &[], &[("匠眞", "匠眞")])),
		None
	);
}

#[test]
fn every_credited_artist_is_sorted_together() {
	assert_eq!(
		artist_sort(&sorted(
			"von",
			&[],
			&[("菅野よう子", "Kanno, Yōko"), ("Arnór Dan", "Dan, Arnór")]
		)),
		Some(vec!["Kanno, Yōko".to_owned(), "Arnór Dan".to_owned()])
	);
}

#[test]
fn an_artist_already_in_latin_is_left_unsorted() {
	assert_eq!(
		artist_sort(&sorted("Ignite", &[], &[("Alan Walker", "Walker, Alan")])),
		None
	);
}

fn text_list(tag: &Tag, id: &str) -> Vec<String> {
	tag.get(id)
		.and_then(|frame| frame.content().text_values())
		.map_or_else(Vec::new, |value_list| {
			value_list.map(str::to_owned).collect()
		})
}

fn scratch_mp3(scratch: &Scratch) -> PathBuf {
	let path = scratch.path().join("song.mp3");
	fs::write(&path, []).unwrap();

	path
}

#[test]
fn every_name_the_recording_carries_is_written_into_its_tag() {
	let scratch = Scratch::new("tag_full");
	let path = scratch_mp3(&scratch);

	write(&path, &serde_json::from_str(FULL).unwrap()).unwrap();

	let tag = Tag::read_from_path(&path).unwrap();
	assert_eq!(tag.title(), Some("ひみつ基地"));
	assert_eq!(text_list(&tag, "TPE1"), ["結束バンド"]);
	assert_eq!(text_list(&tag, "TSOT"), ["himitsukichi"]);
	assert_eq!(text_list(&tag, "TSOP"), ["Kessoku Band"]);
	assert_eq!(text_list(&tag, "TIT3"), ["Secret base (live)"]);
	assert_eq!(text_list(&tag, "TCON"), ["j-pop", "rock"]);
	assert!(tag.extended_texts().any(|text| {
		text.description == "MusicBrainz Track Id"
			&& text.value == "fbb4ccc1-2386-466e-a339-09594ac1bba6"
	}));
}

#[test]
fn a_name_the_recording_no_longer_carries_is_removed_from_its_tag() {
	let scratch = Scratch::new("tag_emptied");
	let path = scratch_mp3(&scratch);
	write(&path, &serde_json::from_str(FULL).unwrap()).unwrap();

	write(&path, &recording("Secret base", &[], "")).unwrap();

	let tag = Tag::read_from_path(&path).unwrap();
	assert_eq!(tag.title(), Some("Secret base"));
	assert_eq!(text_list(&tag, "TPE1"), ["結束バンド"]);
	for gone in ["TSOT", "TSOP", "TIT3", "TCON"] {
		assert!(tag.get(gone).is_none(), "{gone} is removed");
	}
}

#[test]
fn an_untitled_recording_keeps_the_title_the_file_has() {
	let scratch = Scratch::new("tag_untitled");
	let path = scratch_mp3(&scratch);
	write(&path, &recording("Secret base", &[], "")).unwrap();

	write(&path, &recording("", &[], "")).unwrap();

	let tag = Tag::read_from_path(&path).unwrap();
	assert_eq!(tag.title(), Some("Secret base"));
}

#[test]
fn a_kanji_title_without_any_alias_is_left_unsorted() {
	let recording =
		serde_json::from_str(r#"{"id": "fbb4ccc1-2386-466e-a339-09594ac1bba6", "title": "勇者"}"#)
			.unwrap();

	assert_eq!(title_sort(&recording), None);
}

#[test]
fn a_tag_that_cannot_be_written_is_an_error() {
	let scratch = Scratch::new("tag_unwritable");
	let not_a_directory = scratch.path().join("recording");
	fs::write(&not_a_directory, []).unwrap();
	let path = not_a_directory.join("song.mp3");

	assert_eq!(
		write(&path, &recording("Secret base", &[], ""))
			.unwrap_err()
			.to_string(),
		format!("failed to write metadata to {}", path.display())
	);
}
