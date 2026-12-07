use std::path::Path;

pub(in crate::sync) struct LibraryDir<'dir> {
	pub playlist: &'dir Path,
	pub recording: &'dir Path,
}
