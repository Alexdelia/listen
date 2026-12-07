use listen_process::{Call, Run};
use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::streaming_source::{StreamingSource, YT_DLP};

const ABSENT_FIELD: &str = "NA";
const PRINTED_FIELD: &str = "%(track,title)s\t%(artist)s\t%(duration)s\t%(media_type)s\t%(album)s";

pub(super) struct Info {
	pub artist: Option<String>,
	pub duration: Option<i64>,
	pub media_type: Option<String>,
	pub track: Option<String>,
}

impl Info {
	pub(super) const fn is_song(&self) -> bool {
		self.track.is_some() && self.artist.is_some()
	}
}

pub(super) fn watch(id: &str) -> String {
	format!(
		"{base_url}/watch?v={id}",
		base_url = StreamingSource::YouTubeMusic.base_url()
	)
}

pub(super) fn verify(run: &dyn Run, id: &str) -> miette::Result<Option<Info>> {
	let output = run
		.output(&printing(id))
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {YT_DLP}"))?;

	if !output.status.success() {
		return Ok(None);
	}

	Ok(String::from_utf8_lossy(&output.stdout)
		.lines()
		.next()
		.map(info))
}

fn printing(id: &str) -> Call {
	Call::new(YT_DLP).argument_list([
		"--skip-download",
		"--no-warnings",
		"--print",
		PRINTED_FIELD,
		&watch(id),
	])
}

fn info(line: &str) -> Info {
	let mut field = line.split('\t');
	let track = present(field.next());
	let artist = present(field.next());
	let duration = field.next().and_then(|text| text.trim().parse().ok());
	let media_type = present(field.next());

	Info {
		artist,
		duration,
		media_type,
		track,
	}
}

fn present(field: Option<&str>) -> Option<String> {
	field
		.map(str::trim)
		.filter(|text| !text.is_empty() && *text != ABSENT_FIELD)
		.map(str::to_owned)
}
