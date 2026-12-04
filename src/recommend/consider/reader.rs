use listen_clock::Clock;

use crate::declaration::Source;

pub(super) struct Reader<'reader> {
	pub clock: &'reader dyn Clock,
	pub tag_label: &'reader (dyn Fn(Source) -> String + Sync),
}
