use std::path::Path;

use console::style;

use crate::{
	declaration::{Quality, Source},
	format::q_style,
	library::tag,
};

pub(super) fn labelled(mbid: Source, recording: &Path) -> String {
	let label = tag::label_in(recording, mbid);

	if label.is_empty() {
		return mbid.to_string();
	}

	label
}

pub(super) fn near_line(near: Vec<(String, Quality)>) -> String {
	if near.is_empty() {
		return String::new();
	}

	let shown: Vec<String> = near
		.into_iter()
		.map(|(label, quality)| {
			format!(
				"{label} {}",
				q_style(quality).apply_to(format!("q{quality}"))
			)
		})
		.collect();

	format!(
		"\n{} {}",
		style("near").dim(),
		shown.join(&format!("{} ", style(",").dim()))
	)
}
