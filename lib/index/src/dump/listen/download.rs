use std::path::Path;

use super::Offer;

pub(in crate::dump) struct Download<'download> {
	pub dump: &'download str,
	pub offer: &'download Offer,
	pub root: &'download Path,
}
