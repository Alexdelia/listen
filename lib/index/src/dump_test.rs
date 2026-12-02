use miette::miette;

use crate::{
	decide::Refuse,
	dump::{Pending, listed, offered},
};

const KEEPING: &str = "what stands as it stands";
const SAYING: &str = "incremental dump to read";
const SIZE: u64 = 1 << 21;

fn read(pending: miette::Result<Vec<Pending>>) -> Option<Vec<Pending>> {
	listed(pending, KEEPING)
}

#[test]
fn nothing_published_can_be_read_leaves_what_stands_where_it_is() {
	assert!(read(Err(miette!("rsync is not here"))).is_none());
}

#[test]
fn what_is_published_is_read_as_it_comes() {
	assert!(read(Ok(Vec::new())).is_some_and(|pending| pending.is_empty()));
}

#[test]
fn a_chain_a_previous_run_read_whole_asks_for_nothing() {
	assert!(offered(&[], SAYING, &Refuse).unwrap_or_default());
}

#[test]
fn a_chain_left_to_fetch_reads_nothing_when_the_answer_is_no() {
	let waiting = Pending {
		name: "listenbrainz-dump-2594-20260714000003-incremental".to_string(),
		archive: "listenbrainz-spark-dump-20260714000003-incremental.tar".to_string(),
		number: 2594,
		size: SIZE,
		reach: 20_260_714_000_003,
	};

	assert!(!offered(&[&waiting], SAYING, &Refuse).unwrap_or(true));
}
