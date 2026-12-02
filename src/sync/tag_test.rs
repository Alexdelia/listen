use id3::{Tag, TagLike, Version, frame::ExtendedText};
use musicbrainz_rs::entity::recording::Recording;

use crate::sync::tag::{artist_sort, subtitle, title_sort, write};

fn recording(title: &str, alias: &[&str], disambiguation: &str) -> Recording {
	let alias = alias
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
		.map(|(name, sort_name)| {
			format!(r#"{{"name": "{name}", "sort-name": "{sort_name}", "primary": true}}"#)
		})
		.collect::<Vec<_>>()
		.join(",");

	let artist_credit = artist
		.iter()
		.map(|(name, sort_name)| {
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
	let path = std::env::temp_dir().join("declarative_listen_tag_keeps_gain.mp3");
	std::fs::write(&path, []).unwrap();
	let mut tag = Tag::new();
	tag.add_frame(ExtendedText {
		description: "REPLAYGAIN_TRACK_GAIN".to_string(),
		value: "-4.90 dB".to_string(),
	});
	tag.write_to_path(&path, Version::Id3v24).unwrap();

	write(&path, &recording("Bad Apple!!", &[], "")).unwrap();

	assert!(crate::library::gain::carried(&path));
}

#[test]
fn the_other_name_alone_is_the_subtitle() {
	assert_eq!(
		subtitle(&recording(
			"忘れてやらない",
			&["忘れてやらない", "Never forget"],
			""
		)),
		Some("Never forget".to_string())
	);
}

#[test]
fn the_disambiguation_alone_is_the_subtitle() {
	assert_eq!(
		subtitle(&recording("Secret base", &["Secret base"], "live")),
		Some("live".to_string())
	);
}

#[test]
fn the_disambiguation_refines_the_other_name() {
	assert_eq!(
		subtitle(&recording("ひみつ基地", &["Secret base"], "live")),
		Some("Secret base (live)".to_string())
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
		Some("infyeruno".to_string())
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
		Some("himitsukichi".to_string())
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
		Some(vec!["Kessoku Band".to_string()])
	);
}

#[test]
fn an_artist_sort_name_that_never_left_its_script_is_romanized_instead() {
	assert_eq!(
		artist_sort(&sorted("オトノケ", &[], &[("ちか", "ちか")])),
		Some(vec!["chika".to_string()])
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
		Some(vec!["Kanno, Yōko".to_string(), "Arnór Dan".to_string()])
	);
}

#[test]
fn an_artist_already_in_latin_is_left_unsorted() {
	assert_eq!(
		artist_sort(&sorted("Ignite", &[], &[("Alan Walker", "Walker, Alan")])),
		None
	);
}
