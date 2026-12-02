use std::path::PathBuf;

pub(super) const LISTEN: &str = "listen";

pub(crate) struct Listen {
	pub dir: PathBuf,
	pub name: String,
}
