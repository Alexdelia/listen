use std::{collections::HashSet, path::Path};

use miette::miette;

use crate::args::IslandArg;

use super::{
	partition::{self, Island, Request},
	seed::Library,
};

pub(super) const fn narrows(arg: &IslandArg, request: &Request) -> bool {
	request.asked() || arg.island.is_some()
}

pub(super) fn narrowed(
	library: &Library,
	arg: &IslandArg,
	request: &Request,
	recording: &Path,
) -> miette::Result<Vec<Island>> {
	let detected = if request.asked() {
		partition::requested(library, request, recording)?
	} else {
		partition::of(
			&partition::terrain(library, recording),
			arg.granularity,
			&HashSet::new(),
		)
	};

	pin(detected, arg.island.as_deref())
}

fn pin(island: Vec<Island>, pinned: Option<&str>) -> miette::Result<Vec<Island>> {
	let Some(name) = pinned else {
		return Ok(island);
	};

	let wanted = name.to_lowercase();
	let matching: Vec<Island> = island
		.into_iter()
		.filter(|each| each.name.contains(&wanted))
		.collect();

	if matching.is_empty() {
		return Err(unknown(name));
	}

	Ok(matching)
}

fn unknown(name: &str) -> miette::Report {
	miette!(
		help = "islands are detected fresh every run, run without --island to see this run's names",
		"no island named {name}"
	)
}
