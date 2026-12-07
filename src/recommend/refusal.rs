use clap::ValueEnum;
use miette::miette;

use crate::args::RecommendSource;

pub(super) fn name<T>(choice: &T) -> String
where
	T: ValueEnum,
{
	choice
		.to_possible_value()
		.map_or_else(String::new, |possible| possible.get_name().to_owned())
}

pub(super) fn needs(
	flag: &str,
	wanted: RecommendSource,
	source: RecommendSource,
) -> miette::Report {
	miette!(
		help = format!("run with --source {wanted}", wanted = name(&wanted)),
		"{flag} needs source {wanted}, not {source}",
		wanted = name(&wanted),
		source = name(&source)
	)
}
