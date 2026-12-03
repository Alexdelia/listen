use std::path::Path;

use crate::dump::Listen;

use super::dump::{DECLARED, DUMP, OTHER_RECORDING, OWN, POOL_USER, SHARED, dump, listen};

pub(crate) fn whole(dir: &Path) -> Listen {
	let mut row = Vec::new();
	for recording in 0..DECLARED {
		row.push(listen(OWN, recording, 5));
	}
	for recording in DECLARED..DECLARED + OTHER_RECORDING {
		row.push(listen(OWN, recording, 3));
	}
	for user in OWN + 1..OWN + 1 + POOL_USER {
		for recording in 0..SHARED {
			row.push(listen(user, recording, 4));
		}
		for recording in DECLARED..DECLARED + OTHER_RECORDING {
			row.push(listen(user, recording, 3));
		}
	}

	dump(dir, DUMP, &row)
}

pub(in crate::build) fn nobody_declared(dir: &Path) -> Listen {
	let row: Vec<String> = (DECLARED..DECLARED + OTHER_RECORDING)
		.map(|recording| listen(OWN, recording, 3))
		.collect();

	dump(dir, DUMP, &row)
}

pub(in crate::build) fn two_listeners_alike(dir: &Path) -> Listen {
	let mut row = Vec::new();
	for user in [OWN, OWN + 1] {
		for recording in 0..DECLARED {
			row.push(listen(user, recording, 5));
		}
	}

	dump(dir, DUMP, &row)
}
