use std::path::Path;

use crate::{
	dump::Listen,
	test_support::listen_dump::{self, DECLARED, OTHER_RECORDING, OWN, dump, listen},
};

pub(crate) const DUMP: &str = "20260712-000004";

pub(crate) fn whole(dir: &Path) -> Listen {
	listen_dump::whole(dir, DUMP)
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
