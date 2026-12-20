use super::{Pending, declared, desk::Desk, lookup::Lookup, measured::Measured};

pub(super) fn head_start<'lookup>(
	lookup: &Lookup<'lookup>,
	desk: &Desk<'_>,
	measured: &Measured<'_>,
	url: &str,
) -> Option<Box<dyn Pending + 'lookup>> {
	matches!(declared::q_of(desk.declaration, measured.mbid), Ok(None))
		.then(|| lookup.suggest.start(measured.recording, Some(url)))
}
