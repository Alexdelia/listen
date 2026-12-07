use std::path::Path;

use listen_clock::Clock;

pub(super) struct Reader<'reader> {
	pub clock: &'reader dyn Clock,
	pub recording: &'reader Path,
}
