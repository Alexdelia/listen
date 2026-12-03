use listen_process::test_support::{Reply, Script};

use crate::test_support::reply::{printed, spawned};

use super::planted::{ARCHIVE, SIZE};

pub(in crate::dump) fn published_reply(name_list: &[&str]) -> Reply {
	printed(
		&name_list
			.iter()
			.map(|name| format!("drwxr-xr-x 4,096 2026/07/12 00:00:04 {name}\n"))
			.collect::<Vec<_>>()
			.concat(),
	)
}

pub(in crate::dump) fn fetch_reply_list() -> Vec<Reply> {
	vec![
		printed(&format!(
			"-rw-r--r-- {SIZE} 2026/07/12 00:00:04 {ARCHIVE}\n-rw-r--r-- 9 2026/07/12 00:00:04 notes.txt\n"
		)),
		spawned(0, "  1,024  50%  1.00MB/s 0:00:01\n", ""),
		printed(""),
		printed(&format!("{ARCHIVE}: OK\n")),
	]
}

pub(in crate::dump) fn program_list(script: &Script) -> Vec<String> {
	script
		.calls()
		.iter()
		.map(|call| call.program().to_string_lossy().into_owned())
		.collect()
}
