use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use listen_process::Run;

use crate::{declaration::Source, prefetch::Prefetch};

pub(in crate::sync) struct Fetching {
	pub cache_root: miette::Result<PathBuf>,
	pub client_id: Box<dyn Fn() -> miette::Result<String> + Send + Sync>,
	pub gain_ready: bool,
	pub is_song: Box<dyn Fn(&str) -> bool + Send + Sync>,
	pub recording_dir: PathBuf,
	pub run: Arc<dyn Run>,
}

impl Fetching {
	pub(super) fn adopt(
		&self,
		source: Source,
		target: &Path,
		carried: &[String],
	) -> Result<bool, String> {
		let root = self.cache_root.as_ref().map_err(shown)?;

		Prefetch::in_cache(root)
			.adopt(source, target, carried)
			.map_err(|error| shown(&error))
	}
}

fn shown(error: &miette::Report) -> String {
	format!("{error:?}")
}
