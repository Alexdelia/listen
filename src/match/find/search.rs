use listen_process::{Call, Run};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::streaming_source::{StreamingSource, YT_DLP};

use super::push_unique;

const MAX_CANDIDATE: usize = 8;
const RESULT_PER_QUERY: &str = "4";
const SONGS_TAB_NEVER_VIDEOS: &str = "EgWKAQIIAWoKEAkQBRAKEAMQBA%3D%3D";
const UNRESERVED_SYMBOL: &[u8] = b"-_.~";

pub(super) fn search(run: &dyn Run, query_list: &[String]) -> miette::Result<Vec<String>> {
	let mut id_list = Vec::new();

	for query in query_list {
		for found in search_one(run, query)? {
			push_unique(&mut id_list, found);
		}

		if id_list.len() >= MAX_CANDIDATE {
			break;
		}
	}

	id_list.truncate(MAX_CANDIDATE);
	Ok(id_list)
}

fn search_one(run: &dyn Run, query: &str) -> miette::Result<Vec<String>> {
	let output = run
		.output(&searching(query))
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {YT_DLP}"))?;

	if !output.status.success() {
		return Err(miette!(
			"{YT_DLP} failed to search {query}\n{stderr}",
			stderr = String::from_utf8_lossy(&output.stderr)
		));
	}

	Ok(String::from_utf8_lossy(&output.stdout)
		.lines()
		.map(str::trim)
		.filter(|id| !id.is_empty())
		.map(String::from)
		.collect())
}

fn searching(query: &str) -> Call {
	let url = format!(
		"{base_url}/search?q={encoded}&sp={SONGS_TAB_NEVER_VIDEOS}",
		base_url = StreamingSource::YouTubeMusic.base_url(),
		encoded = percent_encode(query)
	);

	Call::new(YT_DLP).argument_list([
		"--flat-playlist",
		"--no-warnings",
		"--playlist-end",
		RESULT_PER_QUERY,
		"--print",
		"%(id)s",
		&url,
	])
}

fn percent_encode(text: &str) -> String {
	text.bytes().map(encoded).collect()
}

fn encoded(byte: u8) -> String {
	if byte.is_ascii_alphanumeric() || UNRESERVED_SYMBOL.contains(&byte) {
		char::from(byte).to_string()
	} else {
		format!("%{byte:02X}")
	}
}
