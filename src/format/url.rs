use std::ops::Range;

use console::Style;
use uuid::Uuid;

const MUSIC_BRAINZ: &str = "https://musicbrainz.org/";

pub(crate) fn url(url: &str) -> String {
	paint(url, &Style::new().cyan())
}

pub(super) fn paint(url: &str, plain: &Style) -> String {
	let Some(span) = music_brainz_id(url) else {
		return plain.apply_to(url).to_string();
	};
	let (head, rest) = url.split_at(span.start);
	let (id, tail) = rest.split_at(span.len());
	let emphasis = plain.clone().bold();

	[(head, plain), (id, &emphasis), (tail, plain)]
		.into_iter()
		.filter(|&(part, _)| !part.is_empty())
		.map(|(part, style)| style.apply_to(part).to_string())
		.collect()
}

fn music_brainz_id(url: &str) -> Option<Range<usize>> {
	let path = url.strip_prefix(MUSIC_BRAINZ)?;
	let mut start = MUSIC_BRAINZ.len();

	for segment in path.split('/') {
		if Uuid::try_parse(segment).is_ok() {
			return Some(start..start.saturating_add(segment.len()));
		}
		start = start.saturating_add(segment.len()).saturating_add(1);
	}

	None
}
