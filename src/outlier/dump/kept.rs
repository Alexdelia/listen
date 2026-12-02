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
	Fresh,
	Another(String),
	Merged,
	Stuck(String),
	Carried(Carried),
}

pub(super) fn kept(held: Option<Held>, unpacked: Option<&str>, refresh: bool) -> Kept {
	let Some(held) = held else {
		return Kept::Rescan(Rescan::Fresh);
	};

	let Some(unpacked) = unpacked else {
		return Kept::Cached(held);
	};

	if held.dump != unpacked {
		return Kept::Rescan(Rescan::Another(unpacked.to_string()));
	}

	if !refresh {
		return Kept::Cached(held);
	}

	if !held.apart() {
		return Kept::Rescan(Rescan::Merged);
	}

	if !held.foldable() {
		return Kept::Rescan(Rescan::Stuck(held.reach().to_string()));
	}

	Kept::Rescan(Rescan::Carried(held.carried()))
}

pub(super) fn told(rescan: Rescan) -> Option<Carried> {
	match rescan {
		Rescan::Carried(carried) => Some(carried),
		Rescan::Fresh => None,
		Rescan::Another(dump) => {
			another_dump(&dump);
			None
		}
		Rescan::Merged => {
			merged_in();
			None
		}
		Rescan::Stuck(reached) => {
			stuck_at(&reached);
			None
		}
	}
}
