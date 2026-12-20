use super::{Pending, declared, desk::Desk, lookup::Lookup, measured::Measured};

pub(super) fn head_start<'lookup>(
	lookup: &Lookup<'lookup>,
	desk: &Desk<'_>,
	measured: &Measured<'_>,
	url: &str,
) -> miette::Result<Option<Box<dyn Pending + 'lookup>>> {
	if declared::q_of(desk.declaration, measured.mbid)?.is_some() {
		return Ok(None);
	}

	Ok(Some(lookup.suggest.start(measured.recording, Some(url))))
}
