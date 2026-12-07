use super::super::verify::Info;
use super::text::normalize_title;

const DURATION_TOLERANCE_SEC: i64 = 1;

pub(super) enum Mismatch {
	Duration(i64),
	NoDuration,
	NotSong(Option<String>),
	Title,
}

impl Mismatch {
	pub(super) const fn rank(&self) -> (u8, i64) {
		match *self {
			Self::Duration(delta) => (0, delta.abs()),
			Self::NoDuration => (1, 0),
			Self::Title => (2, 0),
			Self::NotSong(_) => (3, 0),
		}
	}
}

pub(super) fn check(accepted_title: &[String], length: i64, info: &Info) -> Option<Mismatch> {
	let Some(track) = info.track.as_deref().filter(|_| info.is_song()) else {
		return Some(Mismatch::NotSong(info.media_type.clone()));
	};
	if !title_match(accepted_title, track) {
		return Some(Mismatch::Title);
	}

	let Some(duration) = info.duration else {
		return Some(Mismatch::NoDuration);
	};

	let delta = duration.saturating_sub(length);
	(delta.abs() > DURATION_TOLERANCE_SEC).then_some(Mismatch::Duration(delta))
}

fn title_match(accepted_title: &[String], track: &str) -> bool {
	let normalized = normalize_title(track);
	if normalized.is_empty() {
		return false;
	}

	accepted_title.iter().any(|accepted| {
		!accepted.is_empty()
			&& (normalized.starts_with(accepted) || accepted.starts_with(&normalized))
	})
}
