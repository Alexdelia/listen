use listen_process::test_support::Script;

pub(in crate::dump) use crate::test_support::full_dump::{fetch_reply_list, published_reply};

pub(in crate::dump) fn program_list(script: &Script) -> Vec<String> {
	script
		.calls()
		.iter()
		.map(|call| call.program().to_string_lossy().into_owned())
		.collect()
}
