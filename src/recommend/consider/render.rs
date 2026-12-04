use console::style;

use crate::{format::url, recommend::recommendation::Recommendation};

use super::{label::label, reader::Reader};

pub(super) fn render(index: usize, recommendation: Recommendation, reader: &Reader<'_>) -> String {
	let Recommendation { mbid, origin } = recommendation;

	format!(
		"{} {source} {}\n\
		{}{label}",
		style(&index).bold().magenta(),
		style(&origin.position()).dim().magenta(),
		url(&format!("https://musicbrainz.org/recording/{mbid}")),
		source = origin.source(),
		label = label(origin, reader)
	)
}
