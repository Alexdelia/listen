use std::io::Write;

use super::{
	Held,
	held::Carried,
	say::{another_dump, merged_in, stuck_at},
};

pub(super) enum Kept {
	Cached(Held),
	Rescan(Rescan),
}

pub(super) enum Rescan {
	Another(String),
	Carried(Carried),
	Fresh,
	Merged,
	Stuck(String),
}

pub(super) fn kept(cached: Option<Held>, unpacked: Option<&str>, refresh: bool) -> Kept {
	let Some(held) = cached else {
		return Kept::Rescan(Rescan::Fresh);
	};

	let Some(name) = unpacked else {
		return Kept::Cached(held);
	};

	if held.dump != name {
		return Kept::Rescan(Rescan::Another(name.to_owned()));
	}

	if !refresh {
		return Kept::Cached(held);
	}

	if !held.apart() {
		return Kept::Rescan(Rescan::Merged);
	}

	if !held.foldable() {
		return Kept::Rescan(Rescan::Stuck(held.reach().to_owned()));
	}

	Kept::Rescan(Rescan::Carried(held.carried()))
}

pub(super) fn told(out: &mut dyn Write, rescan: Rescan) -> miette::Result<Option<Carried>> {
	match rescan {
		Rescan::Carried(carried) => Ok(Some(carried)),
		Rescan::Fresh => Ok(None),
		Rescan::Another(dump) => another_dump(out, &dump).map(|()| None),
		Rescan::Merged => merged_in(out).map(|()| None),
		Rescan::Stuck(reached) => stuck_at(out, &reached).map(|()| None),
	}
}
