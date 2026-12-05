use crate::r#match::{
	find::matching::{Mismatch, check},
	verify::Info,
};

const LENGTH: i64 = 239;

fn info(track: Option<&str>, duration: Option<i64>) -> Info {
	Info {
		artist: Some("Ateam".to_owned()),
		duration,
		media_type: Some("song".to_owned()),
		track: track.map(str::to_owned),
	}
}

fn checked(info: &Info) -> Option<Mismatch> {
	check(&["badapple".to_owned()], LENGTH, info)
}

#[test]
fn a_song_titled_alike_within_a_second_matches() {
	assert!(checked(&info(Some("Bad Apple!!"), Some(LENGTH + 1))).is_none());
	assert!(checked(&info(Some("Bad Apple!! (Remix)"), Some(LENGTH - 1))).is_none());
}

#[test]
fn a_title_extending_or_cut_from_an_accepted_one_matches() {
	assert!(checked(&info(Some("Bad Apple!! feat. nomico"), Some(LENGTH))).is_none());
	assert!(checked(&info(Some("Bad"), Some(LENGTH))).is_none());
}

#[test]
fn two_seconds_off_is_a_duration_mismatch() {
	assert!(matches!(
		checked(&info(Some("Bad Apple!!"), Some(LENGTH + 2))),
		Some(Mismatch::Duration(2))
	));
}

#[test]
fn a_song_without_duration_is_a_mismatch() {
	assert!(matches!(
		checked(&info(Some("Bad Apple!!"), None)),
		Some(Mismatch::NoDuration)
	));
}

#[test]
fn another_title_is_a_mismatch() {
	assert!(matches!(
		checked(&info(Some("Night of Nights"), Some(LENGTH))),
		Some(Mismatch::Title)
	));
}

#[test]
fn a_title_of_punctuation_only_is_a_mismatch() {
	assert!(matches!(
		checked(&info(Some("!!"), Some(LENGTH))),
		Some(Mismatch::Title)
	));
}

#[test]
fn an_empty_accepted_title_accepts_nothing() {
	assert!(matches!(
		check(
			&[String::new()],
			LENGTH,
			&info(Some("Bad Apple!!"), Some(LENGTH))
		),
		Some(Mismatch::Title)
	));
}

#[test]
fn the_artist_is_not_checked() {
	let mut other = info(Some("Bad Apple!!"), Some(LENGTH));
	other.artist = Some("someone else".to_owned());

	assert!(checked(&other).is_none());
}

#[test]
fn a_video_is_no_song_and_says_its_media_type() {
	let video = Info {
		artist: None,
		duration: Some(LENGTH),
		media_type: Some("video".to_owned()),
		track: Some("Bad Apple!!".to_owned()),
	};

	assert!(matches!(
		checked(&video),
		Some(Mismatch::NotSong(Some(media_type))) if media_type == "video"
	));
}

#[test]
fn mismatches_rank_closest_duration_first_and_not_a_song_last() {
	let rank = [
		Mismatch::Duration(-1).rank(),
		Mismatch::Duration(2).rank(),
		Mismatch::NoDuration.rank(),
		Mismatch::Title.rank(),
		Mismatch::NotSong(None).rank(),
	];

	assert!(rank.is_sorted());
}
