use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::outlier::analyze::Undeclared;

const HEADER: [&str; 4] = ["mbid", "listen", "track", "artist"];

pub(super) fn listed(undeclared_list: &[Undeclared]) -> miette::Result<String> {
	let mut writer = csv::Writer::from_writer(Vec::new());
	let header = (!undeclared_list.is_empty()).then(|| HEADER.map(str::to_owned));

	header
		.into_iter()
		.chain(undeclared_list.iter().map(row))
		.try_for_each(|record| writer.write_record(record))
		.into_diagnostic()
		.and_then(|()| {
			writer
				.into_inner()
				.into_diagnostic()
				.wrap_err("failed to write the undeclared listen")
		})
		.map(|written| String::from_utf8_lossy(&written).into_owned())
}

fn row(undeclared: &Undeclared) -> [String; 4] {
	[
		undeclared.mbid.to_string(),
		undeclared.listen.to_string(),
		undeclared.track.clone(),
		undeclared.artist.clone(),
	]
}
