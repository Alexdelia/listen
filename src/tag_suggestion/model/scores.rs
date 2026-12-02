use std::{collections::HashMap, path::Path};

use super::{build, run, weights};

const DIR: &str = "maest";

pub(in crate::tag_suggestion) fn scores(
	audio: &Path,
) -> miette::Result<Option<HashMap<String, f32>>> {
	let dir = listen_cache::root()?.join(DIR);

	let Some(program) = build::ensure(&dir)? else {
		return Ok(None);
	};

	let weights = weights::ensure(&dir)?;

	run::scores(&program, audio, &weights).map(Some)
}
