use listen_process::test_support::{Reply, Script};

use crate::test_support::{full_dump::ARCHIVE, reply::printed};

pub(in crate::dump) use crate::test_support::full_dump::published_reply;

pub(in crate::dump) fn fetch_reply_list(size: u64) -> Vec<Reply> {
	vec![
		printed(&format!(
			"-rw-r--r-- {size} 2026/07/12 00:00:04 {ARCHIVE}\n-rw-r--r-- 9 2026/07/12 00:00:04 notes.txt\n"
		)),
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
