use listen_index::own;

use crate::outlier::cache;

use super::{
	Held, fold,
	kept::{Kept, kept, told},
	say, scan,
};

pub(in crate::outlier) fn listen(username: &str, refresh: bool) -> miette::Result<Option<Held>> {
	let Some(mut held) = held(username, refresh)? else {
		return Ok(None);
	};

	fold::folded(username, &mut held)?;
	say::announce(username, &held)?;

	Ok(Some(held))
}

fn held(username: &str, refresh: bool) -> miette::Result<Option<Held>> {
	let unpacked = own::unpacked(&mut listen_terminal::Complaint, &listen_cache::root()?)?;
	let cached = cache::dump::read(&listen_cache::root()?, username)?;

	match kept(cached, unpacked.as_deref(), refresh) {
		Kept::Cached(held) => Ok(Some(held)),
		Kept::Rescan(_) if unpacked.is_none() => Ok(None),
		Kept::Rescan(rescan) => scan::scanned(username, told(rescan)),
	}
}
