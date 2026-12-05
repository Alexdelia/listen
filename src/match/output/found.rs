use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

use crate::{
	format,
	r#match::{duration, find::Found},
};

use super::unknown::UNKNOWN;

pub(in crate::r#match) fn found(
	out: &mut dyn Write,
	song: &Found,
	length: i64,
) -> miette::Result<()> {
	writeln!(
		out,
		"{} {} {} {}{}",
		style(&song.info.track.as_deref().unwrap_or(UNKNOWN)).bold(),
		style("-").dim(),
		style(&song.info.artist.as_deref().unwrap_or(UNKNOWN)).bold(),
		style(&duration::fmt(song.info.duration)).cyan(),
		delta(song.info.duration, length)
	)
	.into_diagnostic()?;

	writeln!(out, "{}", format::url(&song.url)).into_diagnostic()
}

fn delta(duration: Option<i64>, length: i64) -> String {
	duration
		.map(|seconds| seconds.saturating_sub(length))
		.filter(|off| *off != 0)
		.map_or_else(String::default, |off| {
			format!(" {:+}{}", style(&off).red(), style("s").dim().red())
		})
}
