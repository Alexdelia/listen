use crate::music_brainz::auth;

use super::{Login, Pending};

pub(in crate::sync) fn acquire(
	pending: &Pending,
	login: &mut Login<'_>,
) -> miette::Result<Option<String>> {
	auth::acquire(
		&pending.wire.remote(),
		&pending.client,
		&pending.cache_root,
		&mut *login.out,
		&mut *login.err,
		login.term,
		login.run,
	)
}
