use console::style;

use crate::{
	declaration::{Q, Source},
	format::q_style,
};

pub(super) fn labelled(mbid: Source, tag_label: &dyn Fn(Source) -> String) -> String {
	let label = tag_label(mbid);

	if label.is_empty() {
		return mbid.to_string();
	}

	label
}

pub(super) fn near_line(near: Vec<(String, Q)>) -> String {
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
