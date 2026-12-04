use listen_clock::test_support::Manual;

use crate::{declaration::Source, recommend::consider::reader::Reader};

fn untitled(_mbid: Source) -> String {
	String::new()
}

pub(in crate::recommend::consider) fn reading(clock: &Manual) -> Reader<'_> {
	Reader {
		clock,
		tag_label: &untitled,
	}
}
