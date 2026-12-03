use std::path::Path;

use super::super::index::Meta;

pub(super) struct Held<'held> {
	pub index: &'held Path,
	pub meta: &'held Meta,
	pub work: &'held Path,
}
