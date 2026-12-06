use std::io::Write;

use musicbrainz_rs::entity::recording::Recording;

pub(crate) trait Suggest: Sync {
	fn suggest(
		&self,
		recording: &Recording,
		url: Option<&str>,
		out: &mut dyn Write,
		err: &mut dyn Write,
	) -> miette::Result<()>;
}
