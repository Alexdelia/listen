use std::path::Path;

use super::sparse;

const EXTENDED_TEXT: &str = "TXXX";
pub(super) const TRACK_GAIN: &str = "REPLAYGAIN_TRACK_GAIN";

pub(crate) fn carried(path: &Path) -> bool {
	sparse::read(path, &[EXTENDED_TEXT]).is_ok_and(|tag| {
		tag.extended_texts()
			.any(|text| text.description.eq_ignore_ascii_case(TRACK_GAIN))
	})
}
