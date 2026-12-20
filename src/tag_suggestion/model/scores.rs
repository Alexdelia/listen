use std::{collections::HashMap, path::Path};

use super::{build::DIR, kit::Kit, run, weights};

pub(in crate::tag_suggestion) fn scores(
	audio: &Path,
	program: &Path,
	cache_root: &Path,
	kit: &Kit<'_>,
) -> miette::Result<HashMap<String, f32>> {
	let weights = weights::ensure(
		&cache_root.join(DIR),
		kit.agent,
		kit.endpoint,
		kit.screen,
		kit.halt,
	)?;

	run::scores(program, audio, &weights, kit.run, kit.screen)
}
