use std::path::Path;

#[derive(Clone, Copy)]
pub(super) struct Place<'place> {
	pub cache: &'place Path,
	pub declaration: &'place Path,
	pub recording: &'place Path,
}
