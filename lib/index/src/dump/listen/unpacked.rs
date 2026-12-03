use std::path::PathBuf;

pub(super) const LISTEN: &str = "listen";

#[derive(Debug)]
pub(crate) struct Listen {
	pub dir: PathBuf,
	pub name: String,
}
