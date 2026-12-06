use std::path::Path;

#[derive(Clone, Copy)]
pub(crate) struct Place<'place> {
	pub cache: &'place Path,
	pub declaration: &'place Path,
	pub recording: &'place Path,
}
