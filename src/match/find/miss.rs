use super::matching::Mismatch;

const MAX_MISS: usize = 3;

pub(super) struct Miss {
	pub reason: Mismatch,
	pub url: String,
}

pub(super) fn block(mut miss: Vec<Miss>) -> String {
	miss.sort_by_key(|each| each.reason.rank());
	miss.truncate(MAX_MISS);

	miss.into_iter().map(line).collect::<Vec<_>>().concat()
}

fn line(miss: Miss) -> String {
	format!(
		"\n{url} {reason}",
		url = miss.url,
		reason = reason(miss.reason)
	)
}

pub(super) fn reason(mismatch: Mismatch) -> String {
	match mismatch {
		Mismatch::Duration(delta) => format!("{delta:+}s"),
		Mismatch::NoDuration => "no duration".to_owned(),
		Mismatch::Title => "title".to_owned(),
		Mismatch::NotSong(category) => category.unwrap_or_else(|| "not a song".to_owned()),
	}
}
