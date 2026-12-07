use std::path::Path;

use listen_clock::test_support::Manual;

use crate::recommend::{consider::reader::Reader, test_support::NOTHING_RECORDED};

pub(in crate::recommend::consider) fn reading(clock: &Manual) -> Reader<'_> {
	Reader {
		clock,
		recording: Path::new(NOTHING_RECORDED),
	}
}
