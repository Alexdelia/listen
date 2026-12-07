use std::{collections::HashMap, path::Path};

use super::{build, kit::Kit, run, weights};

const DIR: &str = "maest";

pub(in crate::tag_suggestion) fn scores(
	audio: &Path,
	cache_root: &Path,
	kit: &mut Kit<'_>,
) -> miette::Result<Option<HashMap<String, f32>>> {
	let dir = cache_root.join(DIR);

	let Some(program) = build::ensure(&dir, kit)? else {
		return Ok(None);
	};

	let weights = weights::ensure(&dir, kit.agent, kit.endpoint, kit.bar)?;

	run::scores(&program, audio, &weights, kit.run, kit.bar).map(Some)
}
