use std::io::Write;

use listen_index::own;

use crate::outlier::cache;

use super::{
	Held,
	access::Access,
	fold,
	kept::{Kept, kept, told},
	say, scan,
};

pub(in crate::outlier) fn listen(
	access: &Access<'_>,
	out: &mut dyn Write,
	err: &mut (dyn Write + Send),
	username: &str,
	refresh: bool,
) -> miette::Result<Option<Held>> {
	let Some(mut held) = held(access, out, err, username, refresh)? else {
		return Ok(None);
	};

	fold::folded(access, err, username, &mut held)?;
	say::announce(out, access.clock, username, &held)?;

	Ok(Some(held))
}

fn held(
	access: &Access<'_>,
	out: &mut dyn Write,
	err: &mut dyn Write,
	username: &str,
	refresh: bool,
) -> miette::Result<Option<Held>> {
	let unpacked = own::unpacked(err, access.cache)?;
	let cached = cache::dump::read(access.cache, username)?;

	match kept(cached, unpacked.as_deref(), refresh) {
		Kept::Cached(held) => Ok(Some(held)),
		Kept::Rescan(_) if unpacked.is_none() => Ok(None),
		Kept::Rescan(rescan) => {
			let carried = told(out, rescan)?;
			scan::scanned(access, out, err, username, carried)
		}
	}
}
