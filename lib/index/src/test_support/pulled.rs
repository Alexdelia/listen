use listen_process::test_support::Reply;

use crate::test_support::reply::{printed, spawned};

pub(crate) fn pulled() -> Vec<Reply> {
	vec![
		spawned(0, "", ""),
		printed(""),
		printed("archive.tar: OK\n"),
	]
}
